use gpui::{Hsla, hsla, rgba};
#[cfg(feature = "glass")]
use liquid_glass_engine::{GlassMaterial, GlassPalette, GlassPreset};
use liquid_glass_geometry::{StyledGeometryExt, ThemeMode, UiEnvironment};

/// Recommended Japanese + Latin system UI font family per platform.
pub fn default_cjk_font_family() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        "Hiragino Sans"
    }
    #[cfg(target_os = "windows")]
    {
        "Yu Gothic UI"
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        "Noto Sans CJK JP"
    }
}

/// Shared theme context passed to Liquid Glass components when the `glass` feature
/// is enabled so controls derive optics, colors, and contrast from a `GlassMaterial`.
#[cfg(feature = "glass")]
#[derive(Clone, Copy, Debug)]
pub struct GlassTheme {
    pub mode: ThemeMode,
    pub material: GlassMaterial,
    pub palette: GlassPalette,
}

#[cfg(feature = "glass")]
impl Default for GlassTheme {
    fn default() -> Self {
        Self::new(ThemeMode::Light, GlassMaterial::default())
    }
}

#[cfg(feature = "glass")]
impl GlassTheme {
    pub fn new(mode: ThemeMode, material: GlassMaterial) -> Self {
        Self {
            mode,
            material,
            palette: GlassPalette::for_mode(mode),
        }
    }

    pub fn from_preset(preset: GlassPreset, mode: ThemeMode) -> Self {
        Self::new(mode, GlassMaterial::preset(preset, mode))
    }

    /// Clean semantic surface palette for non-glass continuous geometry components.
    pub fn surfaces(&self) -> SurfacePalette {
        SurfacePalette::for_mode(self.mode)
    }

    pub fn prominent_material(&self) -> GlassMaterial {
        let mut m = self.material;
        let p = GlassMaterial::preset(GlassPreset::Prominent, self.mode);
        m.tint = p.tint;
        m.tint_amount = p.tint_amount;
        m.secondary_tint = p.secondary_tint;
        m.secondary_tint_amount = p.secondary_tint_amount;
        m
    }

    pub fn clear_material(&self) -> GlassMaterial {
        let mut m = self.material;
        m.frost = (m.frost * 0.42).clamp(0.05, 0.30);
        m.tint_amount *= 0.45;
        m.secondary_tint_amount *= 0.45;
        m
    }

    pub fn frosted_material(&self) -> GlassMaterial {
        let mut m = self.material;
        let frosted_preset = GlassMaterial::preset(GlassPreset::Frosted, self.mode);
        m.blur_radius = m.blur_radius.max(frosted_preset.blur_radius);
        m.frost = (m.frost + 0.38).clamp(frosted_preset.frost, 0.95);
        m.tint = frosted_preset.tint;
        m.tint_amount = (m.tint_amount + 0.24).clamp(frosted_preset.tint_amount, 0.72);
        m.secondary_tint = frosted_preset.secondary_tint;
        m.secondary_tint_amount = m
            .secondary_tint_amount
            .max(frosted_preset.secondary_tint_amount);
        m
    }
}

/// Original clean-room semantic colors for non-glass structural UI components.
/// Hierarchy relies purely on clean tonal separation, shape, spacing, and typography.
#[derive(Clone, Copy, Debug)]
pub struct SurfacePalette {
    pub mode: ThemeMode,
    pub grouped_canvas_bg: Hsla,
    pub grouped_surface_bg: Hsla,
    pub grouped_surface_hover: Hsla,
    pub secondary_fill: Hsla,
    pub tertiary_fill: Hsla,
    pub divider: Hsla,
    pub hairline_border: Hsla,
    pub text_primary: Hsla,
    pub text_secondary: Hsla,
    pub text_tertiary: Hsla,
    pub accent: Hsla,
    pub accent_tint: Hsla,
    pub green: Hsla,
    pub orange: Hsla,
    pub purple: Hsla,
    pub red: Hsla,
    pub on_accent: Hsla,
    pub nav_bar_bg: Hsla,
}

impl Default for SurfacePalette {
    fn default() -> Self {
        Self::for_mode(ThemeMode::Light)
    }
}

impl SurfacePalette {
    /// Original light/dark palette pairs designed for clear non-glass contrast.
    pub fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self {
                mode,
                grouped_canvas_bg: Hsla::from(rgba(0xF2F2F6FF)),
                grouped_surface_bg: Hsla::from(rgba(0xFFFFFFFF)),
                grouped_surface_hover: Hsla::from(rgba(0xF7F7FAFF)),
                secondary_fill: Hsla::from(rgba(0x76768017)),
                tertiary_fill: Hsla::from(rgba(0x76768029)),
                divider: Hsla::from(rgba(0x3C3C431C)),
                hairline_border: Hsla::from(rgba(0x3C3C4324)),
                text_primary: Hsla::from(rgba(0x161618FF)),
                text_secondary: Hsla::from(rgba(0x55555CFF)),
                text_tertiary: Hsla::from(rgba(0x6D6D75FF)),
                accent: Hsla::from(rgba(0x0062D1FF)),
                accent_tint: Hsla::from(rgba(0x0062D11C)),
                green: Hsla::from(rgba(0x157D32FF)),
                orange: Hsla::from(rgba(0xB85200FF)),
                purple: Hsla::from(rgba(0x743CE8FF)),
                red: Hsla::from(rgba(0xC92A32FF)),
                on_accent: Hsla::from(rgba(0xFFFFFFFF)),
                nav_bar_bg: Hsla::from(rgba(0xF2F2F6F5)),
            },
            ThemeMode::Dark => Self {
                mode,
                grouped_canvas_bg: Hsla::from(rgba(0x0B0B0DFF)),
                grouped_surface_bg: Hsla::from(rgba(0x19191DFF)),
                grouped_surface_hover: Hsla::from(rgba(0x222227FF)),
                secondary_fill: Hsla::from(rgba(0xD2D2E017)),
                tertiary_fill: Hsla::from(rgba(0xD2D2E029)),
                divider: Hsla::from(rgba(0xF0F0F81C)),
                hairline_border: Hsla::from(rgba(0xF0F0F826)),
                text_primary: Hsla::from(rgba(0xF5F5F7FF)),
                text_secondary: Hsla::from(rgba(0xA2A2AAFF)),
                text_tertiary: Hsla::from(rgba(0x84848DFF)),
                accent: Hsla::from(rgba(0x459FFFFF)),
                accent_tint: Hsla::from(rgba(0x459FFF2E)),
                green: Hsla::from(rgba(0x34D058FF)),
                orange: Hsla::from(rgba(0xFBBF24FF)),
                purple: Hsla::from(rgba(0x9F7AEAFF)),
                red: Hsla::from(rgba(0xFF6B6BFF)),
                on_accent: Hsla::from(rgba(0x0B0B0DFF)),
                nav_bar_bg: Hsla::from(rgba(0x0B0B0DF5)),
            },
        }
    }

    /// Overrides the primary accent color and automatically updates `accent_tint`.
    pub fn with_accent(mut self, accent: Hsla) -> Self {
        self.accent = accent;
        let alpha = if self.mode.is_dark() { 0.18 } else { 0.11 };
        self.accent_tint = hsla(accent.h, accent.s, accent.l, alpha);
        self
    }

    /// Overrides the grouped canvas background color.
    pub fn with_canvas_bg(mut self, color: Hsla) -> Self {
        self.grouped_canvas_bg = color;
        self
    }

    /// Overrides card / grouped list surface background color.
    pub fn with_surface_bg(mut self, color: Hsla) -> Self {
        self.grouped_surface_bg = color;
        self
    }

    /// Overrides primary label color.
    pub fn with_text_primary(mut self, color: Hsla) -> Self {
        self.text_primary = color;
        self
    }

    /// Overrides divider / hairline border color.
    pub fn with_divider(mut self, color: Hsla) -> Self {
        self.divider = color;
        self.hairline_border = color;
        self
    }

    /// Selects the higher-contrast ink (`#FFFFFF` or `#161618`) against `bg` using exact
    /// WCAG 2.1 relative luminance.
    pub fn contrasting_foreground(bg: Hsla) -> Hsla {
        fn srgb_to_linear(c: f32) -> f32 {
            let c = c.clamp(0.0, 1.0);
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        }
        let rgb = gpui::Rgba::from(bg);
        let lum = 0.2126 * srgb_to_linear(rgb.r)
            + 0.7152 * srgb_to_linear(rgb.g)
            + 0.0722 * srgb_to_linear(rgb.b);
        let white_contrast = 1.05 / (lum + 0.05);
        let dark_lum = 0.2126 * srgb_to_linear(0x16 as f32 / 255.0)
            + 0.7152 * srgb_to_linear(0x16 as f32 / 255.0)
            + 0.0722 * srgb_to_linear(0x18 as f32 / 255.0);
        let dark_contrast = (lum + 0.05) / (dark_lum + 0.05);
        if white_contrast >= dark_contrast {
            Hsla::from(rgba(0xFFFFFFFF))
        } else {
            Hsla::from(rgba(0x161618FF))
        }
    }

    /// Composites `fg` over `bg` and picks the higher-contrast foreground ink (`#FFFFFF` or `#161618`).
    pub fn contrasting_foreground_over(fg: Hsla, bg: Hsla) -> Hsla {
        let f = gpui::Rgba::from(fg);
        let b = gpui::Rgba::from(bg);
        let a = f.a.clamp(0.0, 1.0);
        let composited = gpui::Rgba {
            r: f.r * a + b.r * (1.0 - a),
            g: f.g * a + b.g * (1.0 - a),
            b: f.b * a + b.b * (1.0 - a),
            a: 1.0,
        };
        Self::contrasting_foreground(Hsla::from(composited))
    }
    /// Returns `true` when the window viewport width is at least `640.0` logical pixels (desktop/macOS).
    #[deprecated(note = "Use resolve_ui_environment(window, cx) instead")]
    pub fn is_desktop_viewport(window: &gpui::Window) -> bool {
        f32::from(window.viewport_size().width) >= 640.0
    }
}

#[derive(Clone, Copy, Debug)]
struct GlobalUiEnvironment(UiEnvironment);

impl gpui::Global for GlobalUiEnvironment {}

/// Overrides the active [`UiEnvironment`] (`TargetPlatform` + `InputModality`) globally for `cx`.
/// `ViewportClass` continues to resolve dynamically from the window's logical width.
pub fn set_ui_environment(cx: &mut gpui::App, env: UiEnvironment) {
    cx.set_global(GlobalUiEnvironment(env));
}

/// Resolves the active [`UiEnvironment`] for `window` and `cx`, dynamically computing
/// `ViewportClass` from `window.viewport_size().width` while keeping `TargetPlatform` and
/// `InputModality` strictly independent of pixel width.
pub fn resolve_ui_environment(window: &gpui::Window, cx: &gpui::App) -> UiEnvironment {
    let base = cx
        .try_global::<GlobalUiEnvironment>()
        .map(|g| g.0)
        .unwrap_or_default();
    base.with_viewport_width(f32::from(window.viewport_size().width))
}

pub(crate) fn focus_ring_overlay(corner_radius: f32, smoothing: f32, color: Hsla) -> gpui::Div {
    use gpui::{Styled, div, px};
    div()
        .absolute()
        .inset(px(-3.0))
        .border(px(2.0))
        .border_color(color)
        .continuous_rounded((corner_radius + 3.0).max(4.0), smoothing)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surface_palette_supports_accent_and_polarity_without_glass() {
        let custom = SurfacePalette::for_mode(ThemeMode::Light)
            .with_accent(hsla(0.38, 0.75, 0.45, 1.0));
        assert!((custom.accent.h - 0.38).abs() < 1e-5);
        assert!((custom.accent_tint.a - 0.11).abs() < 1e-5);
        let dark = SurfacePalette::for_mode(ThemeMode::Dark);
        assert!(dark.grouped_canvas_bg.l < dark.grouped_surface_bg.l);
    }

    #[cfg(feature = "glass")]
    #[test]
    fn theme_variants_stay_bounded() {
        let theme = GlassTheme::from_preset(GlassPreset::Regular, ThemeMode::Dark);
        let clear = theme.clear_material();
        let frosted = theme.frosted_material();
        assert!(clear.frost < frosted.frost);
        assert!(clear.tint_amount < frosted.tint_amount);
        assert!(theme.mode.is_dark());
    }
}
