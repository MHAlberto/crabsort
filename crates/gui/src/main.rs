#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod icon;
mod theme;

use app::CrapSortApp;
use iced::window;

pub fn main() -> iced::Result {
    let window_settings = window::Settings {
        size: iced::Size::new(1180.0, 720.0),
        min_size: Some(iced::Size::new(920.0, 600.0)),
        icon: icon::window_icon(),
        ..Default::default()
    };

    iced::application("CrapSort", CrapSortApp::update, CrapSortApp::view)
        .theme(CrapSortApp::theme)
        .window(window_settings)
        .run_with(CrapSortApp::new)
}
