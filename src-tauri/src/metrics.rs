use std::time::Instant;

use serde::Serialize;

/// A point-in-time snapshot of resource usage.
#[derive(Serialize, Clone, Default)]
pub struct Metrics {
    /// CPU used by this process (percent of one core, can exceed 100 on multicore).
    pub cpu_process: f32,
    /// CPU used by the whole system (0..100).
    pub cpu_system: f32,
    pub ram_process_mb: f64,
    pub ram_used_mb: f64,
    pub ram_total_mb: f64,
    pub gpu: GpuMetrics,
    pub updated_ms: u64,
}

#[derive(Serialize, Clone, Default)]
pub struct GpuMetrics {
    pub available: bool,
    /// "nvidia-smi", "sysfs (amdgpu)", "sysfs (i915)" or "unavailable".
    pub source: String,
    pub name: Option<String>,
    pub busy_percent: Option<f32>,
    pub mem_used_mb: Option<f64>,
    pub mem_total_mb: Option<f64>,
}

/// Keeps the previous sample so deltas (CPU %, Intel GPU busy) can be computed.
pub struct MetricsCollector {
    prev_proc_ticks: u64,
    prev_wall: Instant,
    prev_sys_total: u64,
    prev_sys_idle: u64,
    prev_intel_busy: Option<(u64, Instant)>,
}

impl MetricsCollector {
    pub fn new() -> Self {
        let (sys_total, sys_idle) = read_sys_cpu();
        Self {
            prev_proc_ticks: read_self_ticks(),
            prev_wall: Instant::now(),
            prev_sys_total: sys_total,
            prev_sys_idle: sys_idle,
            prev_intel_busy: None,
        }
    }

    pub fn collect(&mut self) -> Metrics {
        let now = Instant::now();
        let dt = (now - self.prev_wall).as_secs_f64().max(0.001);

        // Process CPU: /proc/self/stat utime+stime in clock ticks (CLK_TCK = 100 on Linux x86).
        let ticks = read_self_ticks();
        let dticks = ticks.saturating_sub(self.prev_proc_ticks) as f64;
        self.prev_proc_ticks = ticks;
        self.prev_wall = now;
        let cpu_process = (dticks / 100.0 / dt * 100.0) as f32;

        // System CPU: /proc/stat deltas.
        let (sys_total, sys_idle) = read_sys_cpu();
        let dtotal = sys_total.saturating_sub(self.prev_sys_total) as f64;
        let didle = sys_idle.saturating_sub(self.prev_sys_idle) as f64;
        self.prev_sys_total = sys_total;
        self.prev_sys_idle = sys_idle;
        let cpu_system = if dtotal > 0.0 {
            (((dtotal - didle) / dtotal) * 100.0).clamp(0.0, 100.0) as f32
        } else {
            0.0
        };

        let (ram_total_kb, ram_avail_kb) = read_meminfo();
        let ram_total_mb = ram_total_kb as f64 / 1024.0;
        let ram_used_mb = (ram_total_kb.saturating_sub(ram_avail_kb)) as f64 / 1024.0;
        let ram_process_mb = read_rss_mb();

        let gpu = self.read_gpu();

        Metrics {
            cpu_process: cpu_process.max(0.0),
            cpu_system,
            ram_process_mb,
            ram_used_mb,
            ram_total_mb,
            gpu,
            updated_ms: now_ms(),
        }
    }

    fn read_gpu(&mut self) -> GpuMetrics {
        // NVIDIA
        if let Ok(out) = std::process::Command::new("nvidia-smi")
            .args([
                "--query-gpu=name,utilization.gpu,memory.used,memory.total",
                "--format=csv,noheader,nounits",
            ])
            .output()
        {
            if out.status.success() {
                let text = String::from_utf8_lossy(&out.stdout);
                if let Some(line) = text.lines().next() {
                    let parts: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
                    if parts.len() >= 4 {
                        return GpuMetrics {
                            available: true,
                            source: "nvidia-smi".into(),
                            name: Some(parts[0].to_string()),
                            busy_percent: parts[1].parse().ok(),
                            mem_used_mb: parts[2].parse().ok(),
                            mem_total_mb: parts[3].parse().ok(),
                        };
                    }
                }
            }
        }

        // AMD (amdgpu) and generic sysfs busy percent
        for card in 0..8 {
            let base = format!("/sys/class/drm/card{card}/device");
            let busy = std::fs::read_to_string(format!("{base}/gpu_busy_percent"))
                .ok()
                .and_then(|s| s.trim().parse::<f32>().ok());
            if let Some(busy) = busy {
                let read_num = |f: &str| -> Option<u64> {
                    std::fs::read_to_string(format!("{base}/{f}"))
                        .ok()
                        .and_then(|s| s.trim().parse().ok())
                };
                let used = read_num("mem_info_vram_used").map(|b| b as f64 / 1_048_576.0);
                let total = read_num("mem_info_vram_total").map(|b| b as f64 / 1_048_576.0);
                let name = std::fs::read_to_string(format!("{base}/product_name"))
                    .ok()
                    .map(|s| s.trim().to_string());
                return GpuMetrics {
                    available: true,
                    source: "sysfs (amdgpu)".into(),
                    name,
                    busy_percent: Some(busy.clamp(0.0, 100.0)),
                    mem_used_mb: used,
                    mem_total_mb: total,
                };
            }
        }

        // Intel (i915): engine busyness is cumulative ms; derive % from the delta.
        for card in 0..8 {
            let path = format!("/sys/class/drm/card{card}/engine/rcs0/busy");
            if let Ok(s) = std::fs::read_to_string(&path) {
                if let Ok(busy_ms) = s.trim().parse::<u64>() {
                    let now = Instant::now();
                    let pct = self.prev_intel_busy.and_then(|(pb, pt)| {
                        let d_busy = busy_ms.saturating_sub(pb) as f64;
                        let d_wall = (now - pt).as_secs_f64() * 1000.0;
                        if d_wall > 0.0 {
                            Some(((d_busy / d_wall) * 100.0).clamp(0.0, 100.0) as f32)
                        } else {
                            None
                        }
                    });
                    self.prev_intel_busy = Some((busy_ms, now));
                    return GpuMetrics {
                        available: pct.is_some(),
                        source: "sysfs (i915)".into(),
                        name: Some(format!("GPU card{card}")),
                        busy_percent: pct,
                        mem_used_mb: None,
                        mem_total_mb: None,
                    };
                }
            }
        }

        GpuMetrics {
            available: false,
            source: "unavailable".into(),
            ..Default::default()
        }
    }
}

fn read_self_ticks() -> u64 {
    let s = std::fs::read_to_string("/proc/self/stat").unwrap_or_default();
    if let Some(idx) = s.rfind(')') {
        let fields: Vec<&str> = s[idx + 1..].split_whitespace().collect();
        // After comm, field 3 is state → utime is index 11, stime index 12.
        if fields.len() > 12 {
            let utime: u64 = fields[11].parse().unwrap_or(0);
            let stime: u64 = fields[12].parse().unwrap_or(0);
            return utime + stime;
        }
    }
    0
}

fn read_sys_cpu() -> (u64, u64) {
    if let Ok(s) = std::fs::read_to_string("/proc/stat") {
        if let Some(line) = s.lines().next() {
            let nums: Vec<u64> = line
                .split_whitespace()
                .skip(1)
                .filter_map(|x| x.parse().ok())
                .collect();
            if nums.len() >= 4 {
                let idle = nums[3] + nums.get(4).copied().unwrap_or(0); // idle + iowait
                let total: u64 = nums.iter().sum();
                return (total, idle);
            }
        }
    }
    (0, 0)
}

fn read_meminfo() -> (u64, u64) {
    let mut total = 0u64;
    let mut avail = 0u64;
    if let Ok(s) = std::fs::read_to_string("/proc/meminfo") {
        for line in s.lines() {
            if let Some(rest) = line.strip_prefix("MemTotal:") {
                total = parse_kb(rest);
            } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
                avail = parse_kb(rest);
            }
        }
    }
    (total, avail)
}

fn parse_kb(s: &str) -> u64 {
    s.split_whitespace()
        .next()
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}

fn read_rss_mb() -> f64 {
    if let Ok(s) = std::fs::read_to_string("/proc/self/status") {
        for line in s.lines() {
            if let Some(rest) = line.strip_prefix("VmRSS:") {
                return parse_kb(rest) as f64 / 1024.0;
            }
        }
    }
    0.0
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
