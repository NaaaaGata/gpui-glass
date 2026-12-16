use gpui::{Hsla, hsla};

use crate::material::GlassThemeMode;

/// Adaptive semantic foreground and accent palette for UI rendered atop Liquid Glass.
#[derive(Clone, Copy, Debug)]
pub struct GlassPalette {
    pub text_primary: Hsla,
    pub text_secondary: Hsla,
    pub text_muted: Hsla,
    pub text_on_prominent: Hsla,
    pub accent: Hsla,
    pub destructive: Hsla,
    pub success: Hsla,
    pub track_inactive: Hsla,
    pub divider: Hsla,
}

impl GlassPalette {
    pub fn for_mode(mode: GlassThemeMode) -> Self {
        match mode {
            GlassThemeMode::Light => Self {
                text_primary: hsla(0.62, 0.14, 0.10, 0.94),
                text_secondary: hsla(0.62, 0.10, 0.22, 0.72),
                text_muted: hsla(0.62, 0.08, 0.34, 0.52),
                text_on_prominent: hsla(0.0, 0.0, 1.0, 0.98),
                accent: hsla(0.58, 0.90, 0.48, 1.0),
                destructive: hsla(0.99, 0.84, 0.50, 1.0),
                success: hsla(0.39, 0.76, 0.40, 1.0),
                track_inactive: hsla(0.62, 0.14, 0.25, 0.20),
                divider: hsla(0.62, 0.12, 0.20, 0.14),
            },
            GlassThemeMode::Dark => Self {
                text_primary: hsla(0.0, 0.0, 0.98, 0.96),
                text_secondary: hsla(0.60, 0.10, 0.86, 0.76),
                text_muted: hsla(0.60, 0.08, 0.72, 0.52),
                text_on_prominent: hsla(0.0, 0.0, 1.0, 0.98),
                accent: hsla(0.57, 0.92, 0.58, 1.0),
                destructive: hsla(0.99, 0.88, 0.58, 1.0),
                success: hsla(0.39, 0.78, 0.48, 1.0),
                track_inactive: hsla(0.0, 0.0, 1.0, 0.22),
                divider: hsla(0.0, 0.0, 1.0, 0.15),
            },
        }
    }
}
