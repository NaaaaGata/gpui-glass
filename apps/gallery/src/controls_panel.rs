use gpui::{
    Context, Entity, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use liquid_glass_engine::{GlassMaterial, GlassPreset, GlassThemeMode, glass_surface};
use liquid_glass_ui::{
    GlassButton, GlassButtonSize, GlassButtonVariant, GlassIcon, GlassTheme, SegmentedControl,
    Slider, Toggle,
};

use crate::background::BackgroundPattern;
use crate::gallery_view::GalleryView;

fn param_slider(
    id: &'static str,
    label: &'static str,
    value_text: String,
    value: f32,
    min: f32,
    max: f32,
    theme: GlassTheme,
    view: Entity<GalleryView>,
    apply: impl Fn(&mut GalleryView, f32) + 'static,
) -> Slider {
    Slider::new(id, value, min, max, theme)
        .label(label)
        .value_text(SharedString::from(value_text))
        .on_change(move |v, _w, cx| {
            view.update(cx, |state, cx| {
                apply(state, v);
                cx.notify();
            });
        })
}

/// Right-side translucent Liquid Glass inspector panel allowing live tuning of every
/// optical, geometric, lighting, and morphing parameter.
pub fn render_controls_panel(
    view: &GalleryView,
    entity: Entity<GalleryView>,
    theme: GlassTheme,
    _window: &mut Window,
    _cx: &mut Context<GalleryView>,
) -> impl IntoElement {
    let mut panel_mat = theme.material;
    panel_mat.corner_radius = 24.0;
    panel_mat.frost = (panel_mat.frost + 0.12).min(0.92);

    let preset_idx = match view.preset {
        GlassPreset::Regular => 0,
        GlassPreset::Clear => 1,
        GlassPreset::Frosted => 2,
        GlassPreset::Prominent => 3,
    };

    let e_preset = entity.clone();
    let e_mode = entity.clone();
    let e_pattern = entity.clone();
    let e_anim = entity.clone();
    let e_reset = entity.clone();

    let header = div()
        .w_full()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(1.0))
                .child(
                    div()
                        .text_size(px(15.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.palette.text_primary)
                        .child("Optical Parameters"),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(theme.palette.text_secondary)
                        .child("Shared live across all components"),
                ),
        )
        .child(
            GlassButton::new("reset-params", "Reset", theme)
                .size(GlassButtonSize::Small)
                .variant(GlassButtonVariant::Clear)
                .on_click(move |_, _, cx| {
                    e_reset.update(cx, |s, cx| {
                        s.reset_defaults();
                        cx.notify();
                    });
                }),
        );

    let preset_selector = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(5.0))
        .child(
            div()
                .text_size(px(11.5))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(theme.palette.text_secondary)
                .child("Material Preset"),
        )
        .child(
            SegmentedControl::new(
                "preset-seg",
                vec![
                    "Regular".into(),
                    "Clear".into(),
                    "Frosted".into(),
                    "Accent".into(),
                ],
                preset_idx,
                theme,
            )
            .compact(true)
            .on_change(move |idx, _, cx| {
                e_preset.update(cx, |s, cx| {
                    let preset = match idx {
                        1 => GlassPreset::Clear,
                        2 => GlassPreset::Frosted,
                        3 => GlassPreset::Prominent,
                        _ => GlassPreset::Regular,
                    };
                    s.set_preset(preset);
                    cx.notify();
                });
            }),
        );

    let pattern_selector = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(5.0))
        .child(
            div()
                .text_size(px(11.5))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(theme.palette.text_secondary)
                .child("Backdrop Pattern"),
        )
        .child(
            SegmentedControl::new(
                "pattern-seg",
                vec!["Grid & Orbs".into(), "Stripes".into(), "Bars & Text".into()],
                view.pattern.index(),
                theme,
            )
            .compact(true)
            .on_change(move |idx, _, cx| {
                e_pattern.update(cx, |s, cx| {
                    s.pattern = BackgroundPattern::from_index(idx);
                    cx.notify();
                });
            }),
        );

    let toggles_row = div()
        .w_full()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .child(
            Toggle::new("ctrl-dark-mode", view.mode.is_dark(), theme)
                .label("Dark Mode")
                .on_change(move |on, _, cx| {
                    e_mode.update(cx, |s, cx| {
                        s.set_mode(if on {
                            GlassThemeMode::Dark
                        } else {
                            GlassThemeMode::Light
                        });
                        cx.notify();
                    });
                }),
        )
        .child(
            Toggle::new("ctrl-animate-bg", view.animate_bg, theme)
                .label("Motion")
                .on_change(move |on, _, cx| {
                    e_anim.update(cx, |s, cx| {
                        s.animate_bg = on;
                        cx.notify();
                    });
                }),
        );

    let m = view.material;
    let sliders = div()
        .id("controls-scroll")
        .w_full()
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .pr(px(4.0))
        .pb(px(12.0))
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(param_slider(
            "s-blur",
            "Blur Radius",
            format!("{:.1} px", m.blur_radius),
            m.blur_radius,
            0.0,
            36.0,
            theme,
            entity.clone(),
            |s, v| s.material.blur_radius = v,
        ))
        .child(param_slider(
            "s-frost",
            "Frost Diffusion",
            format!("{:.2}", m.frost),
            m.frost,
            0.0,
            1.0,
            theme,
            entity.clone(),
            |s, v| s.material.frost = v,
        ))
        .child(param_slider(
            "s-refraction",
            "Optical Refraction",
            format!("{:.2}", m.refraction),
            m.refraction,
            0.0,
            2.0,
            theme,
            entity.clone(),
            |s, v| s.material.refraction = v,
        ))
        .child(param_slider(
            "s-dispersion",
            "Chromatic Aberration",
            format!("{:.2}", m.dispersion),
            m.dispersion,
            0.0,
            1.0,
            theme,
            entity.clone(),
            |s, v| s.material.dispersion = v,
        ))
        .child(param_slider(
            "s-thickness",
            "Glass Thickness",
            format!("{:.1} px", m.thickness),
            m.thickness,
            4.0,
            48.0,
            theme,
            entity.clone(),
            |s, v| s.material.thickness = v,
        ))
        .child(param_slider(
            "s-curvature",
            "Dome Curvature",
            format!("{:.2}", m.curvature),
            m.curvature,
            0.3,
            2.5,
            theme,
            entity.clone(),
            |s, v| s.material.curvature = v,
        ))
        .child(param_slider(
            "s-light-angle",
            "Light Angle",
            format!("{:.0}°", m.light_angle_deg),
            m.light_angle_deg,
            -180.0,
            180.0,
            theme,
            entity.clone(),
            |s, v| s.material.light_angle_deg = v,
        ))
        .child(param_slider(
            "s-light-int",
            "Light Intensity",
            format!("{:.2}", m.light_intensity),
            m.light_intensity,
            0.0,
            1.8,
            theme,
            entity.clone(),
            |s, v| s.material.light_intensity = v,
        ))
        .child(param_slider(
            "s-rim",
            "Rim Highlight",
            format!("{:.2}", m.rim_intensity),
            m.rim_intensity,
            0.0,
            2.0,
            theme,
            entity.clone(),
            |s, v| s.material.rim_intensity = v,
        ))
        .child(param_slider(
            "s-opacity",
            "Surface Opacity",
            format!("{:.2}", m.opacity),
            m.opacity,
            0.15,
            1.0,
            theme,
            entity.clone(),
            |s, v| s.material.opacity = v,
        ))
        .child(param_slider(
            "s-radius",
            "Corner Radius",
            format!("{:.1} px", m.corner_radius),
            m.corner_radius,
            4.0,
            44.0,
            theme,
            entity.clone(),
            |s, v| s.material.corner_radius = v,
        ))
        .child(param_slider(
            "s-smoothing",
            "Squircle Smoothing",
            format!("{:.2}", m.corner_smoothing),
            m.corner_smoothing,
            0.0,
            1.0,
            theme,
            entity.clone(),
            |s, v| s.material.corner_smoothing = v,
        ))
        .child(param_slider(
            "s-contrast",
            "Adaptive Contrast",
            format!("{:.2}", m.adaptive_contrast),
            m.adaptive_contrast,
            0.0,
            1.0,
            theme,
            entity.clone(),
            |s, v| s.material.adaptive_contrast = v,
        ))
        .child(param_slider(
            "s-morph-k",
            "Morph Smoothness k",
            format!("{:.1} px", view.morph_smoothness),
            view.morph_smoothness,
            0.0,
            60.0,
            theme,
            entity.clone(),
            |s, v| s.morph_smoothness = v,
        ))
        .child(param_slider(
            "s-morph-sep",
            "Morph Separation",
            format!("{:.0} px", view.morph_separation),
            view.morph_separation,
            12.0,
            180.0,
            theme,
            entity,
            |s, v| {
                s.morph_separation = v;
                s.morph_auto_orbit = false;
            },
        ));

    let _ = (GlassIcon::Sliders, GlassMaterial::default());

    glass_surface("controls-panel", panel_mat, theme.mode)
        .w(px(336.0))
        .h_full()
        .p(px(16.0))
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(header)
        .child(preset_selector)
        .child(pattern_selector)
        .child(toggles_row)
        .child(div().w_full().h(px(1.0)).bg(theme.palette.divider))
        .child(sliders)
}
