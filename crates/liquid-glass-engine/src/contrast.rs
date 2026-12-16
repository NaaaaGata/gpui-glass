use gpui::{Hsla, rgba};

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
                text_primary: Hsla::from(rgba(0x161618F0)),
                text_secondary: Hsla::from(rgba(0x46464EE6)),
                text_muted: Hsla::from(rgba(0x55555ECC)),
                text_on_prominent: Hsla::from(rgba(0xFFFFFFFA)),
                accent: Hsla::from(rgba(0x005EC8FF)),
                destructive: Hsla::from(rgba(0xB82028FF)),
                success: Hsla::from(rgba(0x137A30FF)),
                track_inactive: Hsla::from(rgba(0x3C3C4399)),
                divider: Hsla::from(rgba(0x3C3C4326)),
            },
            GlassThemeMode::Dark => Self {
                text_primary: Hsla::from(rgba(0xF5F5F7F5)),
                text_secondary: Hsla::from(rgba(0xB4B4BCC8)),
                text_muted: Hsla::from(rgba(0x98989FB8)),
                text_on_prominent: Hsla::from(rgba(0xFFFFFFFA)),
                accent: Hsla::from(rgba(0x4DA3FFFF)),
                destructive: Hsla::from(rgba(0xFF6B6BFF)),
                success: Hsla::from(rgba(0x34D058FF)),
                track_inactive: Hsla::from(rgba(0xF0F0F86E)),
                divider: Hsla::from(rgba(0xF0F0F824)),
            },
        }
    }
}
