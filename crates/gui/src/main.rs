#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod icon;
mod theme;

use app::CrapSortApp;
use iced::window;

pub fn main() -> iced::Result {
    let window_settings = window::Settings {
        size: iced::Size::new(1180.0, 720.0),
        min_size: Some(iced::Size::new(900.0, 580.0)),
        decorations: false,
        icon: icon::window_icon(),
        ..Default::default()
    };

    // En Linux (Wayland/X11) el app_id enlaza la ventana con crapsort.desktop y su icono del tema.
    #[cfg(target_os = "linux")]
    let window_settings = {
        let mut settings = window_settings;
        settings.platform_specific.application_id = "crapsort".to_string();
        settings
    };

    iced::application("CrapSort", CrapSortApp::update, CrapSortApp::view)
        .theme(CrapSortApp::theme)
        .default_font(theme::UI_FONT)
        .window(window_settings)
        .run_with(CrapSortApp::new)
}
