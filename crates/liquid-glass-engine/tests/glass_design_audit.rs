use gpui::{Hsla, Rgba, hsla, rgba};
use liquid_glass_engine::{GlassMaterial, GlassPalette, GlassPreset, GlassThemeMode};

fn srgb_channel_to_linear(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn composite_over(fg: Hsla, bg_opaque: Rgba) -> Rgba {
    let f = Rgba::from(fg);
    let a = f.a.clamp(0.0, 1.0);
    Rgba {
        r: f.r * a + bg_opaque.r * (1.0 - a),
        g: f.g * a + bg_opaque.g * (1.0 - a),
        b: f.b * a + bg_opaque.b * (1.0 - a),
        a: 1.0,
    }
}

fn relative_luminance(rgb: Rgba) -> f32 {
    0.2126 * srgb_channel_to_linear(rgb.r)
        + 0.7152 * srgb_channel_to_linear(rgb.g)
        + 0.0722 * srgb_channel_to_linear(rgb.b)
}

fn contrast_ratio_over_opaque(fg: Hsla, bg_opaque: Rgba) -> f32 {
    let fg_rgb = composite_over(fg, bg_opaque);
    let l1 = relative_luminance(fg_rgb);
    let l2 = relative_luminance(bg_opaque);
    let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

fn check_glass_contrast(
    failures: &mut Vec<String>,
    label: &str,
    fg: Hsla,
    bg_opaque: Rgba,
    min_ratio: f32,
) {
    let ratio = contrast_ratio_over_opaque(fg, bg_opaque);
    if ratio < min_ratio {
        failures.push(format!(
            "{label}: ratio={ratio:.2}:1 < required {min_ratio:.2}:1"
        ));
    }
}

/// Estimates the effective frosted glass backing RGB by compositing the Regular preset's
/// primary and secondary tints over a representative Light or Dark canvas backdrop.
fn estimated_glass_backing(mode: GlassThemeMode) -> Rgba {
    let canvas = match mode {
        GlassThemeMode::Light => hsla(0.67, 0.16, 0.95, 1.0),
        GlassThemeMode::Dark => hsla(0.67, 0.10, 0.05, 1.0),
    };
    let regular = GlassMaterial::preset(GlassPreset::Regular, mode);
    let base = Rgba::from(canvas);
    let tint_a = (regular.tint.a * regular.tint_amount).clamp(0.0, 1.0);
    let after_primary = composite_over(
        hsla(regular.tint.h, regular.tint.s, regular.tint.l, tint_a),
        base,
    );
    let sec_a = (regular.secondary_tint.a * regular.secondary_tint_amount).clamp(0.0, 1.0);
    composite_over(
        hsla(
            regular.secondary_tint.h,
            regular.secondary_tint.s,
            regular.secondary_tint.l,
            sec_a,
        ),
        after_primary,
    )
}

#[test]
fn glass_palette_wcag_contrast_audit() {
    let mut failures = Vec::new();
    for mode in [GlassThemeMode::Light, GlassThemeMode::Dark] {
        let palette = GlassPalette::for_mode(mode);
        let backing = estimated_glass_backing(mode);
        let tag = if mode.is_dark() { "Dark" } else { "Light" };

        check_glass_contrast(
            &mut failures,
            &format!("{tag}.text_primary on glass backing"),
            palette.text_primary,
            backing,
            7.0,
        );
        check_glass_contrast(
            &mut failures,
            &format!("{tag}.text_secondary on glass backing"),
            palette.text_secondary,
            backing,
            4.5,
        );
        check_glass_contrast(
            &mut failures,
            &format!("{tag}.accent on glass backing"),
            palette.accent,
            backing,
            4.5,
        );
        check_glass_contrast(
            &mut failures,
            &format!("{tag}.destructive on glass backing"),
            palette.destructive,
            backing,
            4.5,
        );
        check_glass_contrast(
            &mut failures,
            &format!("{tag}.success on glass backing"),
            palette.success,
            backing,
            4.5,
        );
        // WCAG 2.1 SC 1.4.11 Non-text Contrast (>= 3.0:1) for inactive Toggle/Slider tracks
        check_glass_contrast(
            &mut failures,
            &format!("{tag}.track_inactive on glass backing"),
            palette.track_inactive,
            backing,
            3.0,
        );

        let prominent = GlassMaterial::preset(GlassPreset::Prominent, mode);
        let prominent_backing = composite_over(prominent.tint, backing);
        check_glass_contrast(
            &mut failures,
            &format!("{tag}.text_on_prominent on Prominent tint"),
            palette.text_on_prominent,
            prominent_backing,
            4.5,
        );

        let (destructive_tint, destructive_amount) = if mode.is_dark() {
            (Hsla::from(rgba(0xB8242CEB)), 0.84)
        } else {
            (palette.destructive, 0.88)
        };
        let destructive_backing = composite_over(
            hsla(
                destructive_tint.h,
                destructive_tint.s,
                destructive_tint.l,
                (destructive_tint.a * destructive_amount).clamp(0.0, 1.0),
            ),
            backing,
        );
        check_glass_contrast(
            &mut failures,
            &format!("{tag}.text_on_prominent on Destructive tint"),
            palette.text_on_prominent,
            destructive_backing,
            4.5,
        );
    }

    assert!(
        failures.is_empty(),
        "WCAG 2.1 GlassPalette audit failures:\n  - {}",
        failures.join("\n  - ")
    );
}

#[test]
fn glass_presets_and_state_modifiers_audit() {
    let presets = [
        GlassPreset::Regular,
        GlassPreset::Clear,
        GlassPreset::Frosted,
        GlassPreset::Prominent,
    ];

    for mode in [GlassThemeMode::Light, GlassThemeMode::Dark] {
        for preset in presets {
            let m = GlassMaterial::preset(preset, mode);
            assert!(
                (m.corner_smoothing - 0.65).abs() < 1e-6,
                "{preset:?} in {mode:?} corner_smoothing={} != 0.65",
                m.corner_smoothing
            );
            assert!(m.opacity > 0.0 && m.opacity <= 1.0);
            assert!(m.corner_radius > 0.0);

            let hovered = m.hovered();
            assert!(hovered.rim_intensity > m.rim_intensity);
            assert!(hovered.light_intensity > m.light_intensity);
            assert!(hovered.refraction > m.refraction);

            let pressed = m.pressed();
            assert!(pressed.refraction > m.refraction);
            assert!(pressed.dispersion > m.dispersion);
            assert!(pressed.thickness > m.thickness);
            assert!(pressed.inner_shadow_strength > m.inner_shadow_strength);

            let elevated = m.elevated();
            assert!(elevated.outer_shadow_strength > m.outer_shadow_strength);
            assert!(elevated.frost > m.frost);
            assert!(elevated.rim_intensity > m.rim_intensity);

            let disabled = m.disabled();
            assert!(disabled.opacity < m.opacity);
            assert!(disabled.refraction < m.refraction);
            assert!(disabled.rim_intensity < m.rim_intensity);

            let no_shadow = m.without_outer_shadow();
            assert!((no_shadow.outer_shadow_strength - 0.0).abs() < 1e-6);
            assert!(no_shadow.outer_shadows(mode).is_empty());
        }

        let clear = GlassMaterial::preset(GlassPreset::Clear, mode);
        let regular = GlassMaterial::preset(GlassPreset::Regular, mode);
        let frosted = GlassMaterial::preset(GlassPreset::Frosted, mode);
        assert!(
            clear.frost < regular.frost && regular.frost < frosted.frost,
            "Expected Clear.frost ({}) < Regular.frost ({}) < Frosted.frost ({}) in {mode:?}",
            clear.frost,
            regular.frost,
            frosted.frost
        );
        assert!(clear.blur_radius < regular.blur_radius && regular.blur_radius < frosted.blur_radius);
    }
}
