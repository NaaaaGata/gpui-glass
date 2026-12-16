use gpui::{AppContext, Context, Entity, Hsla, IntoElement, ParentElement, Render, Rgba, Styled, Window, div, px, rgba, size};
use liquid_glass_geometry::{
    CornerRadii, CornerSmoothing, InputModality, InsetEdges, TargetPlatform, ThemeMode,
    UiEnvironment, ViewportClass, viewport_from_width,
};
use liquid_glass_ui::*;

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

fn contrast_ratio(fg: Hsla, bg: Hsla) -> f32 {
    let bg_rgb = composite_over(bg, Rgba { r: 0.0, g: 0.0, b: 0.0, a: 1.0 });
    let fg_rgb = composite_over(fg, bg_rgb);
    let lum = |c: Rgba| {
        0.2126 * srgb_channel_to_linear(c.r)
            + 0.7152 * srgb_channel_to_linear(c.g)
            + 0.0722 * srgb_channel_to_linear(c.b)
    };
    let l1 = lum(fg_rgb);
    let l2 = lum(bg_rgb);
    let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

fn check_concentric_bounds(outer_r: f32, pad: f32, inner_r: f32) -> Result<(), &'static str> {
    let max_allowed = (outer_r - pad).max(0.0);
    if inner_r > max_allowed + 0.01 {
        return Err("broken_corners_or_concentricity: r_inner exceeds max(0, r_outer - pad)");
    }
    Ok(())
}

fn check_wcag_contrast(fg: Hsla, bg: Hsla, min_ratio: f32) -> Result<(), &'static str> {
    if contrast_ratio(fg, bg) < min_ratio {
        return Err("low_contrast_palette: WCAG 2.1 contrast below minimum");
    }
    Ok(())
}

fn check_platform_hit_target(viewport_width: f32, height: f32) -> Result<(), &'static str> {
    let min_h = if viewport_width < 640.0 { 44.0 } else { 28.0 };
    if height < min_h {
        return Err("insufficient_touch_target: height below platform minimum");
    }
    Ok(())
}

fn check_platform_form_rules(
    viewport_width: f32,
    layout: FormLayout,
    focus_style: InputFocusStyle,
    in_grouped_form_variant: TextInputVariant,
) -> Result<(), &'static str> {
    if matches!(
        in_grouped_form_variant,
        TextInputVariant::Filled | TextInputVariant::Outlined
    ) {
        return Err("grouped_form_grey_box_input: Filled/Outlined disallowed inside FormSection");
    }
    if viewport_width < 640.0 {
        if layout != FormLayout::Stacked {
            return Err("platform_layout_violation: <640px requires FormLayout::Stacked");
        }
        if focus_style == InputFocusStyle::DesktopAccessible {
            return Err("platform_focus_violation: <640px must not force DesktopAccessible focus");
        }
    }
    Ok(())
}

#[test]
fn probe_concentricity_positive_and_negative() {
    let outer = ConcentricContainer::new("outer", 24.0, 10.0);
    let inner = outer.inner_concentric();
    assert_eq!(inner.radii, CornerRadii::all(14.0));
    assert!((inner.smoothing - CornerSmoothing::APPLE_CONTINUOUS).abs() < 1e-6);

    // Positive control passes
    assert!(check_concentric_bounds(24.0, 10.0, inner.radii.top_left).is_ok());

    // Negative probe: inner radius larger than outer - padding is caught
    let err = check_concentric_bounds(24.0, 10.0, 20.0).unwrap_err();
    assert!(err.contains("broken_corners_or_concentricity"));

    // Zero clamping check
    let clamped = ConcentricContainer::new("clamped", 8.0, 14.0).inner_concentric();
    assert_eq!(clamped.radii, CornerRadii::zero());
    assert!(check_concentric_bounds(8.0, 14.0, clamped.radii.top_left).is_ok());
    assert!(check_concentric_bounds(8.0, 14.0, 2.0).is_err());
}

#[test]
fn probe_wcag_contrast_positive_and_negative() {
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        let p = SurfacePalette::for_mode(mode);
        assert!(check_wcag_contrast(p.text_primary, p.grouped_surface_bg, 7.0).is_ok());
        assert!(check_wcag_contrast(p.text_secondary, p.grouped_surface_bg, 4.5).is_ok());
        assert!(check_wcag_contrast(p.on_accent, p.accent, 4.5).is_ok());
        assert!(
            check_wcag_contrast(SurfacePalette::contrasting_foreground(p.green), p.green, 4.5)
                .is_ok()
        );
    }

    // Negative probes: pre-WCAG colors fail loudly
    let white = Hsla::from(rgba(0xFFFFFFFF));
    let old_blue = Hsla::from(rgba(0x0A7AFFFF));
    let old_green = Hsla::from(rgba(0x30C95AFF));
    let old_tertiary = Hsla::from(rgba(0x9A9AA2FF));
    assert!(check_wcag_contrast(white, old_blue, 4.5).is_err());
    assert!(check_wcag_contrast(white, old_green, 4.5).is_err());
    assert!(check_wcag_contrast(old_tertiary, white, 4.5).is_err());
}

#[test]
fn probe_platform_hit_targets_and_form_rules_positive_and_negative() {
    // Positive iOS (<640px) vs macOS (>=640px)
    assert!(check_platform_hit_target(430.0, 44.0).is_ok());
    assert!(check_platform_hit_target(1280.0, 28.0).is_ok());
    assert!(check_platform_hit_target(1280.0, 38.0).is_ok());

    // Negative probes
    assert!(check_platform_hit_target(430.0, 36.0).is_err());
    assert!(check_platform_hit_target(430.0, 28.0).is_err());
    assert!(check_platform_hit_target(1280.0, 24.0).is_err());

    // Positive platform form rules
    assert!(
        check_platform_form_rules(
            430.0,
            FormLayout::Stacked,
            InputFocusStyle::Adaptive,
            TextInputVariant::Borderless
        )
        .is_ok()
    );
    assert!(
        check_platform_form_rules(
            1280.0,
            FormLayout::Horizontal,
            InputFocusStyle::Adaptive,
            TextInputVariant::Borderless
        )
        .is_ok()
    );

    // Negative platform form probes
    assert!(
        check_platform_form_rules(
            430.0,
            FormLayout::Horizontal,
            InputFocusStyle::Adaptive,
            TextInputVariant::Borderless
        )
        .is_err()
    );
    assert!(
        check_platform_form_rules(
            430.0,
            FormLayout::Stacked,
            InputFocusStyle::DesktopAccessible,
            TextInputVariant::Borderless
        )
        .is_err()
    );
    assert!(
        check_platform_form_rules(
            1280.0,
            FormLayout::Horizontal,
            InputFocusStyle::Adaptive,
            TextInputVariant::Filled
        )
        .is_err()
    );
    assert!(
        check_platform_form_rules(
            1280.0,
            FormLayout::Horizontal,
            InputFocusStyle::Adaptive,
            TextInputVariant::Outlined
        )
        .is_err()
    );
}

struct AdaptiveViewportHost {
    state: Entity<TextInputState>,
    observed_desktop_focus: std::rc::Rc<std::cell::Cell<bool>>,
}

impl Render for AdaptiveViewportHost {
    #[allow(deprecated)]
    fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let desktop_focus = InputFocusStyle::Adaptive.resolves_desktop_focus(window);
        self.observed_desktop_focus.set(desktop_focus);
        let palette = SurfacePalette::for_mode(ThemeMode::Light);
        let is_mobile = f32::from(window.viewport_size().width) < 640.0;
        div()
            .size_full()
            .bg(palette.grouped_canvas_bg)
            .child(NavigationHeader::new("hdr", "Profile", palette).centered_title(is_mobile))
            .child(
                FormSection::new("frm", palette)
                    .layout(if is_mobile {
                        FormLayout::Stacked
                    } else {
                        FormLayout::Horizontal
                    })
                    .inline_input("name", "氏名", self.state.clone(), "氏名")
                    .row(
                        CapsuleButton::new("save", "保存", palette)
                            .height(if is_mobile { 44.0 } else { 32.0 }),
                    ),
            )
            .child(
                InsetGroupedList::new("igl", palette)
                    .padding_note_placeholder_probe(),
            )
    }
}

trait ProbeExt {
    fn padding_note_placeholder_probe(self) -> Self;
}

impl ProbeExt for InsetGroupedList {
    fn padding_note_placeholder_probe(self) -> Self {
        let p = SurfacePalette::for_mode(ThemeMode::Light);
        self.row(
            SettingsRow::new("r", "Row", p)
                .padding(InsetEdges::xy(16.0, 8.0))
                .value("OK"),
        )
    }
}

#[gpui::test]
fn probe_adaptive_focus_separates_mobile_ios_and_desktop_macos(cx: &mut gpui::TestAppContext) {
    let observed_focus = std::rc::Rc::new(std::cell::Cell::new(false));
    let observed_flag = observed_focus.clone();
    let (_view, vcx) = cx.add_window_view(|_, cx| AdaptiveViewportHost {
        state: cx.new(|cx| TextInputState::new(cx)),
        observed_desktop_focus: observed_flag,
    });
    vcx.simulate_resize(size(px(430.0), px(860.0)));
    vcx.run_until_parked();
    assert!(
        !observed_focus.get(),
        "Mobile <640px viewport must resolve Adaptive focus to CaretOnly (false)"
    );

    vcx.simulate_resize(size(px(1280.0), px(800.0)));
    vcx.run_until_parked();
    assert!(
        observed_focus.get(),
        "Desktop >=640px viewport must resolve Adaptive focus to DesktopAccessible (true)"
    );
}

fn check_env_hit_target(env: UiEnvironment, height: f32) -> Result<(), &'static str> {
    if height < env.min_hit_target_px() {
        return Err("insufficient_touch_target: height below UiEnvironment minimum");
    }
    Ok(())
}

#[test]
fn probe_decoupled_ui_environment_positive_and_negative() {
    // Narrow 430px MacOS + Pointer + Compact keeps macOS alignment & pointer targets
    let narrow_mac = UiEnvironment::new(
        TargetPlatform::MacOS,
        InputModality::Pointer,
        viewport_from_width(430.0),
    );
    assert_eq!(narrow_mac.viewport, ViewportClass::Compact);
    assert!(!narrow_mac.uses_mobile_chrome());
    assert!(!narrow_mac.requires_touch_target());
    assert!((narrow_mac.min_hit_target_px() - 28.0).abs() < 1e-6);
    assert!(InputFocusStyle::Adaptive.resolves_desktop_focus_in_env(narrow_mac));
    assert!(check_env_hit_target(narrow_mac, 34.0).is_ok());
    assert!(check_env_hit_target(narrow_mac, 24.0).is_err());

    // Wide 1024px IpadOS + Touch + Regular enforces >= 44px touch targets
    let wide_ipad_regular = UiEnvironment::new(
        TargetPlatform::IpadOS,
        InputModality::Touch,
        ViewportClass::Regular,
    );
    assert!(wide_ipad_regular.requires_touch_target());
    assert!((wide_ipad_regular.min_hit_target_px() - 44.0).abs() < 1e-6);
    assert!(!wide_ipad_regular.uses_mobile_chrome());
    assert!(!InputFocusStyle::Adaptive.resolves_desktop_focus_in_env(wide_ipad_regular));
    assert!(check_env_hit_target(wide_ipad_regular, 44.0).is_ok());
    assert_eq!(
        check_env_hit_target(wide_ipad_regular, 36.0).unwrap_err(),
        "insufficient_touch_target: height below UiEnvironment minimum"
    );

    let wide_ipad_1024 = UiEnvironment::new(
        TargetPlatform::IpadOS,
        InputModality::Touch,
        viewport_from_width(1024.0),
    );
    assert_eq!(wide_ipad_1024.viewport, ViewportClass::Expanded);
    assert!(wide_ipad_1024.requires_touch_target());
    assert!(check_env_hit_target(wide_ipad_1024, 36.0).is_err());

    // IpadOS Hybrid keeps >= 44px touch targets AND desktop keyboard focus
    let ipad_hybrid = UiEnvironment::new(
        TargetPlatform::IpadOS,
        InputModality::Hybrid,
        ViewportClass::Regular,
    );
    assert!(ipad_hybrid.requires_touch_target());
    assert!(InputFocusStyle::Adaptive.resolves_desktop_focus_in_env(ipad_hybrid));
    assert!(check_env_hit_target(ipad_hybrid, 36.0).is_err());
    assert!(check_env_hit_target(ipad_hybrid, 44.0).is_ok());
}

struct DecoupledEnvironmentHost {
    observed_env: std::rc::Rc<std::cell::Cell<UiEnvironment>>,
    observed_desktop_focus: std::rc::Rc<std::cell::Cell<bool>>,
}

impl Render for DecoupledEnvironmentHost {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let env = resolve_ui_environment(window, cx);
        self.observed_env.set(env);
        self.observed_desktop_focus
            .set(InputFocusStyle::Adaptive.resolves_desktop_focus_in_env(env));
        let palette = SurfacePalette::for_mode(ThemeMode::Light);
        let layout = if env.is_compact_viewport() {
            FormLayout::Stacked
        } else {
            FormLayout::Horizontal
        };
        div()
            .size_full()
            .bg(palette.grouped_canvas_bg)
            .child(
                NavigationHeader::new("decoupled-hdr", "Environment", palette)
                    .centered_title(env.uses_mobile_chrome()),
            )
            .child(
                FormSection::new("decoupled-frm", palette).layout(layout).row(
                    CapsuleButton::new("decoupled-btn", "Save", palette)
                        .height(env.min_hit_target_px()),
                ),
            )
    }
}

#[gpui::test]
fn probe_resolve_ui_environment_decouples_platform_modality_from_width(
    cx: &mut gpui::TestAppContext,
) {
    let observed_env = std::rc::Rc::new(std::cell::Cell::new(UiEnvironment::macos_desktop()));
    let observed_focus = std::rc::Rc::new(std::cell::Cell::new(false));
    let env_cell = observed_env.clone();
    let focus_cell = observed_focus.clone();

    cx.update(|cx| {
        set_ui_environment(cx, UiEnvironment::macos_desktop());
    });

    let (_view, vcx) = cx.add_window_view(|_, _| DecoupledEnvironmentHost {
        observed_env: env_cell,
        observed_desktop_focus: focus_cell,
    });

    // Narrow 430px MacOS + Pointer + Compact must keep MacOS non-mobile chrome & pointer focus
    vcx.simulate_resize(size(px(430.0), px(860.0)));
    vcx.run_until_parked();
    let narrow_mac = observed_env.get();
    assert_eq!(narrow_mac.platform, TargetPlatform::MacOS);
    assert_eq!(narrow_mac.modality, InputModality::Pointer);
    assert_eq!(narrow_mac.viewport, ViewportClass::Compact);
    assert!(!narrow_mac.uses_mobile_chrome());
    assert!(!narrow_mac.requires_touch_target());
    assert!(observed_focus.get());

    // Wide 900px/1024px IpadOS + Touch + Regular/Expanded must enforce >= 44px touch targets
    vcx.update(|_, cx| {
        set_ui_environment(cx, UiEnvironment::ipados_touch());
    });
    vcx.simulate_resize(size(px(900.0), px(768.0)));
    vcx.run_until_parked();
    let regular_ipad = observed_env.get();
    assert_eq!(regular_ipad.platform, TargetPlatform::IpadOS);
    assert_eq!(regular_ipad.modality, InputModality::Touch);
    assert_eq!(regular_ipad.viewport, ViewportClass::Regular);
    assert!(regular_ipad.requires_touch_target());
    assert!((regular_ipad.min_hit_target_px() - 44.0).abs() < 1e-6);
    assert!(!regular_ipad.uses_mobile_chrome());
    assert!(!observed_focus.get());

    vcx.simulate_resize(size(px(1024.0), px(768.0)));
    vcx.run_until_parked();
    let expanded_ipad = observed_env.get();
    assert_eq!(expanded_ipad.viewport, ViewportClass::Expanded);
    assert!(expanded_ipad.requires_touch_target());
    assert!((expanded_ipad.min_hit_target_px() - 44.0).abs() < 1e-6);
}
