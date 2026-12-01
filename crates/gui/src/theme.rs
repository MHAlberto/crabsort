use iced::widget::{button, container, text_input};
use iced::{Background, Border, Color, Theme};

/// Paleta editorial homogeneizada con CrabPDF (Papel cálido + Verde bosque / Bosque nocturno + Salvia).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Light,
    Dark,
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
            Self::Light => Tokens {
                bg: Color::from_rgb(0.984, 0.980, 0.965), // #FBFAF6 (paper)
                panel: Color::from_rgb(0.941, 0.953, 0.922), // #F0F3EB (surface)
                elevated: Color::from_rgb(1.0, 1.0, 1.0), // #FFFFFF
                border: Color::from_rgb(0.839, 0.867, 0.827), // #D6DDD3 (line)
                text: Color::from_rgb(0.125, 0.208, 0.176), // #20352D (ink)
                muted: Color::from_rgb(0.314, 0.380, 0.345), // #506158 (muted)
                accent: Color::from_rgb(0.137, 0.341, 0.282), // #235748 (forest button)
                accent_ink: Color::from_rgb(1.0, 1.0, 1.0), // #FFFFFF
                emerald: Color::from_rgb(0.125, 0.408, 0.310), // #20684F
                amber: Color::from_rgb(0.706, 0.482, 0.169), // #B47B2B
                red: Color::from_rgb(0.773, 0.224, 0.224), // #C53939
            },
            Self::Dark => Tokens {
                bg: Color::from_rgb(0.094, 0.145, 0.125), // #182520 (dark paper)
                panel: Color::from_rgb(0.125, 0.180, 0.153), // #202E27 (dark surface)
                elevated: Color::from_rgb(0.161, 0.227, 0.192), // #293A31 (elevated moss)
                border: Color::from_rgb(0.251, 0.325, 0.290), // #40534A (dark line)
                text: Color::from_rgb(0.941, 0.945, 0.906), // #F0F1E7 (dark ink)
                muted: Color::from_rgb(0.690, 0.753, 0.714), // #B0C0B6 (dark muted)
                accent: Color::from_rgb(0.722, 0.878, 0.784), // #B8E0C8 (sage button)
                accent_ink: Color::from_rgb(0.094, 0.173, 0.137), // #182C23
                emerald: Color::from_rgb(0.663, 0.839, 0.733), // #A9D6BB
                amber: Color::from_rgb(0.847, 0.675, 0.404), // #D8AC67 (warm gold)
                red: Color::from_rgb(0.898, 0.451, 0.451), // #E57373
            },
        }
    }

    pub fn iced_theme(self) -> Theme {
        let t = self.tokens();
        Theme::custom(
            match self {
                Self::Light => "CrapSort Papel".to_string(),
                Self::Dark => "CrapSort Bosque".to_string(),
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
        background: Some(Background::Color(Color { a: 0.14, ..accent })),
        text_color: Some(accent),
        border: Border {
            color: Color { a: 0.38, ..accent },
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
            button::Status::Hovered => Color { a: 0.22, ..t.red },
            button::Status::Disabled => t.panel,
            _ => Color { a: 0.11, ..t.red },
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: match status {
                button::Status::Disabled => t.muted,
                _ => t.red,
            },
            border: Border {
                color: Color { a: 0.40, ..t.red },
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
                a: 0.14,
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
