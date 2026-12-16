use gpui::{
    Context, Entity, IntoElement, ParentElement, SharedString, Styled, Window, div, px,
};
use liquid_glass_engine::GlassThemeMode;
use liquid_glass_geometry::{CornerSmoothing, StyledGeometryExt};
use liquid_glass_ui::{
    Avatar, AvatarShape, AvatarStatus, CapsuleButton, CircularButton, ConcentricContainer,
    ContinuousCard, FormSection, GlassIcon, GlassTheme, NavigationHeader, SettingsRow,
    SettingsSection, SurfaceButtonSize, SurfaceButtonVariant,
};

use crate::gallery_view::{GalleryTab, GalleryView};

#[derive(Clone, Debug)]
pub struct ComponentsShowcaseState {
    pub auto_concentric: bool,
    pub continuous_clipping: bool,
    pub notifications_enabled: bool,
    pub selected_density: usize,
    pub last_event: SharedString,
}

impl Default for ComponentsShowcaseState {
    fn default() -> Self {
        Self {
            auto_concentric: true,
            continuous_clipping: true,
            notifications_enabled: false,
            selected_density: 1,
            last_event: "Interactive grouped list & geometry components ready".into(),
        }
    }
}

pub fn render_components_showcase(
    view: &GalleryView,
    entity: Entity<GalleryView>,
    theme: GlassTheme,
    _window: &mut Window,
    _cx: &mut Context<GalleryView>,
) -> impl IntoElement {
    let palette = theme.surfaces();
    let cs = &view.components_state;

    let e_back = entity.clone();
    let e_done = entity.clone();
    let e_row_theme = entity.clone();
    let e_row_shape = entity.clone();
    let e_row_sec = entity.clone();
    let e_tog_concentric = entity.clone();
    let e_tog_clip = entity.clone();
    let e_tog_notif = entity.clone();
    let e_d0 = entity.clone();
    let e_d1 = entity.clone();
    let e_d2 = entity.clone();

    let header = NavigationHeader::new("comp-nav-header", "Geometry UI Components", palette)
        .subtitle(cs.last_event.clone())
        .leading(
            CircularButton::new("nav-back", GlassIcon::Back, palette)
                .size(SurfaceButtonSize::Small)
                .variant(SurfaceButtonVariant::Secondary)
                .on_click(move |_, _, cx| {
                    e_back.update(cx, |s, cx| {
                        s.tab = GalleryTab::GeometryPlayground;
                        cx.notify();
                    });
                }),
        )
        .trailing(
            CapsuleButton::new(
                "nav-mode-pill",
                if view.mode.is_dark() { "Light Mode" } else { "Dark Mode" },
                palette,
            )
            .icon(if view.mode.is_dark() {
                GlassIcon::Sun
            } else {
                GlassIcon::Moon
            })
            .size(SurfaceButtonSize::Small)
            .variant(SurfaceButtonVariant::Tinted)
            .on_click(move |_, _, cx| {
                e_done.update(cx, |s, cx| {
                    s.set_mode(if s.mode.is_dark() {
                        GlassThemeMode::Light
                    } else {
                        GlassThemeMode::Dark
                    });
                    s.components_state.last_event = "Toggled appearance mode".into();
                    cx.notify();
                });
            }),
        )
        .trailing(
            Avatar::new("nav-avatar", "YL", palette)
                .size_px(32.0)
                .shape(AvatarShape::Squircle)
                .fill(palette.purple)
                .status(AvatarStatus::Online),
        );

    // Left column: SettingsSection (which internally uses InsetGroupedList + SettingsRow) & FormSection
    let settings_section = SettingsSection::new("showcase-settings-sec", palette)
        .header("APPEARANCE & CONTINUOUS LIST")
        .footer("InsetGroupedList rounds only its outer perimeter smoothly and clips top/bottom rows with GPUI LayerFilter; internal rows rely solely on padding and hairline dividers.")
        .radius(18.0)
        .smoothing(CornerSmoothing::APPLE_CONTINUOUS)
        .divider_inset_left(56.0)
        .row(
            SettingsRow::new("sr-profile", "Color Polarity", palette)
                .subtitle("Adaptive Light & Dark surface palette")
                .icon(GlassIcon::Palette, palette.accent)
                .value_chevron(if view.mode.is_dark() { "Dark" } else { "Light" })
                .on_click(move |_, _, cx| {
                    e_row_theme.update(cx, |s, cx| {
                        s.set_mode(s.mode.toggled());
                        s.components_state.last_event = "Clicked SettingsRow -> Color Polarity".into();
                        cx.notify();
                    });
                }),
        )
        .row(
            SettingsRow::new("sr-shape", "Corner Smoothing", palette)
                .subtitle("G2-like continuous squircle transition")
                .icon(GlassIcon::Shapes, palette.purple)
                .value_chevron(format!("{:.2}", view.geometry.corner_smoothing))
                .on_click(move |_, _, cx| {
                    e_row_shape.update(cx, |s, cx| {
                        s.components_state.last_event =
                            "Clicked SettingsRow -> Corner Smoothing".into();
                        cx.notify();
                    });
                }),
        )
        .row(
            SettingsRow::new("sr-concentric", "Concentric Child Radii", palette)
                .subtitle("r_inner = max(0, r_outer - padding)")
                .icon(GlassIcon::Layers, palette.green)
                .toggle(cs.auto_concentric, move |val, _, cx| {
                    e_tog_concentric.update(cx, |s, cx| {
                        s.components_state.auto_concentric = val;
                        s.components_state.last_event =
                            format!("Concentric derivation -> {val}").into();
                        cx.notify();
                    });
                }),
        )
        .row(
            SettingsRow::new("sr-clip", "Outer Perimeter Clip Mask", palette)
                .icon(GlassIcon::Shield, palette.orange)
                .toggle(cs.continuous_clipping, move |val, _, cx| {
                    e_tog_clip.update(cx, |s, cx| {
                        s.components_state.continuous_clipping = val;
                        s.components_state.last_event =
                            format!("Perimeter clip mask -> {val}").into();
                        cx.notify();
                    });
                }),
        )
        .row(
            SettingsRow::new("sr-notif", "Alerts & Notifications", palette)
                .icon(GlassIcon::Bell, palette.red)
                .toggle(cs.notifications_enabled, move |val, _, cx| {
                    e_tog_notif.update(cx, |s, cx| {
                        s.components_state.notifications_enabled = val;
                        s.components_state.last_event = format!("Alerts -> {val}").into();
                        cx.notify();
                    });
                }),
        )
        .row(
            SettingsRow::new("sr-sec", "Privacy & Permissions", palette)
                .icon(GlassIcon::Lock, palette.text_secondary)
                .badge("Verified")
                .on_click(move |_, _, cx| {
                    e_row_sec.update(cx, |s, cx| {
                        s.components_state.last_event = "Clicked SettingsRow -> Privacy".into();
                        cx.notify();
                    });
                }),
        );

    // Clean segmented pill row inside FormSection
    let density_labels = ["Compact", "Balanced", "Spacious"];
    let mut density_pills = div()
        .flex()
        .flex_row()
        .gap(px(4.0))
        .p(px(3.0))
        .bg(palette.secondary_fill)
        .continuous_rounded(10.0, CornerSmoothing::APPLE_CONTINUOUS);

    for (idx, lbl) in density_labels.iter().enumerate() {
        let active = cs.selected_density == idx;
        let e_click = match idx {
            0 => e_d0.clone(),
            1 => e_d1.clone(),
            _ => e_d2.clone(),
        };
        density_pills = density_pills.child(
            CapsuleButton::new(("form-dens", idx), *lbl, palette)
                .size(SurfaceButtonSize::Small)
                .variant(if active {
                    SurfaceButtonVariant::Filled
                } else {
                    SurfaceButtonVariant::Plain
                })
                .on_click(move |_, _, cx| {
                    e_click.update(cx, |s, cx| {
                        s.components_state.selected_density = idx;
                        s.components_state.last_event =
                            format!("FormSection density -> {}", density_labels[idx]).into();
                        cx.notify();
                    });
                }),
        );
    }

    let form_section = FormSection::new("showcase-form", palette)
        .title("FORM SECTION & CONCENTRIC FIELDS")
        .helper_text("Hierarchy built cleanly from surface contrast, alignment, and concentric radii — zero unnecessary shadows or borders.")
        .radius(18.0)
        .field_row("f-workspace", "Workspace", "GPUI Continuous Geometry")
        .field_row("f-curve", "Curve Algorithm", "Continuous Squircle SDF (0.65)")
        .row(
            div()
                .w_full()
                .px(px(16.0))
                .py(px(9.0))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(13.5))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(palette.text_primary)
                        .child("Layout Density"),
                )
                .child(density_pills),
        );

    let left_col = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(settings_section)
        .child(form_section);

    // Right column: ContinuousCard + ConcentricContainer, CapsuleButton/CircularButton matrix, Avatar showcase
    let card_demo = ContinuousCard::new("comp-card-demo", palette)
        .title("ContinuousCard & ConcentricContainer")
        .subtitle("Nested containers automatically derive matching inner corner radii")
        .radius(22.0)
        .padding(14.0)
        .child(
            ConcentricContainer::new("comp-concentric-outer", 20.0, 12.0)
                .background(palette.secondary_fill)
                .child(
                    div()
                        .pb(px(6.0))
                        .text_size(px(11.0))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(palette.text_secondary)
                        .child("Outer ConcentricContainer · r = 20px · pad = 12px"),
                )
                .child_with_concentric(move |inner_ctx| {
                    div()
                        .w_full()
                        .p(px(12.0))
                        .bg(palette.grouped_surface_bg)
                        .concentric_corners(&inner_ctx)
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(10.0))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(10.0))
                                .child(
                                    Avatar::new("card-av", "CG", palette)
                                        .size_px(38.0)
                                        .shape(AvatarShape::Squircle)
                                        .fill(palette.green)
                                        .status(AvatarStatus::Online),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(1.0))
                                        .child(
                                            div()
                                                .text_size(px(13.0))
                                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                                .text_color(palette.text_primary)
                                                .child("Inner Surface · r = 8.0px"),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(11.0))
                                                .text_color(palette.text_secondary)
                                                .child("Derived from parent minus padding"),
                                        ),
                                ),
                        )
                        .child(
                            CapsuleButton::new("card-open-btn", "Inspect", palette)
                                .size(SurfaceButtonSize::Small)
                                .variant(SurfaceButtonVariant::Tinted),
                        )
                        .into_any_element()
                }),
        );

    let e_cap1 = entity.clone();
    let e_cap2 = entity.clone();
    let e_circ1 = entity.clone();

    let buttons_card = ContinuousCard::new("comp-buttons-card", palette)
        .title("CapsuleButton & CircularButton")
        .subtitle("Pure GeometryShape::Capsule (r = h/2) and GeometryShape::Circle (r = d/2)")
        .radius(22.0)
        .padding(14.0)
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .child(
                    CapsuleButton::new("cb-filled", "Primary Action", palette)
                        .icon(GlassIcon::Sparkle)
                        .variant(SurfaceButtonVariant::Filled)
                        .on_click(move |_, _, cx| {
                            e_cap1.update(cx, |s, cx| {
                                s.components_state.last_event = "Clicked Filled CapsuleButton".into();
                                cx.notify();
                            });
                        }),
                )
                .child(
                    CapsuleButton::new("cb-tinted", "Tinted Pill", palette)
                        .icon(GlassIcon::Check)
                        .variant(SurfaceButtonVariant::Tinted)
                        .on_click(move |_, _, cx| {
                            e_cap2.update(cx, |s, cx| {
                                s.components_state.last_event = "Clicked Tinted CapsuleButton".into();
                                cx.notify();
                            });
                        }),
                )
                .child(
                    CapsuleButton::new("cb-sec", "Secondary", palette)
                        .variant(SurfaceButtonVariant::Secondary),
                )
                .child(
                    CapsuleButton::new("cb-plain", "Plain", palette)
                        .variant(SurfaceButtonVariant::Plain),
                ),
        )
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .pt(px(2.0))
                .child(
                    div()
                        .text_size(px(11.5))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(palette.text_secondary)
                        .child("CircularButton:"),
                )
                .child(
                    CircularButton::new("circ-fill", GlassIcon::Plus, palette)
                        .variant(SurfaceButtonVariant::Filled)
                        .on_click(move |_, _, cx| {
                            e_circ1.update(cx, |s, cx| {
                                s.components_state.last_event = "Clicked CircularButton (+)".into();
                                cx.notify();
                            });
                        }),
                )
                .child(
                    CircularButton::new("circ-tint", GlassIcon::Star, palette)
                        .variant(SurfaceButtonVariant::Tinted),
                )
                .child(
                    CircularButton::new("circ-sec", GlassIcon::Search, palette)
                        .variant(SurfaceButtonVariant::Secondary),
                )
                .child(
                    CircularButton::new("circ-lg", GlassIcon::Share, palette)
                        .size(SurfaceButtonSize::Large)
                        .variant(SurfaceButtonVariant::Secondary),
                )
                .child(
                    CircularButton::new("circ-sm", GlassIcon::Info, palette)
                        .size(SurfaceButtonSize::Small)
                        .variant(SurfaceButtonVariant::Plain),
                ),
        );

    let avatars_card = ContinuousCard::new("comp-avatars-card", palette)
        .title("Avatar (Circle & Squircle with Concentric Rings)")
        .subtitle("GPU clip mask + concentric outer ring + status indicator")
        .radius(22.0)
        .padding(14.0)
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .child(
                    Avatar::new("av-c1", "AL", palette)
                        .size_px(36.0)
                        .shape(AvatarShape::Circle)
                        .fill(palette.accent)
                        .status(AvatarStatus::Online),
                )
                .child(
                    Avatar::new("av-c2", "MK", palette)
                        .size_px(48.0)
                        .shape(AvatarShape::Circle)
                        .fill(palette.orange)
                        .ring(palette.orange)
                        .status(AvatarStatus::Away),
                )
                .child(
                    Avatar::new("av-s1", "SQ", palette)
                        .size_px(48.0)
                        .shape(AvatarShape::Squircle)
                        .fill(palette.purple)
                        .status(AvatarStatus::Online),
                )
                .child(
                    Avatar::new("av-s2", "UI", palette)
                        .size_px(56.0)
                        .shape(AvatarShape::Squircle)
                        .fill(palette.green)
                        .ring(palette.green)
                        .status(AvatarStatus::Offline),
                ),
        );

    let right_col = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(card_demo)
        .child(buttons_card)
        .child(avatars_card);

    div()
        .size_full()
        .bg(palette.grouped_canvas_bg)
        .flex()
        .flex_col()
        .child(header)
        .child(
            div()
                .flex_1()
                .min_h_0()
                .p(px(18.0))
                .flex()
                .flex_row()
                .gap(px(16.0))
                .child(left_col)
                .child(right_col),
        )
}
