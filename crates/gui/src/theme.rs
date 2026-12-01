use iced::widget::{button, container, text_input};
use iced::{Background, Border, Color, Theme};

/// Paleta cromática unificada (Oscuro Precision HUD y Claro Clean Studio).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy)]
pub struct Tokens {
    pub bg: Color,
    pub panel: Color,
    pub elevated: Color,
    pub border: Color,
    pub text: Color,
    pub muted: Color,
    pub accent: Color,
    pub accent_ink: Color,
    pub emerald: Color,
    pub amber: Color,
    pub red: Color,
}

impl ThemeMode {
    pub const fn tokens(self) -> Tokens {
        match self {
            Self::Dark => Tokens {
                bg: Color::from_rgb(0.047, 0.055, 0.071),       // #0C0E12
                panel: Color::from_rgb(0.078, 0.094, 0.125),    // #141820
                elevated: Color::from_rgb(0.106, 0.129, 0.173), // #1B212C
                border: Color::from_rgb(0.145, 0.173, 0.220),   // #252C38
                text: Color::from_rgb(0.918, 0.937, 0.961),     // #EAEFF5
                muted: Color::from_rgb(0.553, 0.600, 0.675),    // #8D99AC
                accent: Color::from_rgb(0.0, 0.878, 0.980),     // #00E0FA
                accent_ink: Color::from_rgb(0.043, 0.051, 0.063),
                emerald: Color::from_rgb(0.063, 0.725, 0.506), // #10B981
                amber: Color::from_rgb(0.961, 0.620, 0.043),   // #F59E0B
                red: Color::from_rgb(0.937, 0.267, 0.267),     // #EF4444
            },
            Self::Light => Tokens {
                bg: Color::from_rgb(0.965, 0.973, 0.984),       // #F6F8FB
                panel: Color::from_rgb(1.0, 1.0, 1.0),          // #FFFFFF
                elevated: Color::from_rgb(0.949, 0.961, 0.976), // #F2F5F9
                border: Color::from_rgb(0.867, 0.894, 0.925),   // #DDE4EC
                text: Color::from_rgb(0.067, 0.098, 0.165),     // #11192A
                muted: Color::from_rgb(0.388, 0.447, 0.529),    // #637287
                accent: Color::from_rgb(0.008, 0.518, 0.780),   // #0284C7
                accent_ink: Color::from_rgb(1.0, 1.0, 1.0),
                emerald: Color::from_rgb(0.020, 0.588, 0.412), // #059669
                amber: Color::from_rgb(0.851, 0.467, 0.024),   // #D97706
                red: Color::from_rgb(0.863, 0.149, 0.149),     // #DC2626
            },
        }
    }

    pub fn iced_theme(self) -> Theme {
        let t = self.tokens();
        Theme::custom(
            match self {
                Self::Dark => "CrapSort Oscuro".to_string(),
                Self::Light => "CrapSort Claro".to_string(),
            },
            iced::theme::Palette {
                background: t.bg,
                text: t.text,
                primary: t.accent,
                success: t.emerald,
                danger: t.red,
            },
        )
    }
}

pub fn root_container(mode: ThemeMode) -> impl Fn(&Theme) -> container::Style {
    let t = mode.tokens();
    move |_theme: &Theme| container::Style {
        background: Some(Background::Color(t.bg)),
        text_color: Some(t.text),
        border: Border {
            color: t.border,
            width: 1.0,
            radius: 0.0.into(),
        },
        ..Default::default()
    }
}

pub fn titlebar_container(mode: ThemeMode) -> impl Fn(&Theme) -> container::Style {
    let t = mode.tokens();
    move |_theme: &Theme| container::Style {
        background: Some(Background::Color(t.panel)),
        text_color: Some(t.text),
        border: Border {
            color: t.border,
            width: 1.0,
            radius: 0.0.into(),
        },
        ..Default::default()
    }
}

pub fn panel_container(mode: ThemeMode) -> impl Fn(&Theme) -> container::Style {
    let t = mode.tokens();
    move |_theme: &Theme| container::Style {
        background: Some(Background::Color(t.panel)),
        text_color: Some(t.text),
        border: Border {
            color: t.border,
            width: 1.0,
            radius: 10.0.into(),
        },
        ..Default::default()
    }
}

pub fn elevated_card(mode: ThemeMode) -> impl Fn(&Theme) -> container::Style {
    let t = mode.tokens();
    move |_theme: &Theme| container::Style {
        background: Some(Background::Color(t.elevated)),
        text_color: Some(t.text),
        border: Border {
            color: t.border,
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

pub fn badge_container(accent: Color) -> impl Fn(&Theme) -> container::Style {
    move |_theme: &Theme| container::Style {
        background: Some(Background::Color(Color { a: 0.12, ..accent })),
        text_color: Some(accent),
        border: Border {
            color: Color { a: 0.35, ..accent },
            width: 1.0,
            radius: 5.0.into(),
        },
        ..Default::default()
    }
}

pub fn primary_button(mode: ThemeMode) -> impl Fn(&Theme, button::Status) -> button::Style {
    let t = mode.tokens();
    move |_theme: &Theme, status: button::Status| {
        let bg = match status {
            button::Status::Hovered => Color {
                a: 0.88,
                ..t.accent
            },
            button::Status::Pressed => Color {
                a: 0.76,
                ..t.accent
            },
            button::Status::Disabled => t.elevated,
            button::Status::Active => t.accent,
        };
        let text_color = match status {
            button::Status::Disabled => t.muted,
            _ => t.accent_ink,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color,
            border: Border {
                color: bg,
                width: 1.0,
                radius: 7.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn secondary_button(mode: ThemeMode) -> impl Fn(&Theme, button::Status) -> button::Style {
    let t = mode.tokens();
    move |_theme: &Theme, status: button::Status| {
        let (bg, border) = match status {
            button::Status::Hovered => (t.elevated, t.accent),
            button::Status::Pressed => (t.bg, t.accent),
            button::Status::Disabled => (t.panel, t.border),
            button::Status::Active => (t.elevated, t.border),
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: match status {
                button::Status::Disabled => t.muted,
                _ => t.text,
            },
            border: Border {
                color: border,
                width: 1.0,
                radius: 7.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn danger_button(mode: ThemeMode) -> impl Fn(&Theme, button::Status) -> button::Style {
    let t = mode.tokens();
    move |_theme: &Theme, status: button::Status| {
        let bg = match status {
            button::Status::Hovered => Color { a: 0.24, ..t.red },
            button::Status::Disabled => t.panel,
            _ => Color { a: 0.12, ..t.red },
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: match status {
                button::Status::Disabled => t.muted,
                _ => t.red,
            },
            border: Border {
                color: Color { a: 0.42, ..t.red },
                width: 1.0,
                radius: 7.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn selectable_item(
    mode: ThemeMode,
    active: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    let t = mode.tokens();
    move |_theme: &Theme, status: button::Status| {
        let bg = if active {
            Color {
                a: 0.12,
                ..t.accent
            }
        } else if matches!(status, button::Status::Hovered) {
            t.elevated
        } else {
            Color::TRANSPARENT
        };
        let border = if active {
            Color {
                a: 0.65,
                ..t.accent
            }
        } else if matches!(status, button::Status::Hovered) {
            t.border
        } else {
            Color::TRANSPARENT
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: if active { t.accent } else { t.text },
            border: Border {
                color: border,
                width: 1.0,
                radius: 7.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn window_control_button(
    mode: ThemeMode,
    is_close: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    let t = mode.tokens();
    move |_theme: &Theme, status: button::Status| {
        let (bg, text_color) = match status {
            button::Status::Hovered if is_close => (t.red, Color::WHITE),
            button::Status::Pressed if is_close => (Color { a: 0.8, ..t.red }, Color::WHITE),
            button::Status::Hovered => (t.elevated, t.text),
            button::Status::Pressed => (t.border, t.text),
            _ => (Color::TRANSPARENT, t.muted),
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 5.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn hud_input(mode: ThemeMode) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
    let t = mode.tokens();
    move |_theme: &Theme, status: text_input::Status| {
        let border = match status {
            text_input::Status::Focused => t.accent,
            text_input::Status::Hovered => t.muted,
            _ => t.border,
        };
        text_input::Style {
            background: Background::Color(t.bg),
            border: Border {
                color: border,
                width: 1.0,
                radius: 7.0.into(),
            },
            icon: t.muted,
            placeholder: t.muted,
            value: t.text,
            selection: Color {
                a: 0.25,
                ..t.accent
            },
        }
    }
}
