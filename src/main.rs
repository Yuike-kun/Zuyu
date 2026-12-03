mod app;
mod model;
mod mpris;
mod player;
mod search;
mod util;

#[cfg(test)]
mod tests;

use app::App;

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .title("YT Music")
        .subscription(App::subscription)
        .theme(App::theme)
        .window_size((1000.0, 720.0))
        // We handle close ourselves so mpv is stopped and the session is saved.
        .exit_on_close_request(false)
        .run()
}
