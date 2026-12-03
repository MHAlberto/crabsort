use iced::font::{Family, Weight};
use iced::widget::{button, container, text_input};
use iced::{Background, Border, Color, Font, Theme};

/// Fuente principal nativa del sistema (Segoe UI en Windows, SansSerif en Linux).
#[cfg(windows)]
pub const UI_FONT: Font = Font::with_name("Segoe UI");

#[cfg(not(windows))]
pub const UI_FONT: Font = Font {
    family: Family::SansSerif,
    weight: Weight::Normal,
    stretch: iced::font::Stretch::Normal,
    style: iced::font::Style::Normal,
};

/// Fuente Semibold para encabezados, títulos de perfiles y botones principales.
#[cfg(windows)]
pub const UI_FONT_SEMIBOLD: Font = Font {
    family: Family::Name("Segoe UI"),
    weight: Weight::Semibold,
    stretch: iced::font::Stretch::Normal,
    style: iced::font::Style::Normal,
};

#[cfg(not(windows))]
pub const UI_FONT_SEMIBOLD: Font = Font {
    family: Family::SansSerif,
    weight: Weight::Semibold,
    stretch: iced::font::Stretch::Normal,
    style: iced::font::Style::Normal,
};

/// Paleta unificada de la suite Crab (CrabPDF + CrabMon + CrapSort):
/// Pizarra neutra, Azul Acero (`#355D9D` / `#97B8E9`) y acento Coral Crab (`#D64D20` / `#F06A3C`).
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
    pub crab: Color,
    pub emerald: Color,
    pub amber: Color,
    pub red: Color,
}

impl ThemeMode {
    pub const fn tokens(self) -> Tokens {
        match self {
            // 1:1 con CrabPDF (src/ui/theme.rs) y CrabMon (apps/desktop/src/ui/style.rs) Light
            Self::Light => Tokens {
                bg: Color::from_rgb(0.918, 0.925, 0.937), // #EAECEF (canvas)
                panel: Color::from_rgb(0.980, 0.980, 0.984), // #FAFAFB (panel/surface)
                elevated: Color::from_rgb(0.941, 0.949, 0.961), // #F0F2F5 (surface_elev)
                border: Color::from_rgb(0.855, 0.871, 0.890), // #DADEE3 (line)
                text: Color::from_rgb(0.122, 0.141, 0.176), // #1F242D (ink)
                muted: Color::from_rgb(0.427, 0.459, 0.510), // #6D7582 (quiet)
                accent: Color::from_rgb(0.208, 0.365, 0.616), // #355D9D (steel blue)
                accent_ink: Color::from_rgb(1.0, 1.0, 1.0), // #FFFFFF
                crab: Color::from_rgb(0.839, 0.302, 0.125), // #D64D20 (crab coral)
                emerald: Color::from_rgb(0.118, 0.557, 0.243), // #1E8E3E (connected)
                amber: Color::from_rgb(0.725, 0.459, 0.118), // #B9751E
                red: Color::from_rgb(0.773, 0.224, 0.224), // #C53939
            },
            // 1:1 con CrabPDF (src/ui/theme.rs) y CrabMon (apps/desktop/src/ui/style.rs) Dark
            Self::Dark => Tokens {
                bg: Color::from_rgb(0.098, 0.110, 0.129), // #191C21 (canvas)
                panel: Color::from_rgb(0.133, 0.149, 0.173), // #22262C (panel)
                elevated: Color::from_rgb(0.169, 0.188, 0.220), // #2B3038 (surface_elev)
                border: Color::from_rgb(0.212, 0.235, 0.271), // #363C45 (line)
                text: Color::from_rgb(0.945, 0.957, 0.976), // #F1F4F9 (ink)
                muted: Color::from_rgb(0.627, 0.659, 0.710), // #A0A8B5 (quiet)
                accent: Color::from_rgb(0.592, 0.722, 0.914), // #97B8E9 (soft steel blue)
                accent_ink: Color::from_rgb(0.075, 0.094, 0.125), // #131820 (on_accent)
                crab: Color::from_rgb(0.941, 0.416, 0.235), // #F06A3C (crab coral)
                emerald: Color::from_rgb(0.290, 0.839, 0.502), // #4AD680 (connected)
                amber: Color::from_rgb(0.886, 0.690, 0.341), // #E2B057
                red: Color::from_rgb(0.918, 0.451, 0.451), // #EA7373
            },
        }
    }

    pub fn iced_theme(self) -> Theme {
        let t = self.tokens();
        Theme::custom(
            match self {
                Self::Light => "CrapSort Light".to_string(),
                Self::Dark => "CrapSort Dark".to_string(),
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
                radius: 6.0.into(),
            },
            ..Default::default()
        }
    }
}

/// Botón Coral Crab para destacar actualizaciones disponibles en la barra superior.
pub fn crab_button(mode: ThemeMode) -> impl Fn(&Theme, button::Status) -> button::Style {
    let t = mode.tokens();
    move |_theme: &Theme, status: button::Status| {
        let bg = match status {
            button::Status::Hovered => Color { a: 0.88, ..t.crab },
            button::Status::Pressed => Color { a: 0.76, ..t.crab },
            button::Status::Disabled => t.elevated,
            button::Status::Active => t.crab,
        };
        let text_color = match status {
            button::Status::Disabled => t.muted,
            _ => Color::WHITE,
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
