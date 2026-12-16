use gpui::{Hsla, hsla};
use liquid_glass_engine::{GlassMaterial, GlassPalette, GlassPreset, GlassThemeMode};

/// Shared theme context passed to every component in `liquid-glass-ui` so all
/// controls derive their optics, colors, and contrast from a single `GlassMaterial`.
#[derive(Clone, Copy, Debug)]
pub struct GlassTheme {
    pub mode: GlassThemeMode,
    pub material: GlassMaterial,
    pub palette: GlassPalette,
}

impl Default for GlassTheme {
    fn default() -> Self {
        Self::new(GlassThemeMode::Light, GlassMaterial::default())
    }
}

impl GlassTheme {
    pub fn new(mode: GlassThemeMode, material: GlassMaterial) -> Self {
        Self {
            mode,
            material,
            palette: GlassPalette::for_mode(mode),
        }
    }

    pub fn from_preset(preset: GlassPreset, mode: GlassThemeMode) -> Self {
        Self::new(mode, GlassMaterial::preset(preset, mode))
    }

    /// Clean semantic surface palette for non-glass continuous geometry components
    /// (`InsetGroupedList`, `SettingsSection`, `FormSection`, `NavigationHeader`, etc.).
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
        m.frost = (m.frost + 0.32).min(0.95);
        m.tint_amount = (m.tint_amount + 0.14).min(0.65);
        m
    }
}

/// Original clean-room semantic colors for non-glass structural UI components.
/// Hierarchy relies purely on clean tonal separation, shape, spacing, and typography.
#[derive(Clone, Copy, Debug)]
pub struct SurfacePalette {
    pub mode: GlassThemeMode,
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

impl SurfacePalette {
    /// Original light/dark palette pairs designed for clear non-glass contrast.
    pub fn for_mode(mode: GlassThemeMode) -> Self {
        match mode {
            GlassThemeMode::Light => Self {
                mode,
                grouped_canvas_bg: hsla(0.62, 0.12, 0.95, 1.0),
                grouped_surface_bg: hsla(0.0, 0.0, 1.0, 1.0),
                grouped_surface_hover: hsla(0.60, 0.14, 0.96, 1.0),
                secondary_fill: hsla(0.60, 0.12, 0.92, 1.0),
                tertiary_fill: hsla(0.60, 0.10, 0.87, 1.0),
                divider: hsla(0.60, 0.08, 0.86, 1.0),
                hairline_border: hsla(0.60, 0.10, 0.84, 0.85),
                text_primary: hsla(0.62, 0.14, 0.11, 1.0),
                text_secondary: hsla(0.62, 0.08, 0.39, 1.0),
                text_tertiary: hsla(0.62, 0.06, 0.54, 1.0),
                accent: hsla(0.59, 0.88, 0.48, 1.0),
                accent_tint: hsla(0.59, 0.85, 0.52, 0.14),
                green: hsla(0.38, 0.72, 0.42, 1.0),
                orange: hsla(0.08, 0.88, 0.52, 1.0),
                purple: hsla(0.75, 0.68, 0.56, 1.0),
                red: hsla(0.99, 0.82, 0.52, 1.0),
                on_accent: hsla(0.0, 0.0, 1.0, 1.0),
                nav_bar_bg: hsla(0.62, 0.14, 0.97, 0.96),
            },
            GlassThemeMode::Dark => Self {
                mode,
                grouped_canvas_bg: hsla(0.63, 0.14, 0.08, 1.0),
                grouped_surface_bg: hsla(0.63, 0.12, 0.14, 1.0),
                grouped_surface_hover: hsla(0.63, 0.12, 0.18, 1.0),
                secondary_fill: hsla(0.63, 0.12, 0.21, 1.0),
                tertiary_fill: hsla(0.63, 0.10, 0.27, 1.0),
                divider: hsla(0.63, 0.10, 0.24, 1.0),
                hairline_border: hsla(0.63, 0.12, 0.27, 0.9),
                text_primary: hsla(0.60, 0.10, 0.96, 1.0),
                text_secondary: hsla(0.62, 0.08, 0.68, 1.0),
                text_tertiary: hsla(0.62, 0.06, 0.50, 1.0),
                accent: hsla(0.58, 0.92, 0.60, 1.0),
                accent_tint: hsla(0.58, 0.90, 0.60, 0.20),
                green: hsla(0.38, 0.72, 0.50, 1.0),
                orange: hsla(0.08, 0.90, 0.58, 1.0),
                purple: hsla(0.75, 0.72, 0.64, 1.0),
                red: hsla(0.99, 0.84, 0.60, 1.0),
                on_accent: hsla(0.0, 0.0, 1.0, 1.0),
                nav_bar_bg: hsla(0.63, 0.14, 0.11, 0.96),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_variants_stay_bounded() {
        let theme = GlassTheme::from_preset(GlassPreset::Regular, GlassThemeMode::Dark);
        let clear = theme.clear_material();
        let frosted = theme.frosted_material();
        assert!(clear.frost < frosted.frost);
        assert!(clear.tint_amount < frosted.tint_amount);
        assert!(theme.mode.is_dark());
        let surfaces = theme.surfaces();
        assert!(surfaces.grouped_canvas_bg.l < surfaces.grouped_surface_bg.l);
    }
}
