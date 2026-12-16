use gpui::{BoxShadow, Bounds, Corners, Hsla, LiquidGlassSpec, Pixels, hsla, point, px};

use crate::morph::GlassMorphConfig;

/// Visual polarity of the host interface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GlassThemeMode {
    #[default]
    Light,
    Dark,
}

impl GlassThemeMode {
    pub fn is_dark(self) -> bool {
        matches!(self, Self::Dark)
    }

    pub fn toggled(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }
}

/// Curated original optical presets (independent of proprietary Apple tokens).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GlassPreset {
    /// Balanced clear-center lens with crisp optical rim and moderate frost.
    #[default]
    Regular,
    /// Ultra-transparent refractive lens with minimal frost for floating controls.
    Clear,
    /// Deeper diffused frost for dense panels, sidebars, and popovers.
    Frosted,
    /// Accent-tinted luminous glass for primary actions and active indicators.
    Prominent,
}

/// Complete optical, geometric, and compositing configuration for a Liquid Glass surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlassMaterial {
    /// Gaussian / Dual-Kawase blur sigma in logical pixels.
    pub blur_radius: f32,
    /// Mix between crisp refracted optics (0.0) and diffused blur (1.0).
    pub frost: f32,
    /// Optical refraction strength along the bevel and interior lens.
    pub refraction: f32,
    /// RGB chromatic aberration spread factor.
    pub dispersion: f32,
    /// Rim bevel depth / optical thickness in logical pixels.
    pub thickness: f32,
    /// Lens dome curvature exponent.
    pub curvature: f32,
    /// Directional light angle in degrees.
    pub light_angle_deg: f32,
    /// Specular glint intensity.
    pub light_intensity: f32,
    /// Fresnel rim highlight intensity.
    pub rim_intensity: f32,
    /// Fresnel rim highlight band width in logical pixels.
    pub rim_width: f32,
    /// Overall glass opacity.
    pub opacity: f32,
    /// Backdrop color vibrancy multiplier.
    pub saturation: f32,
    /// Default corner radius in logical pixels.
    pub corner_radius: f32,
    /// Superellipse corner smoothing factor (0.0 = circular, 1.0 = squircle).
    pub corner_smoothing: f32,
    /// Primary tint color layer.
    pub tint: Hsla,
    /// Blend weight of primary tint (0.0..=1.0).
    pub tint_amount: f32,
    /// Secondary material tint / luminosity layer.
    pub secondary_tint: Hsla,
    /// Blend weight of secondary tint (0.0..=1.0).
    pub secondary_tint_amount: f32,
    /// Analytic inner shadow intensity inside the glass edge.
    pub inner_shadow_strength: f32,
    /// Outer drop shadow intensity around the glass element.
    pub outer_shadow_strength: f32,
    /// Adaptive contrast gain driven by sampled background luminance.
    pub adaptive_contrast: f32,
    /// Opposing caustic bounce glow intensity.
    pub caustic_intensity: f32,
}

impl Default for GlassMaterial {
    fn default() -> Self {
        Self::preset(GlassPreset::Regular, GlassThemeMode::Light)
    }
}

impl GlassMaterial {
    /// Constructs an original optical glass material preset tuned for `mode`.
    pub fn preset(preset: GlassPreset, mode: GlassThemeMode) -> Self {
        let (tint, tint_amount, secondary_tint, secondary_tint_amount) = match (preset, mode) {
            (GlassPreset::Regular, GlassThemeMode::Light) => (
                hsla(0.58, 0.16, 0.96, 0.75),
                0.16,
                hsla(0.56, 0.20, 0.99, 0.65),
                0.14,
            ),
            (GlassPreset::Regular, GlassThemeMode::Dark) => (
                hsla(0.61, 0.18, 0.14, 0.82),
                0.28,
                hsla(0.58, 0.24, 0.34, 0.45),
                0.18,
            ),
            (GlassPreset::Clear, GlassThemeMode::Light) => (
                hsla(0.58, 0.10, 0.98, 0.55),
                0.06,
                hsla(0.54, 0.16, 1.0, 0.40),
                0.08,
            ),
            (GlassPreset::Clear, GlassThemeMode::Dark) => (
                hsla(0.62, 0.14, 0.12, 0.60),
                0.12,
                hsla(0.58, 0.20, 0.40, 0.35),
                0.10,
            ),
            (GlassPreset::Frosted, GlassThemeMode::Light) => (
                hsla(0.59, 0.12, 0.96, 0.85),
                0.30,
                hsla(0.57, 0.18, 0.99, 0.70),
                0.22,
            ),
            (GlassPreset::Frosted, GlassThemeMode::Dark) => (
                hsla(0.62, 0.16, 0.12, 0.88),
                0.44,
                hsla(0.60, 0.22, 0.28, 0.50),
                0.24,
            ),
            (GlassPreset::Prominent, GlassThemeMode::Light) => (
                hsla(0.58, 0.86, 0.52, 0.88),
                0.46,
                hsla(0.54, 0.90, 0.72, 0.65),
                0.24,
            ),
            (GlassPreset::Prominent, GlassThemeMode::Dark) => (
                hsla(0.58, 0.88, 0.54, 0.88),
                0.48,
                hsla(0.54, 0.92, 0.68, 0.60),
                0.26,
            ),
        };

        match preset {
            GlassPreset::Regular => Self {
                blur_radius: 11.0,
                frost: 0.48,
                refraction: 0.95,
                dispersion: 0.32,
                thickness: 22.0,
                curvature: 1.05,
                light_angle_deg: -48.0,
                light_intensity: 0.65,
                rim_intensity: 0.95,
                rim_width: 2.6,
                opacity: 1.0,
                saturation: 1.32,
                corner_radius: 22.0,
                corner_smoothing: 0.68,
                tint,
                tint_amount,
                secondary_tint,
                secondary_tint_amount,
                inner_shadow_strength: 0.38,
                outer_shadow_strength: 0.65,
                adaptive_contrast: 0.72,
                caustic_intensity: 0.34,
            },
            GlassPreset::Clear => Self {
                blur_radius: 5.5,
                frost: 0.24,
                refraction: 1.25,
                dispersion: 0.44,
                thickness: 24.0,
                curvature: 0.92,
                light_angle_deg: -48.0,
                light_intensity: 0.80,
                rim_intensity: 1.15,
                rim_width: 2.8,
                opacity: 1.0,
                saturation: 1.25,
                corner_radius: 22.0,
                corner_smoothing: 0.68,
                tint,
                tint_amount,
                secondary_tint,
                secondary_tint_amount,
                inner_shadow_strength: 0.25,
                outer_shadow_strength: 0.45,
                adaptive_contrast: 0.65,
                caustic_intensity: 0.42,
            },
            GlassPreset::Frosted => Self {
                blur_radius: 22.0,
                frost: 0.86,
                refraction: 0.72,
                dispersion: 0.20,
                thickness: 26.0,
                curvature: 1.15,
                light_angle_deg: -48.0,
                light_intensity: 0.55,
                rim_intensity: 0.82,
                rim_width: 2.4,
                opacity: 1.0,
                saturation: 1.42,
                corner_radius: 24.0,
                corner_smoothing: 0.70,
                tint,
                tint_amount,
                secondary_tint,
                secondary_tint_amount,
                inner_shadow_strength: 0.44,
                outer_shadow_strength: 0.80,
                adaptive_contrast: 0.80,
                caustic_intensity: 0.24,
            },
            GlassPreset::Prominent => Self {
                blur_radius: 10.0,
                frost: 0.42,
                refraction: 1.05,
                dispersion: 0.34,
                thickness: 20.0,
                curvature: 1.0,
                light_angle_deg: -48.0,
                light_intensity: 0.78,
                rim_intensity: 1.10,
                rim_width: 2.6,
                opacity: 1.0,
                saturation: 1.45,
                corner_radius: 20.0,
                corner_smoothing: 0.68,
                tint,
                tint_amount,
                secondary_tint,
                secondary_tint_amount,
                inner_shadow_strength: 0.34,
                outer_shadow_strength: 0.72,
                adaptive_contrast: 0.55,
                caustic_intensity: 0.38,
            },
        }
    }

    /// Re-adapts only the tint layers when switching between Light and Dark modes while
    /// preserving any interactive slider overrides (blur, refraction, dispersion, etc.).
    pub fn adapted_for_mode(mut self, mode: GlassThemeMode, preset: GlassPreset) -> Self {
        let base = Self::preset(preset, mode);
        self.tint = base.tint;
        self.tint_amount = base.tint_amount;
        self.secondary_tint = base.secondary_tint;
        self.secondary_tint_amount = base.secondary_tint_amount;
        self
    }

    pub fn with_tint(mut self, tint: Hsla, amount: f32) -> Self {
        self.tint = tint;
        self.tint_amount = amount.clamp(0.0, 1.0);
        self
    }

    pub fn with_corner_radius(mut self, radius: f32) -> Self {
        self.corner_radius = radius.max(0.0);
        self
    }

    pub fn hovered(mut self) -> Self {
        self.rim_intensity = (self.rim_intensity * 1.18).min(2.0);
        self.light_intensity = (self.light_intensity * 1.15).min(2.0);
        self.refraction = (self.refraction * 1.08).min(2.0);
        self
    }

    pub fn pressed(mut self) -> Self {
        self.refraction = (self.refraction * 1.24).min(2.0);
        self.dispersion = (self.dispersion * 1.20).min(1.0);
        self.thickness = (self.thickness * 1.15).min(64.0);
        self.rim_intensity = (self.rim_intensity * 1.25).min(2.0);
        self.inner_shadow_strength = (self.inner_shadow_strength + 0.16).min(1.0);
        self
    }

    pub fn elevated(mut self) -> Self {
        self.outer_shadow_strength = (self.outer_shadow_strength * 1.35).min(1.5);
        self.rim_intensity = (self.rim_intensity * 1.12).min(2.0);
        self.frost = (self.frost + 0.14).min(0.96);
        self
    }

    pub fn disabled(mut self) -> Self {
        self.opacity *= 0.58;
        self.refraction *= 0.45;
        self.rim_intensity *= 0.55;
        self
    }

    /// Converts this logical material description into a GPU `LiquidGlassSpec`.
    pub fn to_spec(
        self,
        bounds: Bounds<Pixels>,
        corner_radii: Corners<Pixels>,
        mode: GlassThemeMode,
        morph: Option<GlassMorphConfig>,
    ) -> LiquidGlassSpec {
        let (partner_bounds, partner_corner_radii, morph_weight, morph_smoothness) = match morph {
            Some(m) => (
                m.partner.map(|p| p.bounds),
                m.partner.map(|p| p.corner_radii),
                m.weight,
                px(m.smoothness),
            ),
            None => (None, None, 0.0, px(0.0)),
        };

        LiquidGlassSpec {
            bounds,
            corner_radii,
            corner_smoothing: self.corner_smoothing.clamp(0.0, 1.0),
            blur_radius: px(self.blur_radius.max(0.0)),
            frost: self.frost.clamp(0.0, 1.0),
            tint: self.tint,
            tint_amount: self.tint_amount.clamp(0.0, 1.0),
            secondary_tint: self.secondary_tint,
            secondary_tint_amount: self.secondary_tint_amount.clamp(0.0, 1.0),
            refraction: self.refraction,
            dispersion: self.dispersion.max(0.0),
            thickness: px(self.thickness.max(1.0)),
            curvature: self.curvature.max(0.2),
            light_angle: self.light_angle_deg.to_radians(),
            light_intensity: self.light_intensity.max(0.0),
            rim_intensity: self.rim_intensity.max(0.0),
            rim_width: px(self.rim_width.max(0.5)),
            saturation: self.saturation.max(0.0),
            opacity: self.opacity.clamp(0.0, 1.0),
            inner_shadow_strength: self.inner_shadow_strength.clamp(0.0, 1.0),
            adaptive_contrast: self.adaptive_contrast.clamp(0.0, 1.0),
            dark_mode: mode.is_dark(),
            partner_bounds,
            partner_corner_radii,
            morph_weight,
            morph_smoothness,
            caustic_intensity: self.caustic_intensity.max(0.0),
        }
    }

    /// Generates outside-clipped ambient and contact drop shadows matching Light/Dark mode.
    pub fn outer_shadows(self, mode: GlassThemeMode) -> Vec<BoxShadow> {
        let s = (self.outer_shadow_strength * self.opacity).max(0.0);
        if s <= 0.01 {
            return Vec::new();
        }
        let (ambient_a, contact_a) = if mode.is_dark() {
            ((0.36 * s).min(0.65), (0.28 * s).min(0.55))
        } else {
            ((0.14 * s).min(0.40), (0.10 * s).min(0.30))
        };
        vec![
            BoxShadow {
                color: hsla(0.0, 0.0, 0.0, ambient_a),
                offset: point(px(0.0), px(8.0)),
                blur_radius: px(24.0),
                spread_radius: px(0.0),
                inset: false,
            },
            BoxShadow {
                color: hsla(0.0, 0.0, 0.0, contact_a),
                offset: point(px(0.0), px(1.5)),
                blur_radius: px(4.0),
                spread_radius: px(0.0),
                inset: false,
            },
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::size;

    #[test]
    fn presets_and_spec_conversion() {
        let regular_light = GlassMaterial::preset(GlassPreset::Regular, GlassThemeMode::Light);
        let clear_dark = GlassMaterial::preset(GlassPreset::Clear, GlassThemeMode::Dark);
        assert!(clear_dark.refraction > regular_light.refraction);
        assert!(clear_dark.frost < regular_light.frost);

        let spec = regular_light.to_spec(
            Bounds::new(point(px(10.0), px(20.0)), size(px(120.0), px(48.0))),
            Corners::all(px(16.0)),
            GlassThemeMode::Dark,
            None,
        );
        assert!(spec.dark_mode);
        assert!((spec.light_angle - (-48.0_f32).to_radians()).abs() < 1e-5);
        assert_eq!(regular_light.outer_shadows(GlassThemeMode::Dark).len(), 2);
    }
}
