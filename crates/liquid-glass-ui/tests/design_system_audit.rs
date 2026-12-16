use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    AppContext, Bounds, Context, Entity, EntityInputHandler, Hsla, IntoElement, ParentElement,
    Render, Rgba, Styled, Window, div, point, px, size,
};
use liquid_glass_geometry::{CornerRadii, CornerSmoothing, GeometryShape, InsetEdges, ThemeMode};
#[cfg(feature = "glass")]
use liquid_glass_engine::GlassPreset;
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

fn relative_luminance(rgb: Rgba) -> f32 {
    0.2126 * srgb_channel_to_linear(rgb.r)
        + 0.7152 * srgb_channel_to_linear(rgb.g)
        + 0.0722 * srgb_channel_to_linear(rgb.b)
}

fn contrast_ratio(fg: Hsla, bg: Hsla) -> f32 {
    let bg_rgb = composite_over(bg, Rgba { r: 0.0, g: 0.0, b: 0.0, a: 1.0 });
    let fg_rgb = composite_over(fg, bg_rgb);
    let l1 = relative_luminance(fg_rgb);
    let l2 = relative_luminance(bg_rgb);
    let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

fn assert_min_contrast(
    failures: &mut Vec<String>,
    label: &str,
    fg: Hsla,
    bg: Hsla,
    min_ratio: f32,
) {
    let ratio = contrast_ratio(fg, bg);
    if ratio < min_ratio {
        failures.push(format!(
            "{label}: ratio={ratio:.2}:1 < required {min_ratio:.2}:1"
        ));
    }
}

#[test]
fn surface_palette_wcag_contrast_audit() {
    let mut failures = Vec::new();
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        let p = SurfacePalette::for_mode(mode);
        let tag = if mode.is_dark() { "Dark" } else { "Light" };

        // Primary text >= 7.0 (AAA) on both surface and canvas
        assert_min_contrast(
            &mut failures,
            &format!("{tag}.text_primary on grouped_surface_bg"),
            p.text_primary,
            p.grouped_surface_bg,
            7.0,
        );
        assert_min_contrast(
            &mut failures,
            &format!("{tag}.text_primary on grouped_canvas_bg"),
            p.text_primary,
            p.grouped_canvas_bg,
            7.0,
        );

        // Secondary text >= 4.5 (AA) on both surface and canvas
        assert_min_contrast(
            &mut failures,
            &format!("{tag}.text_secondary on grouped_surface_bg"),
            p.text_secondary,
            p.grouped_surface_bg,
            4.5,
        );
        assert_min_contrast(
            &mut failures,
            &format!("{tag}.text_secondary on grouped_canvas_bg"),
            p.text_secondary,
            p.grouped_canvas_bg,
            4.5,
        );

        // Accent & destructive foregrounds and button text >= 4.5 (AA)
        assert_min_contrast(
            &mut failures,
            &format!("{tag}.on_accent on accent"),
            p.on_accent,
            p.accent,
            4.5,
        );
        assert_min_contrast(
            &mut failures,
            &format!("{tag}.accent on grouped_surface_bg"),
            p.accent,
            p.grouped_surface_bg,
            4.5,
        );
        assert_min_contrast(
            &mut failures,
            &format!("{tag}.red on grouped_surface_bg"),
            p.red,
            p.grouped_surface_bg,
            4.5,
        );

        // Avatar auto-contrast foreground via SurfacePalette::contrasting_foreground >= 4.5 (AA)
        for (fill_name, fill_color) in [
            ("accent", p.accent),
            ("red", p.red),
            ("green", p.green),
            ("purple", p.purple),
        ] {
            let auto_fg = SurfacePalette::contrasting_foreground(fill_color);
            assert_min_contrast(
                &mut failures,
                &format!("{tag}.contrasting_foreground on {fill_name}"),
                auto_fg,
                fill_color,
                4.5,
            );
        }

        // Tertiary text >= 4.5 (AA) on surface & canvas + hairline divider alpha range
        assert_min_contrast(
            &mut failures,
            &format!("{tag}.text_tertiary on grouped_surface_bg"),
            p.text_tertiary,
            p.grouped_surface_bg,
            4.5,
        );
        assert_min_contrast(
            &mut failures,
            &format!("{tag}.text_tertiary on grouped_canvas_bg"),
            p.text_tertiary,
            p.grouped_canvas_bg,
            4.5,
        );
        if !(p.divider.a > 0.04 && p.divider.a < 0.30) {
            failures.push(format!(
                "{tag}.divider alpha out of range (0.04, 0.30): {}",
                p.divider.a
            ));
        }
    }

    assert!(
        failures.is_empty(),
        "WCAG 2.1 SurfacePalette audit failures:\n  - {}",
        failures.join("\n  - ")
    );

    // Polarity checks
    let light = SurfacePalette::for_mode(ThemeMode::Light);
    let dark = SurfacePalette::for_mode(ThemeMode::Dark);
    let l_light_surface = relative_luminance(Rgba::from(light.grouped_surface_bg));
    let l_light_canvas = relative_luminance(Rgba::from(light.grouped_canvas_bg));
    assert!(
        l_light_surface > l_light_canvas,
        "Light surface ({l_light_surface:.4}) must be brighter than canvas ({l_light_canvas:.4})"
    );

    let l_dark_surface = relative_luminance(Rgba::from(dark.grouped_surface_bg));
    let l_dark_canvas = relative_luminance(Rgba::from(dark.grouped_canvas_bg));
    assert!(
        l_dark_canvas < l_dark_surface,
        "Dark canvas ({l_dark_canvas:.4}) must be darker than surface ({l_dark_surface:.4})"
    );
}

#[test]
fn geometry_and_concentricity_audit() {
    assert!((CornerSmoothing::APPLE_CONTINUOUS - 0.65).abs() < 1e-6);
    assert!((CornerSmoothing::SQUIRCLE - 1.0).abs() < 1e-6);

    let edges = InsetEdges::xy(14.0, 6.0);
    assert!((edges.left - 14.0).abs() < 1e-6);
    assert!((edges.right - 14.0).abs() < 1e-6);
    assert!((edges.top - 6.0).abs() < 1e-6);
    assert!((edges.bottom - 6.0).abs() < 1e-6);

    let container = ConcentricContainer::new("outer", 28.0, 12.0);
    let inner = container.inner_concentric();
    assert_eq!(inner.radii, CornerRadii::all(16.0));
    assert!((inner.smoothing - CornerSmoothing::APPLE_CONTINUOUS).abs() < 1e-6);

    let nested = ConcentricContainer::nested("nested", &inner, InsetEdges::xy(10.0, 4.0));
    let nested_inner = nested.inner_concentric();
    assert_eq!(nested_inner.radii, CornerRadii::all(6.0));

    let palette = SurfacePalette::for_mode(ThemeMode::Light);
    let card = ContinuousCard::new("card", palette)
        .radius(24.0)
        .padding(InsetEdges::xy(16.0, 12.0));
    assert_eq!(card.inner_concentric().radii, CornerRadii::all(8.0));
    assert!((card.inner_concentric().smoothing - CornerSmoothing::APPLE_CONTINUOUS).abs() < 1e-6);

    // Zero-clamping when padding >= outer radius
    let clamped_container = ConcentricContainer::new("clamped", 8.0, 16.0);
    assert_eq!(clamped_container.inner_concentric().radii, CornerRadii::zero());

    let clamped_card = ContinuousCard::new("clamped-card", palette)
        .radius(10.0)
        .padding(24.0);
    assert_eq!(clamped_card.inner_concentric().radii, CornerRadii::zero());

    // Capsule and circle geometry resolution invariants
    let capsule = GeometryShape::capsule().resolve(
        Bounds::new(point(px(0.0), px(0.0)), size(px(120.0), px(38.0))),
        2.0,
        None,
    );
    assert_eq!(capsule.radii, CornerRadii::all(19.0));

    let circle = GeometryShape::circle().resolve(
        Bounds::new(point(px(0.0), px(0.0)), size(px(64.0), px(40.0))),
        2.0,
        None,
    );
    assert_eq!(circle.bounds.size.width, circle.bounds.size.height);
    assert_eq!(circle.radii, CornerRadii::all(20.0));
}

struct ImeAndInventoryHost {
    mode: ThemeMode,
    single_state: Entity<TextInputState>,
    multiline_state: Entity<TextInputState>,
    disabled_state: Entity<TextInputState>,
    search_state: Entity<TextInputState>,
    standalone_state: Entity<TextInputState>,
    secure_state: Entity<TextInputState>,
}

impl Render for ImeAndInventoryHost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let palette = SurfacePalette::for_mode(self.mode);
        let card = ContinuousCard::new("audit-card", palette)
            .title("Design Audit Card")
            .subtitle("日本語タイトル")
            .radius(24.0)
            .padding(16.0);
        let card_ctx = card.inner_concentric();

        let concentric = ConcentricContainer::new("audit-concentric", 24.0, 10.0)
            .background(palette.secondary_fill)
            .child_with_concentric(move |ctx| {
                div()
                    .p(px(8.0))
                    .bg(palette.grouped_surface_bg)
                    .font_family(default_cjk_font_family())
                    .child(format!("r={:.0}", ctx.radii.top_left))
                    .into_any_element()
            });

        #[allow(unused_mut)]
        let mut root = div()
            .w(px(720.0))
            .h(px(680.0))
            .bg(palette.grouped_canvas_bg)
            .font_family(default_cjk_font_family())
            .flex()
            .flex_col()
            .child(
                NavigationHeader::new("audit-nav", "デザイン監査", palette)
                    .subtitle("Design System")
                    .height(20.0)
                    .centered_title(true)
                    .leading(CircularButton::new("nav-back", GlassIcon::Back, palette).diameter(10.0))
                    .trailing(CapsuleButton::new("nav-done", "完了", palette).height(12.0)),
            )
            .child(
                ScrollContainer::new("audit-scroll")
                    .max_content_width(680.0)
                    .child(
                        SearchField::new("audit-search", self.search_state.clone(), palette)
                            .height(10.0),
                    )
                    .child(
                        StandaloneInput::new(
                            "audit-standalone",
                            self.standalone_state.clone(),
                            palette,
                        )
                        .label("Name")
                        .shape(StandaloneInputShape::Capsule)
                        .height(10.0),
                    )
                    .child(
                        FormSection::new("audit-form", palette)
                            .title("プロフィール")
                            .helper_text("日本語入力対応")
                            .layout(FormLayout::Horizontal)
                            .inline_input("row-single", "氏名", self.single_state.clone(), "氏名")
                            .row(
                                GroupedInlineInput::new(
                                    "row-disabled",
                                    "無効",
                                    self.disabled_state.clone(),
                                    palette,
                                )
                                .disabled(true),
                            )
                            .row(
                                SecureInput::grouped(
                                    "row-secure",
                                    "暗証番号",
                                    self.secure_state.clone(),
                                    palette,
                                )
                                .height(10.0),
                            )
                            .multiline_input(
                                "row-multi",
                                "自己紹介",
                                self.multiline_state.clone(),
                                "複数行テキスト",
                            ),
                    )
                    .child(
                        SettingsSection::new("audit-settings", palette)
                            .header("設定")
                            .footer("フッター")
                            .row(
                                SettingsRow::new("sr-val", "表示名", palette)
                                    .icon(GlassIcon::User, palette.accent)
                                    .value("山田 太郎"),
                            )
                            .row(
                                SettingsRow::new("sr-chev", "詳細", palette)
                                    .chevron()
                                    .min_height(10.0),
                            )
                            .row(SettingsRow::new("sr-vc", "言語", palette).value_chevron("日本語"))
                            .row(SettingsRow::new("sr-badge", "状態", palette).badge("OK"))
                            .row(SettingsRow::new("sr-tog", "通知", palette).toggle(true, |_, _, _| {}))
                            .row(
                                SettingsRow::new("sr-dis", "ロック", palette)
                                    .disabled(true)
                                    .on_click(|_, _, _| panic!("disabled row must not fire")),
                            ),
                    )
                    .child(
                        InsetGroupedList::new("audit-igl", palette).row(
                            TextInput::borderless(
                                "audit-ti-borderless",
                                self.single_state.clone(),
                                palette,
                            )
                            .height(10.0),
                        ),
                    )
                    .child(
                        card.child(concentric).child(
                            div()
                                .flex()
                                .flex_row()
                                .gap(px(8.0))
                                .child(
                                    Avatar::new("av-circle", "山太", palette)
                                        .size_px(8.0)
                                        .shape(AvatarShape::Circle)
                                        .fill(palette.accent)
                                        .status(AvatarStatus::Online),
                                )
                                .child(
                                    Avatar::new("av-squircle", "DG", palette)
                                        .shape(AvatarShape::Squircle)
                                        .fill(palette.purple)
                                        .status(AvatarStatus::Away),
                                )
                                .child(
                                    CapsuleButton::new("cb-dis", "Disabled", palette)
                                        .variant(SurfaceButtonVariant::Tinted)
                                        .size(SurfaceButtonSize::Small)
                                        .disabled(true)
                                        .on_click(|_, _, _| panic!("disabled button must not fire")),
                                )
                                .child(
                                    CircularButton::new("circ-dis", GlassIcon::Shield, palette)
                                        .disabled(true)
                                        .on_click(|_, _, _| panic!("disabled circle must not fire")),
                                )
                                .child(icon_element(GlassIcon::Shapes, px(16.0), palette.accent))
                                .child(div().text_color(palette.text_secondary).child(format!(
                                    "ctx={:.0}",
                                    card_ctx.radii.top_left
                                ))),
                        ),
                    )
                    .child(
                        TextInput::filled("audit-ti-filled", self.single_state.clone(), palette)
                            .min_height(10.0),
                    )
                    .child(
                        TextInput::outlined("audit-ti-outlined", self.disabled_state.clone(), palette)
                            .disabled(true),
                    )
                    .child(
                        MultilineInput::new("audit-ml-standalone", self.multiline_state.clone(), palette)
                            .min_height(10.0),
                    )
                    .child(
                        SecureInput::standalone(
                            "audit-sec-standalone",
                            self.secure_state.clone(),
                            palette,
                        )
                        .revealed(true),
                    ),
            );

        #[cfg(feature = "glass")]
        {
            let theme = GlassTheme::from_preset(GlassPreset::Regular, self.mode);
            let nested_mat = theme.material.without_outer_shadow();
            root = root.child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(8.0))
                    .child(
                        GlassButton::new("gb-prom", "確定", theme)
                            .variant(GlassButtonVariant::Prominent)
                            .size(GlassButtonSize::Medium),
                    )
                    .child(
                        GlassButton::new("gb-dis", "無効", theme)
                            .variant(GlassButtonVariant::Clear)
                            .disabled(true),
                    )
                    .child(
                        GlassIconButton::new("gib-sq", GlassIcon::Sparkle, theme)
                            .squircle(true)
                            .active(true),
                    )
                    .child(Toggle::new("gtog", true, theme).label("有効"))
                    .child(Slider::new("gslider", 0.5, 0.0, 1.0, theme).label("強度"))
                    .child(
                        SegmentedControl::new(
                            "gseg",
                            vec!["標準".into(), "クリア".into()],
                            0,
                            theme,
                        )
                        .disabled(true),
                    )
                    .child(
                        TabBar::new(
                            "gtab",
                            vec![
                                TabItem::new("ホーム", GlassIcon::Home).badge("1"),
                                TabItem::new("設定", GlassIcon::Sliders).disabled(true),
                            ],
                            0,
                            theme,
                        )
                        .disabled(true),
                    )
                    .child(
                        Toolbar::new("gtoolbar", theme).leading(vec![
                            ToolbarAction::icon("ta-1", GlassIcon::Plus).active(true),
                            ToolbarAction::labeled("ta-2", GlassIcon::Check, "保存")
                                .prominent(true)
                                .disabled(true),
                        ]),
                    )
                    .child(
                        Popover::new("gpopover", "設定メニュー", theme)
                            .material(nested_mat)
                            .items(vec![
                                PopoverItem::new("pi-1", "項目", GlassIcon::Sliders).disabled(true),
                            ]),
                    ),
            );
        }

        let _ = MaterialGuard::check(&palette);
        root
    }
}

struct MaterialGuard;
impl MaterialGuard {
    fn check(palette: &SurfacePalette) -> f32 {
        palette.grouped_surface_bg.l
    }
}

#[gpui::test]
fn interactive_japanese_ime_and_component_inventory_audit(cx: &mut gpui::TestAppContext) {
    let changes = Rc::new(RefCell::new(Vec::<String>::new()));

    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        let changes_cb = changes.clone();
        let (view, cx) = cx.add_window_view(|_, cx| ImeAndInventoryHost {
            mode,
            single_state: cx.new(|cx| {
                TextInputState::new(cx).on_change(move |text, _, _| {
                    changes_cb.borrow_mut().push(text.to_owned());
                })
            }),
            multiline_state: cx.new(|cx| TextInputState::with_value(cx, "一行目").multiline(true)),
            disabled_state: cx.new(|cx| TextInputState::with_value(cx, "無効状態")),
            search_state: cx.new(|cx| TextInputState::with_value(cx, "検索語")),
            standalone_state: cx.new(|cx| TextInputState::with_value(cx, "ネットワーク")),
            secure_state: cx.new(|cx| TextInputState::with_value(cx, "secret")),
        });
        cx.run_until_parked();

        let (single, multi) = view.read_with(cx, |h, _| {
            (h.single_state.clone(), h.multiline_state.clone())
        });

        // CJK UTF-8 / UTF-16 insert, move, select, marked_text, commit
        single.update_in(cx, |st, window, cx| {
            // Live IME preedit
            st.replace_and_mark_text_in_range(None, "にほんご", Some(4..4), window, cx);
            assert_eq!(st.value(), "にほんご");
            assert_eq!(st.marked_text_range(window, cx), Some(0..4));

            // Cancel mark via unmark_text, then replace with kanji + surrogate emoji
            st.unmark_text(window, cx);
            assert_eq!(st.marked_text_range(window, cx), None);

            st.set_selected_text_range(0..4, window, cx);
            st.replace_text_in_range(None, "山田🌸太郎", window, cx);
            assert_eq!(st.value(), "山田🌸太郎");
            // 2 kanji (2) + 🌸 (2 UTF-16) + 2 kanji (2) = 6 UTF-16 units
            assert_eq!(st.text_length_utf16(window, cx), Some(6));
            assert_eq!(st.offset_to_utf16("山田🌸".len()), 4);
            assert_eq!(st.offset_from_utf16(4), "山田🌸".len());

            // Single-line mode sanitizes newlines to spaces
            st.set_selected_text_range(6..6, window, cx);
            st.replace_text_in_range(None, "\n東京", window, cx);
            assert_eq!(st.value(), "山田🌸太郎 東京");

            let bounds = Bounds::new(point(px(0.0), px(0.0)), size(px(320.0), px(28.0)));
            let rect = st
                .bounds_for_range(0..4, bounds, window, cx)
                .expect("bounds_for_range must resolve for CJK+emoji slice");
            assert!(f32::from(rect.size.width) > 0.0);

            st.clear(window, cx);
            assert_eq!(st.value(), "");
        });

        // Multiline CJK newline preservation
        multi.update_in(cx, |st, window, cx| {
            assert!(st.is_multiline());
            st.replace_text_in_range(None, "\n二行目：日本語", window, cx);
            assert_eq!(st.value(), "一行目\n二行目：日本語");
        });

        cx.run_until_parked();
    }

    assert!(
        !changes.borrow().is_empty(),
        "committed IME edits should invoke on_change"
    );
}
