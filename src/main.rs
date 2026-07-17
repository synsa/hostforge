mod app;
mod config;
mod hosts;
mod tray;
mod ui;

use iced::{window, Size, Task};
use ui::icons;

#[derive(Debug)]
pub enum AppError {
    Io(String),
    Config(String),
    Parse(String),
    Tray(String),
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AppError::Io(s) => write!(f, "IO error: {s}"),
            AppError::Config(s) => write!(f, "Config error: {s}"),
            AppError::Parse(s) => write!(f, "Parse error: {s}"),
            AppError::Tray(s) => write!(f, "Tray error: {s}"),
        }
    }
}

fn main() -> iced::Result {
    iced::application("HostForge", app::update, app::view)
        .theme(app::theme)
        .subscription(app::subscription)
        .window(window::Settings {
            size: Size::new(1200.0, 750.0),
            exit_on_close_request: false,
            ..Default::default()
        })
        .font(icons::PHOSPHOR_FONT_BYTES)
        .run_with(|| {
            let state = app::AppState::new().unwrap_or_else(|e| {
                eprintln!("Failed to initialize app state: {e}");
                std::process::exit(1);
            });
            (state, Task::none())
        })
}
