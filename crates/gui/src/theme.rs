use iced::widget::{button, container, text_input};
use iced::{Background, Border, Color, Theme};

/// Paleta oficial Precision HUD de CrapSort.
pub mod palette {
    use iced::Color;

    pub const OBSIDIAN: Color = Color::from_rgb(0.043, 0.051, 0.063); // #0B0D10
    pub const GRAPHITE: Color = Color::from_rgb(0.075, 0.090, 0.122); // #13171F
    pub const GRAPHITE_ELEVATED: Color = Color::from_rgb(0.102, 0.125, 0.173); // #1A202C
    pub const BORDER: Color = Color::from_rgb(0.122, 0.141, 0.176); // #1F242D
    pub const TEXT_PRIMARY: Color = Color::from_rgb(0.886, 0.910, 0.941); // #E2E8F0
    pub const TEXT_MUTED: Color = Color::from_rgb(0.545, 0.584, 0.647); // #8B95A5
    pub const CYAN: Color = Color::from_rgb(0.0, 0.898, 1.0); // #00E5FF
    pub const EMERALD: Color = Color::from_rgb(0.063, 0.725, 0.506); // #10B981
    pub const AMBER: Color = Color::from_rgb(0.961, 0.620, 0.043); // #F59E0B
    pub const RED: Color = Color::from_rgb(0.937, 0.267, 0.267); // #EF4444
}

/// Tema global oscuro Precision HUD para Iced.
pub fn precision_hud_theme() -> Theme {
    Theme::custom(
        "Precision HUD".to_string(),
        iced::theme::Palette {
            background: palette::OBSIDIAN,
            text: palette::TEXT_PRIMARY,
            primary: palette::CYAN,
            success: palette::EMERALD,
            danger: palette::RED,
        },
    )
}

pub fn root_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette::OBSIDIAN)),
        text_color: Some(palette::TEXT_PRIMARY),
        ..Default::default()
    }
}

pub fn panel_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette::GRAPHITE)),
        text_color: Some(palette::TEXT_PRIMARY),
        border: Border {
            color: palette::BORDER,
            width: 1.0,
            radius: 6.0.into(),
        },
        ..Default::default()
    }
}

pub fn elevated_card(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette::GRAPHITE_ELEVATED)),
        text_color: Some(palette::TEXT_PRIMARY),
        border: Border {
            color: palette::BORDER,
            width: 1.0,
            radius: 4.0.into(),
        },
        ..Default::default()
    }
}

pub fn badge_container(accent: Color) -> impl Fn(&Theme) -> container::Style {
    move |_theme: &Theme| container::Style {
        background: Some(Background::Color(Color { a: 0.14, ..accent })),
        text_color: Some(accent),
        border: Border {
            color: Color { a: 0.45, ..accent },
            width: 1.0,
            radius: 4.0.into(),
        },
        ..Default::default()
    }
}

pub fn primary_button(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => Color::from_rgb(0.20, 0.94, 1.0),
        button::Status::Pressed => Color::from_rgb(0.0, 0.72, 0.82),
        button::Status::Disabled => palette::GRAPHITE_ELEVATED,
        button::Status::Active => palette::CYAN,
    };
    let text = match status {
        button::Status::Disabled => palette::TEXT_MUTED,
        _ => palette::OBSIDIAN,
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: text,
        border: Border {
            color: bg,
            width: 1.0,
            radius: 4.0.into(),
        },
        ..Default::default()
    }
}

pub fn secondary_button(_theme: &Theme, status: button::Status) -> button::Style {
    let (bg, border) = match status {
        button::Status::Hovered => (palette::GRAPHITE_ELEVATED, palette::CYAN),
        button::Status::Pressed => (palette::OBSIDIAN, palette::CYAN),
        button::Status::Disabled => (palette::GRAPHITE, palette::BORDER),
        button::Status::Active => (palette::GRAPHITE_ELEVATED, palette::BORDER),
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: match status {
            button::Status::Disabled => palette::TEXT_MUTED,
            _ => palette::TEXT_PRIMARY,
        },
        border: Border {
            color: border,
            width: 1.0,
            radius: 4.0.into(),
        },
        ..Default::default()
    }
}

pub fn danger_button(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => Color {
            a: 0.28,
            ..palette::RED
        },
        button::Status::Disabled => palette::GRAPHITE,
        _ => Color {
            a: 0.16,
            ..palette::RED
        },
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: match status {
            button::Status::Disabled => palette::TEXT_MUTED,
            _ => palette::RED,
        },
        border: Border {
            color: Color {
                a: 0.5,
                ..palette::RED
            },
            width: 1.0,
            radius: 4.0.into(),
        },
        ..Default::default()
    }
}

pub fn profile_item_button(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme: &Theme, status: button::Status| {
        let bg = if active {
            Color {
                a: 0.14,
                ..palette::CYAN
            }
        } else if matches!(status, button::Status::Hovered) {
            palette::GRAPHITE_ELEVATED
        } else {
            palette::GRAPHITE
        };
        let border = if active {
            palette::CYAN
        } else {
            palette::BORDER
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: if active {
                palette::CYAN
            } else {
                palette::TEXT_PRIMARY
            },
            border: Border {
                color: border,
                width: 1.0,
                radius: 4.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn diff_row_button(selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme: &Theme, status: button::Status| {
        let bg = if selected {
            Color {
                a: 0.12,
                ..palette::CYAN
            }
        } else if matches!(status, button::Status::Hovered) {
            palette::GRAPHITE_ELEVATED
        } else {
            palette::GRAPHITE
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: palette::TEXT_PRIMARY,
            border: Border {
                color: if selected {
                    palette::CYAN
                } else {
                    palette::BORDER
                },
                width: 1.0,
                radius: 4.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn hud_input(_theme: &Theme, status: text_input::Status) -> text_input::Style {
    let border = match status {
        text_input::Status::Focused => palette::CYAN,
        text_input::Status::Hovered => palette::TEXT_MUTED,
        _ => palette::BORDER,
    };
    text_input::Style {
        background: Background::Color(palette::OBSIDIAN),
        border: Border {
            color: border,
            width: 1.0,
            radius: 4.0.into(),
        },
        icon: palette::TEXT_MUTED,
        placeholder: palette::TEXT_MUTED,
        value: palette::TEXT_PRIMARY,
        selection: Color {
            a: 0.3,
            ..palette::CYAN
        },
    }
}
