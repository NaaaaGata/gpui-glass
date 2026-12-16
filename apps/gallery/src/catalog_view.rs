use gpui::{
    Context, Entity, FontWeight, IntoElement, ParentElement, SharedString, Styled, Window, div,
    hsla, px,
};
use liquid_glass_engine::{GlassMaterial, GlassPreset, glass_surface};
use liquid_glass_geometry::{CornerSmoothing, GeometryShape, InsetEdges, StyledGeometryExt};
use liquid_glass_ui::{
    Avatar, AvatarShape, AvatarStatus, CapsuleButton, CircularButton, ConcentricContainer,
    ContinuousCard, FormLayout, FormSection, GlassButton, GlassButtonVariant, GlassIcon,
    GlassIconButton, GlassTheme, GroupedInlineInput, MultilineInput,
    NavigationHeader, Popover, PopoverItem, ScrollContainer, SearchField, SecureInput,
    SecureInputStyle, SegmentedControl, SettingsRow, SettingsSection, Slider, StandaloneInput,
    StandaloneInputShape, SurfaceButtonSize, SurfaceButtonVariant, SurfacePalette, TabBar, TabItem,
    TextInput, Toggle, Toolbar, ToolbarAction, default_cjk_font_family, resolve_ui_environment,
};

use crate::gallery_view::GalleryView;

fn catalog_section_label(title: &'static str, color: gpui::Hsla) -> impl IntoElement {
    div()
        .px(px(4.0))
        .text_size(px(12.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(color)
        .font_family(default_cjk_font_family())
        .child(title)
}

pub fn render_structural_catalog(
    view: &GalleryView,
    entity: Entity<GalleryView>,
    theme: GlassTheme,
    window: &mut Window,
    cx: &mut Context<GalleryView>,
) -> impl IntoElement {
    let p: SurfacePalette = theme.surfaces();
    let cs = &view.components_state;
    let is_dark = view.mode.is_dark();
    let env = resolve_ui_environment(window, cx);
    let is_compact = env.is_compact_viewport();
    let is_touch = env.requires_touch_target();
    let form_layout = if !is_compact {
        FormLayout::Horizontal
    } else {
        FormLayout::Stacked
    };
    let field_h = if is_touch { 44.0 } else { 36.0 };

    let e_tog_concentric = entity.clone();
    let e_tog_clip = entity.clone();
    let e_row_sel = entity.clone();

    let header_strip = div()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(6.0))
        .child(
            div()
                .text_size(px(19.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_primary)
                .font_family(default_cjk_font_family())
                .child(if is_dark {
                    "Structural & Geometry Catalog — Dark"
                } else {
                    "Structural & Geometry Catalog — Light"
                }),
        )
        .child(
            div()
                .text_size(px(12.0))
                .text_color(p.text_secondary)
                .font_family(default_cjk_font_family())
                .child("Continuous Geometry Engine · Zero Glass · Library Defaults"),
        );

    // 1 · Continuous Corners & Concentricity
    let shape_tiles = div()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(10.0))
        .child(
            div()
                .flex_1()
                .min_w(px(76.0))
                .h(px(48.0))
                .bg(p.accent_tint)
                .border(px(1.5))
                .border_color(p.accent)
                .continuous_rounded(18.0, 0.0)
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(11.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.accent)
                .child("Arc s=0.0"),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(76.0))
                .h(px(48.0))
                .bg(p.accent_tint)
                .border(px(1.5))
                .border_color(p.accent)
                .continuous_rounded(18.0, CornerSmoothing::APPLE_CONTINUOUS)
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(11.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.accent)
                .child("Cont s=0.65"),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(76.0))
                .h(px(48.0))
                .bg(p.accent_tint)
                .border(px(1.5))
                .border_color(p.accent)
                .geometry_shape(GeometryShape::squircle(18.0))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(11.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.accent)
                .child("Squircle 1.0"),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(76.0))
                .h(px(40.0))
                .bg(p.accent_tint)
                .border(px(1.5))
                .border_color(p.accent)
                .geometry_shape(GeometryShape::capsule())
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(11.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.accent)
                .child("Capsule"),
        )
        .child(
            div()
                .w(px(48.0))
                .h(px(48.0))
                .bg(p.accent_tint)
                .border(px(1.5))
                .border_color(p.accent)
                .geometry_shape(GeometryShape::circle())
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(11.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.accent)
                .child("Circle"),
        );

    let l0_concentric = ConcentricContainer::new("cat-l0", 22.0, 8.0)
        .background(p.secondary_fill)
        .child_with_concentric(move |ctx_l1| {
            let ctx_l2 = ctx_l1.inset(InsetEdges::all(6.0));
            div()
                .w_full()
                .p(px(6.0))
                .bg(p.accent_tint)
                .border(px(1.0))
                .border_color(p.accent)
                .concentric_corners(&ctx_l1)
                .flex()
                .flex_col()
                .gap(px(5.0))
                .child(
                    div()
                        .px(px(4.0))
                        .text_size(px(10.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.accent)
                        .child("L0 r=22 → L1 r=14 → L2 r=8 Concentric Chain"),
                )
                .child(
                    div()
                        .w_full()
                        .px(px(12.0))
                        .py(px(8.0))
                        .bg(p.grouped_surface_bg)
                        .concentric_corners(&ctx_l2)
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(12.0))
                                .text_color(p.text_primary)
                                .child("r_inner = max(0, r_outer − padding)"),
                        )
                        .child(
                            CapsuleButton::new("cat-conc-btn", "確認", p)
                                .size(SurfaceButtonSize::Small)
                                .variant(SurfaceButtonVariant::Tinted),
                        ),
                )
                .into_any_element()
        });

    let section_1 = div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(catalog_section_label(
            "1 · Continuous Corners & Concentricity (ConcentricContainer)",
            p.text_secondary,
        ))
        .child(
            ContinuousCard::new("cat-card-geo", p)
                .padding(InsetEdges::all(14.0))
                .gap(10.0)
                .child(shape_tiles)
                .child(l0_concentric),
        );

    // 2 · NavigationHeader (standalone chrome surfaces, never nested inside InsetGroupedList)
    let nav_preview_btn_h = if is_touch { 44.0 } else { 32.0 };
    let section_2 = div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(catalog_section_label(
            "2 · NavigationHeader (Desktop Left-Aligned & Mobile 3-Slot Centered)",
            p.text_secondary,
        ))
        .child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .w_full()
                        .bg(p.grouped_surface_bg)
                        .continuous_rounded(16.0, CornerSmoothing::APPLE_CONTINUOUS)
                        .overflow_hidden()
                        .clip_corners()
                        .child(
                            NavigationHeader::new("cat-nav-desktop", "プロフィール設定", p)
                                .height(48.0)
                                .padding(InsetEdges::xy(16.0, 6.0))
                                .show_divider(false)
                                .leading(
                                    CircularButton::new("cat-nav-back", GlassIcon::Back, p)
                                        .diameter(nav_preview_btn_h),
                                )
                                .trailing(
                                    CapsuleButton::new("cat-nav-save-d", "保存", p)
                                        .height(nav_preview_btn_h)
                                        .variant(SurfaceButtonVariant::Filled),
                                ),
                        ),
                )
                .child(
                    div()
                        .w_full()
                        .bg(p.grouped_surface_bg)
                        .continuous_rounded(16.0, CornerSmoothing::APPLE_CONTINUOUS)
                        .overflow_hidden()
                        .clip_corners()
                        .child(
                            NavigationHeader::new("cat-nav-mobile", "プロフィール編集", p)
                                .centered_title(true)
                                .height(52.0)
                                .padding(InsetEdges::xy(14.0, 6.0))
                                .show_divider(false)
                                .leading(
                                    CapsuleButton::new("cat-nav-cancel", "キャンセル", p)
                                        .height(nav_preview_btn_h)
                                        .variant(SurfaceButtonVariant::Plain)
                                        .padding(InsetEdges::xy(4.0, 0.0)),
                                )
                                .trailing(
                                    CapsuleButton::new("cat-nav-save-m", "保存", p)
                                        .height(nav_preview_btn_h)
                                        .variant(SurfaceButtonVariant::Filled),
                                ),
                        ),
                ),
        );

    // 3 · InsetGroupedList + SettingsSection + SettingsRow (all states)
    let section_3 = SettingsSection::new("cat-settings-sec", p)
        .header("3 · InsetGroupedList · SettingsSection · SettingsRow (States & Accessories)")
        .footer("外周のみ Continuous 20px でクリップし、内部行は余白と 1px インセット区切り線のみで階層化します。")
        .divider_inset_left(56.0)
        .row(
            SettingsRow::new("cat-sr-val", "カラーモード（Value + Chevron）", p)
                .icon(GlassIcon::Palette, p.accent)
                .value_chevron(if is_dark { "ダーク" } else { "ライト" })
                .on_click(move |_, _, cx| {
                    e_row_sel.update(cx, |s, cx| {
                        s.set_mode(s.mode.toggled());
                        cx.notify();
                    });
                }),
        )
        .row(
            SettingsRow::new("cat-sr-sel", "選択状態の行（Selected + Badge）", p)
                .subtitle("選択時はアクセントティントで控えめに強調")
                .icon(GlassIcon::Sparkle, p.purple)
                .badge("選択中")
                .selected(true),
        )
        .row(
            SettingsRow::new("cat-sr-on", "同心円サブ半径（Toggle ON）", p)
                .icon(GlassIcon::Layers, p.green)
                .toggle(cs.auto_concentric, move |v, _, cx| {
                    e_tog_concentric.update(cx, |s, cx| {
                        s.components_state.auto_concentric = v;
                        cx.notify();
                    });
                }),
        )
        .row(
            SettingsRow::new("cat-sr-off", "通知アラート（Toggle OFF）", p)
                .icon(GlassIcon::Bell, p.red)
                .toggle(cs.notifications_enabled, move |v, _, cx| {
                    e_tog_clip.update(cx, |s, cx| {
                        s.components_state.notifications_enabled = v;
                        cx.notify();
                    });
                }),
        )
        .row(
            SettingsRow::new("cat-sr-dis", "無効化された行（Disabled）", p)
                .icon(GlassIcon::Lock, p.text_secondary)
                .disabled(true)
                .toggle(false, |_, _, _| {}),
        );

    // 4 · Apple-Native Form & Inputs (Standalone / Search / GroupedInline / Secure / Multiline)
    let e_pw = entity.clone();
    let standalone_pair = if !is_compact {
        div()
            .w_full()
            .flex()
            .flex_row()
            .gap(px(10.0))
            .child(
                div().flex_1().min_w_0().child(
                    SearchField::new("cat-search", view.cat_search_input.clone(), p)
                        .height(field_h)
                        .placeholder("コンポーネントを検索..."),
                ),
            )
            .child(
                div().flex_1().min_w_0().child(
                    StandaloneInput::new("cat-standalone", view.cat_standalone_input.clone(), p)
                        .height(field_h)
                        .label("Name")
                        .placeholder("Network Name"),
                ),
            )
    } else {
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                SearchField::new("cat-search", view.cat_search_input.clone(), p)
                    .height(field_h)
                    .placeholder("コンポーネントを検索..."),
            )
            .child(
                StandaloneInput::new("cat-standalone", view.cat_standalone_input.clone(), p)
                    .height(field_h)
                    .label("Name")
                    .placeholder("Network Name"),
            )
    };
    let section_4 = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(catalog_section_label(
            "4 · Apple-Native Form & Inputs (Standalone / Search / GroupedInline / Secure / Multiline)",
            p.text_secondary,
        ))
        .child(standalone_pair)
        .child(
            FormSection::new("cat-form-sec", p)
                .layout(form_layout)
                .inline_input(
                    "cat-fr-borderless",
                    "氏名（標準）",
                    view.cat_borderless_input.clone(),
                    "氏名を入力",
                )
                .row(
                    SecureInput::grouped("cat-fr-secure", "Password", view.cat_secure_input.clone(), p)
                        .layout(form_layout)
                        .placeholder("パスワード")
                        .revealed(view.cat_secure_revealed)
                        .on_toggle_reveal(move |next, _, cx| {
                            e_pw.update(cx, |v, cx| {
                                v.cat_secure_revealed = next;
                                cx.notify();
                            });
                        }),
                )
                .row(
                    GroupedInlineInput::new(
                        "cat-fr-stacked",
                        "役職（Stacked）",
                        view.cat_stacked_input.clone(),
                        p,
                    )
                    .layout(FormLayout::Stacked)
                    .placeholder("役職を入力"),
                )
                .row(
                    MultilineInput::new("cat-fr-multiline", view.cat_multiline_input.clone(), p)
                        .label("自己紹介（MultilineInput）")
                        .placeholder("自己紹介を入力")
                        .min_height(38.0)
                        .font_size(13.5),
                ),
        );

    // 5 · CapsuleButton & CircularButton
    let section_5 = div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(catalog_section_label(
            "5 · CapsuleButton & CircularButton (Filled / Tinted / Secondary / Plain / Disabled)",
            p.text_secondary,
        ))
        .child(
            ContinuousCard::new("cat-card-buttons", p)
                .padding(InsetEdges::all(14.0))
                .gap(10.0)
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            CapsuleButton::new("cat-cb-fill", "保存", p)
                                .variant(SurfaceButtonVariant::Filled),
                        )
                        .child(
                            CapsuleButton::new("cat-cb-tint", "写真を変更", p)
                                .variant(SurfaceButtonVariant::Tinted),
                        )
                        .child(
                            CapsuleButton::new("cat-cb-sec", "詳細", p)
                                .variant(SurfaceButtonVariant::Secondary),
                        )
                        .child(
                            CapsuleButton::new("cat-cb-pln", "キャンセル", p)
                                .variant(SurfaceButtonVariant::Plain),
                        )
                        .child(
                            CapsuleButton::new("cat-cb-dis", "無効", p)
                                .variant(SurfaceButtonVariant::Filled)
                                .disabled(true),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap(px(10.0))
                        .child(
                            CapsuleButton::new("cat-cb-sm", "Small", p)
                                .size(SurfaceButtonSize::Small)
                                .variant(SurfaceButtonVariant::Tinted),
                        )
                        .child(
                            CapsuleButton::new("cat-cb-lg", "Large CTA", p)
                                .size(SurfaceButtonSize::Large)
                                .variant(SurfaceButtonVariant::Filled),
                        )
                        .child(
                            CircularButton::new("cat-circ-fill", GlassIcon::Plus, p)
                                .variant(SurfaceButtonVariant::Filled),
                        )
                        .child(
                            CircularButton::new("cat-circ-tint", GlassIcon::Star, p)
                                .variant(SurfaceButtonVariant::Tinted),
                        )
                        .child(
                            CircularButton::new("cat-circ-sec", GlassIcon::Moon, p)
                                .variant(SurfaceButtonVariant::Secondary),
                        )
                        .child(
                            CircularButton::new("cat-circ-dis", GlassIcon::Close, p)
                                .variant(SurfaceButtonVariant::Secondary)
                                .disabled(true),
                        ),
                ),
        );

    // 6 · Avatar (Default tonal tint + Solid custom fill auto contrast + Concentric Rings)
    let section_6 = div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(catalog_section_label(
            "6 · Avatar (Circle / Squircle · Auto Monogram Contrast · Concentric Rings)",
            p.text_secondary,
        ))
        .child(
            ContinuousCard::new("cat-card-avatars", p)
                .padding(InsetEdges::all(14.0))
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .justify_around()
                        .gap(px(10.0))
                        .child(
                            Avatar::new("cat-av-def", "山田", p)
                                .size_px(54.0)
                                .shape(AvatarShape::Circle)
                                .status(AvatarStatus::Online),
                        )
                        .child(
                            Avatar::new("cat-av-acc", "AL", p)
                                .size_px(48.0)
                                .shape(AvatarShape::Circle)
                                .fill(p.accent)
                                .status(AvatarStatus::Online),
                        )
                        .child(
                            Avatar::new("cat-av-red", "MK", p)
                                .size_px(50.0)
                                .shape(AvatarShape::Circle)
                                .fill(p.red)
                                .ring(p.red),
                        )
                        .child(
                            Avatar::new("cat-av-sq-def", "SQ", p)
                                .size_px(50.0)
                                .shape(AvatarShape::Squircle)
                                .status(AvatarStatus::Online),
                        )
                        .child(
                            Avatar::new("cat-av-sq-grn", "UI", p)
                                .size_px(52.0)
                                .shape(AvatarShape::Squircle)
                                .fill(p.green)
                                .ring(p.green),
                        ),
                ),
        );

    let left_col = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(section_1)
        .child(section_2)
        .child(section_3);

    let right_col = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(section_4)
        .child(section_5)
        .child(section_6);

    let columns = if !is_compact {
        div()
            .w_full()
            .flex()
            .flex_row()
            .items_start()
            .gap(px(18.0))
            .child(left_col)
            .child(right_col)
    } else {
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(left_col)
            .child(right_col)
    };

    ScrollContainer::new("cat-struct-scroll")
        .background(p.grouped_canvas_bg)
        .padding(InsetEdges::new(
            14.0,
            if is_compact { 14.0 } else { 22.0 },
            18.0,
            if is_compact { 14.0 } else { 22.0 },
        ))
        .gap(14.0)
        .child(header_strip)
        .child(columns)
}

pub fn render_liquid_glass_catalog(
    view: &GalleryView,
    entity: Entity<GalleryView>,
    theme: GlassTheme,
    _window: &mut Window,
    _cx: &mut Context<GalleryView>,
) -> impl IntoElement {
    let is_dark = view.mode.is_dark();

    // Presets row (4 optical glass panels)
    let presets_row = div()
        .w_full()
        .flex()
        .flex_row()
        .gap(px(14.0))
        .children([
            (
                "Regular",
                "Balanced blur (11px) & crisp Fresnel rim",
                GlassPreset::Regular,
                false,
            ),
            (
                "Clear",
                "Ultra-transparent refractive lens",
                GlassPreset::Clear,
                false,
            ),
            (
                "Frosted",
                "Deeper diffusion for overlay panels",
                GlassPreset::Frosted,
                false,
            ),
            (
                "Prominent",
                "Cobalt luminous tint & legible CTA",
                GlassPreset::Prominent,
                true,
            ),
        ].into_iter().enumerate().map(|(idx, (name, desc, preset, is_prom))| {
            let mat = GlassMaterial::preset(preset, view.mode).with_corner_radius(22.0);
            let fg = if is_prom {
                theme.palette.text_on_prominent
            } else {
                theme.palette.text_primary
            };
            let sub_fg = if is_prom {
                theme.palette.text_on_prominent.opacity(0.86)
            } else {
                theme.palette.text_secondary
            };
            glass_surface(("cat-preset", idx), mat, view.mode)
                .flex_1()
                .min_w_0()
                .px(px(18.0))
                .py(px(14.0))
                .font_family(default_cjk_font_family())
                .flex()
                .flex_col()
                .gap(px(3.0))
                .child(
                    div()
                        .text_size(px(15.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(fg)
                        .child(name),
                )
                .child(
                    div()
                        .text_size(px(12.0))
                        .text_color(sub_fg)
                        .child(desc),
                )
        }));

    let e_tog_a = entity.clone();
    let e_tog_b = entity.clone();
    let e_sl = entity.clone();
    let e_seg = entity.clone();
    let e_tab = entity.clone();
    let e_star = entity.clone();
    let e_layers = entity.clone();

    let buttons_sec = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(catalog_section_label(
            "2 · GlassButton (Regular / Prominent / Clear / Destructive / Disabled) & GlassIconButton",
            theme.palette.text_secondary,
        ))
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(10.0))
                .child(
                    GlassButton::new("cat-gb-reg", "Regular", theme)
                        .icon(GlassIcon::Sparkle)
                        .variant(GlassButtonVariant::Regular),
                )
                .child(
                    GlassButton::new("cat-gb-prom", "Prominent", theme)
                        .icon(GlassIcon::Check)
                        .variant(GlassButtonVariant::Prominent),
                )
                .child(
                    GlassButton::new("cat-gb-clr", "Clear", theme)
                        .icon(GlassIcon::Compass)
                        .variant(GlassButtonVariant::Clear),
                )
                .child(
                    GlassButton::new("cat-gb-dest", "削除", theme)
                        .icon(GlassIcon::Close)
                        .variant(GlassButtonVariant::Destructive),
                )
                .child(
                    GlassButton::new("cat-gb-dis", "Disabled", theme)
                        .variant(GlassButtonVariant::Regular)
                        .disabled(true),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(12.0))
                .child(
                    GlassIconButton::new("cat-gib-star", GlassIcon::Star, theme)
                        .active(view.star_active)
                        .on_click(move |_, _, cx| {
                            e_star.update(cx, |s, cx| {
                                s.star_active = !s.star_active;
                                cx.notify();
                            });
                        }),
                )
                .child(
                    GlassIconButton::new("cat-gib-sparkle", GlassIcon::Sparkle, theme),
                )
                .child(
                    GlassIconButton::new("cat-gib-sq", GlassIcon::Layers, theme)
                        .squircle(true)
                        .active(view.layers_active)
                        .on_click(move |_, _, cx| {
                            e_layers.update(cx, |s, cx| {
                                s.layers_active = !s.layers_active;
                                cx.notify();
                            });
                        }),
                )
                .child(
                    GlassIconButton::new("cat-gib-dis", GlassIcon::Moon, theme)
                        .squircle(true)
                        .disabled(true),
                ),
        );

    let toggle_slider_sec = div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(catalog_section_label(
            "3 · Toggle (Semantic Green ON / OFF / Disabled) & Slider (Refracting Lens Thumb)",
            theme.palette.text_secondary,
        ))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(18.0))
                .child(
                    Toggle::new("cat-tog-on", view.toggle_a, theme)
                        .label("Enabled")
                        .on_change(move |v, _, cx| {
                            e_tog_a.update(cx, |s, cx| {
                                s.toggle_a = v;
                                cx.notify();
                            });
                        }),
                )
                .child(
                    Toggle::new("cat-tog-off", view.toggle_b, theme)
                        .label("Off State")
                        .on_change(move |v, _, cx| {
                            e_tog_b.update(cx, |s, cx| {
                                s.toggle_b = v;
                                cx.notify();
                            });
                        }),
                )
                .child(
                    Toggle::new("cat-tog-dis", true, theme)
                        .label("Disabled")
                        .disabled(true),
                ),
        )
        .child(
            Slider::new("cat-sl-optics", view.showcase_slider, 0.0, 1.0, theme)
                .label("光学屈折強度 (Optical Refraction)")
                .value_text(SharedString::from(format!("{:.2}", view.showcase_slider)))
                .on_change(move |v, _, cx| {
                    e_sl.update(cx, |s, cx| {
                        s.showcase_slider = v;
                        cx.notify();
                    });
                }),
        );

    let nav_controls_sec = div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(catalog_section_label(
            "4 · SegmentedControl & Floating TabBar",
            theme.palette.text_secondary,
        ))
        .child(
            SegmentedControl::new(
                "cat-seg",
                vec!["Day".into(), "Week".into(), "Month".into(), "Year".into()],
                view.segment_idx,
                theme,
            )
            .on_change(move |idx, _, cx| {
                e_seg.update(cx, |s, cx| {
                    s.segment_idx = idx;
                    cx.notify();
                });
            }),
        )
        .child(
            TabBar::new(
                "cat-tabbar",
                vec![
                    TabItem::new("Home", GlassIcon::Home),
                    TabItem::new("Explore", GlassIcon::Compass).badge("3"),
                    TabItem::new("Optics", GlassIcon::Sparkle),
                    TabItem::new("Profile", GlassIcon::User),
                ],
                view.tab_idx,
                theme,
            )
            .on_select(move |idx, _, cx| {
                e_tab.update(cx, |s, cx| {
                    s.tab_idx = idx;
                    cx.notify();
                });
            }),
        );

    let left_col = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(18.0))
        .child(buttons_sec)
        .child(toggle_slider_sec)
        .child(nav_controls_sec);

    let toolbar = Toolbar::new("cat-toolbar", theme)
        .leading(vec![
            ToolbarAction::icon("cat-tb-add", GlassIcon::Plus),
            ToolbarAction::icon("cat-tb-star", GlassIcon::Star),
        ])
        .trailing(vec![
            ToolbarAction::labeled("cat-tb-done", GlassIcon::Check, "設定を完了").prominent(true),
        ]);

    let e_p0 = entity.clone();
    let e_p1 = entity.clone();
    let e_p2 = entity;
    let popover = Popover::new("cat-popover", "マテリアルプリセット", theme)
        .subtitle("背景屈折とフロストの切り替え")
        .items(vec![
            PopoverItem::new("cat-pop-0", "Regular Optical Lens", GlassIcon::Sparkle)
                .selected(view.popover_choice == 0)
                .on_click(move |_, _, cx| {
                    e_p0.update(cx, |s, cx| {
                        s.popover_choice = 0;
                        s.set_preset(GlassPreset::Regular);
                        cx.notify();
                    });
                }),
            PopoverItem::new("cat-pop-1", "Crystal Clear Refraction", GlassIcon::Compass)
                .selected(view.popover_choice == 1)
                .on_click(move |_, _, cx| {
                    e_p1.update(cx, |s, cx| {
                        s.popover_choice = 1;
                        s.set_preset(GlassPreset::Clear);
                        cx.notify();
                    });
                }),
            PopoverItem::new("cat-pop-2", "Deep Frosted Surface", GlassIcon::Layers)
                .selected(view.popover_choice == 2)
                .on_click(move |_, _, cx| {
                    e_p2.update(cx, |s, cx| {
                        s.popover_choice = 2;
                        s.set_preset(GlassPreset::Frosted);
                        cx.notify();
                    });
                }),
            PopoverItem::new("cat-pop-3", "パラメータをリセット", GlassIcon::Close)
                .destructive(true),
        ])
        .extra_content(
            div()
                .text_size(px(12.0))
                .text_color(theme.palette.text_secondary)
                .child("Popover 内部行にも連続同心角丸 (r_inner = r_outer − pad) を適用しています。"),
        );

    let right_col = div()
        .w(px(360.0))
        .flex_shrink_0()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(16.0))
        .child(catalog_section_label(
            "5 · Toolbar & Popover (Concentric Inner Rows · No Double Shadows)",
            theme.palette.text_secondary,
        ))
        .child(toolbar)
        .child(popover);

    let header_strip = div()
        .w_full()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .child(
            div()
                .text_size(px(19.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.palette.text_primary)
                .font_family(default_cjk_font_family())
                .child(if is_dark {
                    "Liquid Glass Catalog — Dark"
                } else {
                    "Liquid Glass Catalog — Light"
                }),
        )
        .child(
            div()
                .text_size(px(12.0))
                .text_color(theme.palette.text_secondary)
                .font_family(default_cjk_font_family())
                .child("All 8 Liquid Glass Controls & 4 Presets · Metal GPU Optical Shader"),
        );

    let foreground = div()
        .relative()
        .size_full()
        .px(px(26.0))
        .py(px(16.0))
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(header_strip)
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(catalog_section_label(
                    "1 · GlassMaterial Presets (Regular / Clear / Frosted / Prominent · s=0.65)",
                    theme.palette.text_secondary,
                ))
                .child(presets_row),
        )
        .child(
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_row()
                .items_start()
                .gap(px(28.0))
                .child(left_col)
                .child(right_col),
        );

    let backdrop_canvas = {
        let base_bg = if is_dark {
            hsla(0.65, 0.22, 0.055, 1.0)
        } else {
            hsla(0.62, 0.18, 0.955, 1.0)
        };
        let grid_col = if is_dark {
            hsla(0.60, 0.30, 0.72, 0.09)
        } else {
            hsla(0.62, 0.28, 0.42, 0.09)
        };
        let orb_alpha = if is_dark { 0.48 } else { 0.42 };
        let orbs = [
            (130.0_f32, 90.0_f32, 260.0_f32, hsla(0.56, 0.90, 0.56, orb_alpha)),
            (460.0, 140.0, 280.0, hsla(0.76, 0.80, 0.62, orb_alpha * 0.9)),
            (920.0, 110.0, 290.0, hsla(0.95, 0.86, 0.58, orb_alpha)),
            (210.0, 440.0, 270.0, hsla(0.40, 0.78, 0.48, orb_alpha)),
            (780.0, 430.0, 320.0, hsla(0.09, 0.92, 0.58, orb_alpha * 0.92)),
        ];
        let mut back = div().absolute().inset_0().bg(base_bg).overflow_hidden();
        // Crisp optical grid via canvas
        back = back.child(
            gpui::canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let step = px(32.0);
                    let mut x = bounds.origin.x;
                    while x < bounds.origin.x + bounds.size.width {
                        window.paint_quad(gpui::fill(
                            gpui::Bounds::new(gpui::point(x, bounds.origin.y), gpui::size(px(1.0), bounds.size.height)),
                            grid_col,
                        ));
                        x += step;
                    }
                    let mut y = bounds.origin.y;
                    while y < bounds.origin.y + bounds.size.height {
                        window.paint_quad(gpui::fill(
                            gpui::Bounds::new(gpui::point(bounds.origin.x, y), gpui::size(bounds.size.width, px(1.0))),
                            grid_col,
                        ));
                        y += step;
                    }
                },
            )
            .size_full(),
        );
        for (ox, oy, sz, col) in orbs.into_iter() {
            back = back.child(
                div()
                    .absolute()
                    .left(px(ox))
                    .top(px(oy))
                    .w(px(sz))
                    .h(px(sz))
                    .rounded_full()
                    .bg(col),
            );
        }
        back.child(
            div()
                .absolute()
                .left(px(28.0))
                .bottom(px(18.0))
                .text_size(px(20.0))
                .font_weight(FontWeight::BOLD)
                .text_color(theme.palette.text_primary.opacity(0.11))
                .font_family(default_cjk_font_family())
                .child("REFRACTION · CHROMATIC DISPERSION · SUPERELLIPSE · METAL GPU"),
        )
    };

    div()
        .relative()
        .size_full()
        .overflow_hidden()
        .child(backdrop_canvas)
        .child(foreground)
}

pub fn render_inputs_catalog(
    view: &GalleryView,
    entity: Entity<GalleryView>,
    theme: GlassTheme,
    window: &mut Window,
    cx: &mut Context<GalleryView>,
) -> impl IntoElement {
    let p: SurfacePalette = theme.surfaces();
    let is_dark = view.mode.is_dark();
    let env = resolve_ui_environment(window, cx);
    let is_compact = env.is_compact_viewport();
    let is_touch = env.requires_touch_target();
    let form_layout = if !is_compact {
        FormLayout::Horizontal
    } else {
        FormLayout::Stacked
    };
    let field_h = if is_touch { 44.0 } else { 36.0 };

    let header_strip = div()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(6.0))
        .child(
            div()
                .min_w_0()
                .text_size(px(19.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_primary)
                .font_family(default_cjk_font_family())
                .child(if is_dark {
                    "Inputs Catalog (All 5 Inputs · Default / Error / Disabled) — Dark"
                } else {
                    "Inputs Catalog (All 5 Inputs · Default / Error / Disabled) — Light"
                }),
        )
        .child(
            div()
                .min_w_0()
                .text_size(px(12.0))
                .text_color(p.text_secondary)
                .font_family(default_cjk_font_family())
                .child("GroupedInlineInput · StandaloneInput · SearchField · SecureInput · MultilineInput"),
        );

    // 1 · SearchField (Default w/ clear button, Error, Disabled)
    let search_sec = div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(catalog_section_label(
            "1 · SearchField (Default + Clear × / Error / Disabled)",
            p.text_secondary,
        ))
        .child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    SearchField::new("ci-search-default", view.ci_search_default.clone(), p)
                        .height(field_h)
                        .placeholder("検索（Default）")
                        .on_clear(|_, _| {}),
                )
                .child(
                    SearchField::new("ci-search-error", view.ci_search_error.clone(), p)
                        .height(field_h)
                        .placeholder("検索（Error）")
                        .error(Some("エラー: 検索クエリは64文字以内で入力してください".into()))
                        .on_clear(|_, _| {}),
                )
                .child(
                    SearchField::new("ci-search-disabled", view.ci_search_disabled.clone(), p)
                        .height(field_h)
                        .placeholder("検索（Disabled）")
                        .disabled(true),
                ),
        );

    // 2 · StandaloneInput (Capsule & ContinuousRounded · Default / Error / Disabled)
    let standalone_sec = div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(catalog_section_label(
            "2 · StandaloneInput (Capsule & ContinuousRounded · Default / Error / Disabled)",
            p.text_secondary,
        ))
        .child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    StandaloneInput::new(
                        "ci-standalone-capsule",
                        view.ci_standalone_capsule.clone(),
                        p,
                    )
                    .shape(StandaloneInputShape::Capsule)
                    .height(field_h)
                    .label("Capsule")
                    .label_width(92.0)
                    .placeholder("Network Name"),
                )
                .child(
                    StandaloneInput::new("ci-standalone-rect", view.ci_standalone_rect.clone(), p)
                        .shape(StandaloneInputShape::ContinuousRounded(14.0))
                        .height(field_h)
                        .label("Rounded")
                        .label_width(92.0)
                        .placeholder("Continuous Rounded (14px)"),
                )
                .child(
                    StandaloneInput::new(
                        "ci-standalone-error",
                        view.ci_standalone_error.clone(),
                        p,
                    )
                    .shape(StandaloneInputShape::Capsule)
                    .height(field_h)
                    .label("Error")
                    .label_width(92.0)
                    .text_color(p.red)
                    .error(Some("エラー: 半角英数字とハイフンのみ使用できます".into()))
                    .placeholder("無効なホスト名"),
                )
                .child(
                    StandaloneInput::new(
                        "ci-standalone-disabled",
                        view.ci_standalone_disabled.clone(),
                        p,
                    )
                    .shape(StandaloneInputShape::ContinuousRounded(14.0))
                    .height(field_h)
                    .label("Disabled")
                    .label_width(92.0)
                    .disabled(true),
                ),
        );

    // 3 · SecureInput (Masked + Revealed + Toggle · Default / Error / Disabled)
    let e_sec_mask = entity.clone();
    let e_sec_rev = entity.clone();
    let e_sec_err = entity;
    let secure_sec = div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(catalog_section_label(
            "3 · SecureInput (Masked + Revealed + Toggle · Default / Error / Disabled)",
            p.text_secondary,
        ))
        .child(
            FormSection::new("ci-secure-form", p)
                .layout(form_layout)
                .row(
                    SecureInput::grouped(
                        "ci-secure-masked",
                        "Masked",
                        view.ci_secure_masked.clone(),
                        p,
                    )
                    .layout(form_layout)
                    .label_width(88.0)
                    .placeholder("パスワード")
                    .revealed(view.ci_secure_masked_open)
                    .on_toggle_reveal(move |next, _, cx| {
                        e_sec_mask.update(cx, |v, cx| {
                            v.ci_secure_masked_open = next;
                            cx.notify();
                        });
                    }),
                )
                .row(
                    SecureInput::grouped(
                        "ci-secure-disabled",
                        "Disabled",
                        view.ci_secure_disabled.clone(),
                        p,
                    )
                    .layout(form_layout)
                    .label_width(88.0)
                    .disabled(true),
                ),
        )
        .child(
            SecureInput::standalone("ci-secure-revealed", view.ci_secure_revealed.clone(), p)
                .style(SecureInputStyle::Standalone)
                .height(field_h)
                .label("Revealed")
                .label_width(92.0)
                .revealed(view.ci_secure_revealed_open)
                .on_toggle_reveal(move |next, _, cx| {
                    e_sec_rev.update(cx, |v, cx| {
                        v.ci_secure_revealed_open = next;
                        cx.notify();
                    });
                }),
        )
        .child(
            SecureInput::standalone("ci-secure-error", view.ci_secure_error.clone(), p)
                .shape(StandaloneInputShape::ContinuousRounded(14.0))
                .height(field_h)
                .label("Error")
                .label_width(92.0)
                .error(Some("エラー: パスワードは8文字以上で入力してください".into()))
                .revealed(view.ci_secure_error_open)
                .on_toggle_reveal(move |next, _, cx| {
                    e_sec_err.update(cx, |v, cx| {
                        v.ci_secure_error_open = next;
                        cx.notify();
                    });
                }),
        );

    // 4 · GroupedInlineInput (Default Horizontal & Stacked / Error / Disabled)
    let grouped_sec = FormSection::new("ci-grouped-form", p)
        .title("4 · GroupedInlineInput (Horizontal & Stacked · Default / Error / Disabled)")
        .helper_text("エラー行は色だけでなく警告メッセージで状態を明示します。")
        .layout(form_layout)
        .row(
            GroupedInlineInput::new("ci-grouped-default", "氏名", view.ci_grouped_default.clone(), p)
                .layout(form_layout)
                .label_width(138.0)
                .placeholder("氏名を入力"),
        )
        .row(
            GroupedInlineInput::new(
                "ci-grouped-stacked",
                "役職（Stacked）",
                view.ci_grouped_stacked.clone(),
                p,
            )
            .layout(FormLayout::Stacked)
            .placeholder("役職を入力"),
        )
        .row(
            GroupedInlineInput::new(
                "ci-grouped-error",
                "メール（Error）",
                view.ci_grouped_error.clone(),
                p,
            )
            .layout(form_layout)
            .label_width(138.0)
            .label_color(p.red)
            .text_color(p.red)
            .error(Some("エラー: 有効なメールアドレス形式ではありません".into()))
            .placeholder("name@example.com"),
        )
        .row(
            GroupedInlineInput::new(
                "ci-grouped-disabled",
                "権限（Disabled）",
                view.ci_grouped_disabled.clone(),
                p,
            )
            .layout(form_layout)
            .label_width(138.0)
            .disabled(true),
        );

    // 5 · MultilineInput (CJK multi-line · Default / Error / Disabled)
    let multiline_sec = FormSection::new("ci-multiline-form", p)
        .title("5 · MultilineInput (CJK Multi-Line · Default / Error / Disabled)")
        .helper_text("⚠ Error 状態では赤文字フィードバックと明確なエラー理由を表示します。")
        .row(
            MultilineInput::new("ci-multiline-default", view.ci_multiline_default.clone(), p)
                .label("自己紹介（Default · CJK）")
                .placeholder("複数行の日本語テキストを入力")
                .min_height(42.0)
                .font_size(13.5),
        )
        .row(
            MultilineInput::new("ci-multiline-error", view.ci_multiline_error.clone(), p)
                .label("備考（Error · CJK）")
                .text_color(p.red)
                .error(Some("エラー: 100文字以内で入力してください（現在超過）".into()))
                .min_height(38.0)
                .font_size(13.5),
        )
        .row(
            MultilineInput::new("ci-multiline-disabled", view.ci_multiline_disabled.clone(), p)
                .label("アーカイブ（Disabled · CJK）")
                .min_height(38.0)
                .font_size(13.5)
                .disabled(true),
        );

    // 6 · Raw TextInput Variants (Canvas-only comparison: Borderless vs legacy Filled / Outlined)
    let raw_text_sec = div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(catalog_section_label(
            "6 · Raw TextInput (Borderless vs Canvas-only Filled / Outlined outside FormSection)",
            p.text_secondary,
        ))
        .child(
            ContinuousCard::new("ci-raw-text-card", p)
                .padding(InsetEdges::all(12.0))
                .gap(8.0)
                .child(
                    TextInput::borderless("ci-raw-borderless", view.ci_raw_borderless.clone(), p)
                        .placeholder("Borderless (標準・内側枠なし)"),
                )
                .child(
                    TextInput::filled("ci-raw-filled", view.ci_raw_filled.clone(), p)
                        .placeholder("Canvas-only Filled")
                        .height(field_h),
                )
                .child(
                    TextInput::outlined("ci-raw-outlined", view.ci_raw_outlined.clone(), p)
                        .placeholder("Canvas-only Outlined")
                        .height(field_h),
                ),
        );

    let left_col = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(search_sec)
        .child(standalone_sec)
        .child(secure_sec);

    let right_col = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(grouped_sec)
        .child(multiline_sec)
        .child(raw_text_sec);

    let columns = if !is_compact {
        div()
            .w_full()
            .flex()
            .flex_row()
            .items_start()
            .gap(px(18.0))
            .child(left_col)
            .child(right_col)
    } else {
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(left_col)
            .child(right_col)
    };

    ScrollContainer::new("cat-inputs-scroll")
        .background(p.grouped_canvas_bg)
        .padding(InsetEdges::new(
            12.0,
            if is_compact { 14.0 } else { 22.0 },
            14.0,
            if is_compact { 14.0 } else { 22.0 },
        ))
        .gap(12.0)
        .child(header_strip)
        .child(columns)
}
