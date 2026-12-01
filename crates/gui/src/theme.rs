use iced::widget::{button, container, text_input};
use iced::{Background, Border, Color, Theme};

/// Paleta cromática unificada (soporta Precision HUD Oscuro y Clean Studio Claro).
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
                bg: Color::from_rgb(0.043, 0.051, 0.063),       // #0B0D10
                panel: Color::from_rgb(0.075, 0.090, 0.122),    // #13171F
                elevated: Color::from_rgb(0.102, 0.125, 0.173), // #1A202C
                border: Color::from_rgb(0.129, 0.153, 0.196),   // #212732
                text: Color::from_rgb(0.898, 0.922, 0.953),     // #E5EBF3
                muted: Color::from_rgb(0.545, 0.588, 0.659),    // #8B96A8
                accent: Color::from_rgb(0.0, 0.898, 1.0),       // #00E5FF
                accent_ink: Color::from_rgb(0.043, 0.051, 0.063),
                emerald: Color::from_rgb(0.063, 0.725, 0.506), // #10B981
                amber: Color::from_rgb(0.961, 0.620, 0.043),   // #F59E0B
                red: Color::from_rgb(0.937, 0.267, 0.267),     // #EF4444
            },
            Self::Light => Tokens {
                bg: Color::from_rgb(0.965, 0.973, 0.984),       // #F6F8FB
                panel: Color::from_rgb(1.0, 1.0, 1.0),          // #FFFFFF
                elevated: Color::from_rgb(0.945, 0.961, 0.976), // #F1F5F9
                border: Color::from_rgb(0.863, 0.890, 0.922),   // #DCE3EB
                text: Color::from_rgb(0.059, 0.090, 0.165),     // #0F172A
                muted: Color::from_rgb(0.353, 0.416, 0.502),    // #5A6A80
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
                Self::Dark => "CrapSort Precision HUD".to_string(),
                Self::Light => "CrapSort Clean Studio".to_string(),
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
            radius: 8.0.into(),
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
            radius: 6.0.into(),
        },
        ..Default::default()
    }
}

pub fn badge_container(accent: Color) -> impl Fn(&Theme) -> container::Style {
    move |_theme: &Theme| container::Style {
        background: Some(Background::Color(Color { a: 0.13, ..accent })),
        text_color: Some(accent),
        border: Border {
            color: Color { a: 0.40, ..accent },
            width: 1.0,
            radius: 4.0.into(),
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
                a: 0.75,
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
                radius: 6.0.into(),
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
                radius: 6.0.into(),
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
            _ => Color { a: 0.13, ..t.red },
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: match status {
                button::Status::Disabled => t.muted,
                _ => t.red,
            },
            border: Border {
                color: Color { a: 0.45, ..t.red },
                width: 1.0,
                radius: 6.0.into(),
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
                a: 0.13,
                ..t.accent
            }
        } else if matches!(status, button::Status::Hovered) {
            t.elevated
        } else {
            t.panel
        };
        let border = if active { t.accent } else { t.border };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: if active { t.accent } else { t.text },
            border: Border {
                color: border,
                width: 1.0,
                radius: 6.0.into(),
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
                radius: 6.0.into(),
            },
            icon: t.muted,
            placeholder: t.muted,
            value: t.text,
            selection: Color {
                a: 0.28,
                ..t.accent
            },
        }
    }
}
