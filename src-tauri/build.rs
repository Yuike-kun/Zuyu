fn main() {
    // Re-embed the frontend when its files change. Without this, editing
    // frontend/* does not invalidate the crate and `cargo run` keeps serving
    // the previously embedded assets.
    println!("cargo:rerun-if-changed=../frontend");
    println!("cargo:rerun-if-changed=tauri.conf.json");
    tauri_build::build()
}
