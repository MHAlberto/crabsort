#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod theme;

use app::CrapSortApp;

pub fn main() -> iced::Result {
    iced::application(
        "CrapSort — Organizador Nativo Precision HUD",
        CrapSortApp::update,
        CrapSortApp::view,
    )
    .theme(CrapSortApp::theme)
    .window_size((1160.0, 700.0))
    .run_with(CrapSortApp::new)
}
