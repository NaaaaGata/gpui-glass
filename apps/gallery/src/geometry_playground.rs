use gpui::{
    BoxShadow, Bounds, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, Window, canvas, div, hsla, point, px, size,
};
use liquid_glass_engine::glass_surface;
use liquid_glass_geometry::{
    ConcentricContext, CornerRadii, CornerSmoothing, GeometryPaintStyle, GeometryShape,
    InsetEdges, ResolvedGeometry, StyledGeometryExt, paint_curvature_comparison,
    paint_geometry_surface, with_geometry_clip,
};
use liquid_glass_ui::{
    Avatar, AvatarShape, AvatarStatus, CapsuleButton, ConcentricContainer, ContinuousCard,
    GlassTheme, Slider, SurfaceButtonSize, SurfaceButtonVariant, SurfacePalette, Toggle,
};

use crate::gallery_view::GalleryView;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GeometryShapeKind {
    #[default]
    Continuous,
    Squircle,
    Superellipse,
    Capsule,
    Circle,
    Concentric,
}

impl GeometryShapeKind {
    pub const ALL: [Self; 6] = [
        Self::Continuous,
        Self::Squircle,
        Self::Superellipse,
        Self::Capsule,
        Self::Circle,
        Self::Concentric,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Continuous => "Continuous",
            Self::Squircle => "Squircle",
            Self::Superellipse => "Superellipse",
            Self::Capsule => "Capsule",
            Self::Circle => "Circle",
            Self::Concentric => "Concentric",
        }
    }
}

#[derive(Clone, Debug)]
pub struct GeometryPlaygroundState {
    pub shape_kind: GeometryShapeKind,
    pub uniform_radius: f32,
    pub independent_corners: bool,
    pub corner_radii: CornerRadii,
    pub corner_smoothing: f32,
    pub superellipse_exponent: f32,
    pub concentric_padding: f32,
    pub container_width: f32,
    pub container_height: f32,
    pub show_circular_overlay: bool,
}

impl Default for GeometryPlaygroundState {
    fn default() -> Self {
        Self {
            shape_kind: GeometryShapeKind::Continuous,
            uniform_radius: 36.0,
            independent_corners: false,
            corner_radii: CornerRadii::new(44.0, 20.0, 44.0, 14.0),
            corner_smoothing: CornerSmoothing::APPLE_CONTINUOUS,
            superellipse_exponent: 4.2,
            concentric_padding: 14.0,
            container_width: 320.0,
            container_height: 168.0,
            show_circular_overlay: true,
        }
    }
}

impl GeometryPlaygroundState {
    pub fn active_radii(&self) -> CornerRadii {
        if self.independent_corners {
            self.corner_radii
        } else {
            CornerRadii::all(self.uniform_radius)
        }
    }

    pub fn parent_concentric(&self) -> ConcentricContext {
        ConcentricContext::new(self.active_radii(), self.corner_smoothing)
            .inset(InsetEdges::all(self.concentric_padding))
    }

    pub fn shape_for(&self, kind: GeometryShapeKind) -> GeometryShape {
        let radii = self.active_radii();
        match kind {
            GeometryShapeKind::Continuous => {
                GeometryShape::continuous_corners(radii, self.corner_smoothing)
            }
            GeometryShapeKind::Squircle => GeometryShape::squircle_corners(radii),
            GeometryShapeKind::Superellipse => {
                GeometryShape::superellipse(self.superellipse_exponent)
            }
            GeometryShapeKind::Capsule => GeometryShape::capsule(),
            GeometryShapeKind::Circle => GeometryShape::circle(),
            GeometryShapeKind::Concentric => GeometryShape::concentric_corners(
                CornerRadii::all(16.0),
                Some(self.corner_smoothing),
            ),
        }
    }

    pub fn active_shape(&self) -> GeometryShape {
        self.shape_for(self.shape_kind)
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

fn geo_slider(
    id: &'static str,
    label: &'static str,
    value_text: String,
    value: f32,
    min: f32,
    max: f32,
    theme: GlassTheme,
    entity: Entity<GalleryView>,
    apply: impl Fn(&mut GeometryPlaygroundState, f32) + 'static,
) -> Slider {
    Slider::new(id, value, min, max, theme)
        .label(label)
        .value_text(SharedString::from(value_text))
        .on_change(move |v, _, cx| {
            entity.update(cx, |s, cx| {
                apply(&mut s.geometry, v);
                cx.notify();
            });
        })
}

fn metric_pill(label: &'static str, val: String, palette: SurfacePalette) -> impl IntoElement {
    div()
        .px(px(10.0))
        .py(px(5.0))
        .bg(palette.secondary_fill)
        .continuous_rounded(10.0, CornerSmoothing::APPLE_CONTINUOUS)
        .flex()
        .flex_row()
        .items_center()
        .gap(px(5.0))
        .child(
            div()
                .text_size(px(10.5))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(palette.text_secondary)
                .child(label),
        )
        .child(
            div()
                .text_size(px(11.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(palette.text_primary)
                .child(SharedString::from(val)),
        )
}

pub fn render_geometry_playground(
    view: &GalleryView,
    entity: Entity<GalleryView>,
    theme: GlassTheme,
    window: &mut Window,
    _cx: &mut Context<GalleryView>,
) -> impl IntoElement {
    let palette = theme.surfaces();
    let geo = &view.geometry;
    let concentric_ctx = geo.parent_concentric();
    let active_shape = geo.active_shape();

    let preview_bounds = Bounds {
        origin: point(px(0.0), px(0.0)),
        size: size(px(geo.container_width), px(geo.container_height)),
    };
    let resolved: ResolvedGeometry = active_shape.resolve(
        preview_bounds,
        window.scale_factor(),
        Some(&concentric_ctx),
    );
    let (eff_exp, reach_px) = resolved.corner_metrics();

    // Colors for curvature shader
    let fill_col = if palette.mode.is_dark() {
        hsla(0.58, 0.78, 0.56, 0.20)
    } else {
        hsla(0.58, 0.86, 0.52, 0.14)
    };
    let active_stroke = palette.accent;
    let circular_ref_stroke = palette.red;
    let tick_col = palette.green;
    let show_overlay = geo.show_circular_overlay;
    let scale_factor = window.scale_factor();

    // Interactive Curvature Stage canvas
    let curvature_stage = div()
        .w_full()
        .h(px(210.0))
        .bg(palette.secondary_fill)
        .continuous_rounded(16.0, CornerSmoothing::APPLE_CONTINUOUS)
        .flex()
        .items_center()
        .justify_center()
        .relative()
        .child(
            div()
                .w(px(geo.container_width))
                .h(px(geo.container_height))
                .relative()
                .child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, _, window, _| {
                            let resolved_live = active_shape.resolve(
                                bounds,
                                window.scale_factor(),
                                Some(&concentric_ctx),
                            );
                            paint_curvature_comparison(
                                window,
                                &resolved_live,
                                fill_col,
                                active_stroke,
                                circular_ref_stroke,
                                tick_col,
                                2.4,
                                show_overlay,
                            );
                        },
                    )
                    .size_full(),
                )
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap(px(2.0))
                        .child(
                            div()
                                .text_size(px(14.0))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(palette.text_primary)
                                .child(geo.shape_kind.label()),
                        )
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(palette.text_secondary)
                                .child(SharedString::from(format!(
                                    "{:.0} x {:.0} px  ·  smoothing {:.2}",
                                    geo.container_width, geo.container_height, resolved.smoothing
                                ))),
                        ),
                ),
        )
        .child(
            // Legend badge top-right
            div()
                .absolute()
                .top(px(10.0))
                .right(px(12.0))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .px(px(10.0))
                .py(px(4.0))
                .rounded_full()
                .bg(palette.grouped_surface_bg)
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(4.0))
                        .child(div().w(px(8.0)).h(px(8.0)).rounded_full().bg(active_stroke))
                        .child(
                            div()
                                .text_size(px(10.5))
                                .text_color(palette.text_primary)
                                .child("Active Curve"),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(4.0))
                        .child(
                            div()
                                .w(px(8.0))
                                .h(px(8.0))
                                .rounded_full()
                                .bg(circular_ref_stroke),
                        )
                        .child(
                            div()
                                .text_size(px(10.5))
                                .text_color(palette.text_secondary)
                                .child("Circular r=R"),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(4.0))
                        .child(div().w(px(7.0)).h(px(7.0)).rounded_full().bg(tick_col))
                        .child(
                            div()
                                .text_size(px(10.5))
                                .text_color(palette.text_secondary)
                                .child("Reach"),
                        ),
                ),
        );

    let telemetry_strip = div()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap(px(6.0))
        .child(metric_pill(
            "Radii",
            format!(
                "{:.0}/{:.0}/{:.0}/{:.0}",
                resolved.radii.top_left,
                resolved.radii.top_right,
                resolved.radii.bottom_right,
                resolved.radii.bottom_left
            ),
            palette,
        ))
        .child(metric_pill(
            "Exponent n",
            format!("{:.2}", eff_exp),
            palette,
        ))
        .child(metric_pill(
            "Reach",
            format!("{:.1} px", reach_px),
            palette,
        ))
        .child(metric_pill(
            "DPI Scale",
            format!("{:.1}x", scale_factor),
            palette,
        ));

    // All 6 Shape Primitives side-by-side strip
    let mut primitives_row = div().w_full().flex().flex_row().gap(px(8.0));
    for (idx, &kind) in GeometryShapeKind::ALL.iter().enumerate() {
        let shape = geo.shape_for(kind);
        let selected = geo.shape_kind == kind;
        let e_pick = entity.clone();
        let bg = if selected {
            palette.accent_tint
        } else {
            palette.secondary_fill
        };
        let border_col = if selected {
            palette.accent
        } else {
            palette.hairline_border
        };

        primitives_row = primitives_row.child(
            div()
                .id(("geo-strip", idx))
                .flex_1()
                .p(px(7.0))
                .bg(bg)
                .border(px(if selected { 1.5 } else { 1.0 }))
                .border_color(border_col)
                .continuous_rounded(12.0, CornerSmoothing::APPLE_CONTINUOUS)
                .flex()
                .flex_col()
                .items_center()
                .gap(px(5.0))
                .cursor(gpui::CursorStyle::PointingHand)
                .on_click(move |_, _, cx| {
                    e_pick.update(cx, |s, cx| {
                        s.geometry.shape_kind = kind;
                        cx.notify();
                    });
                })
                .child(
                    div()
                        .w(px(56.0))
                        .h(px(36.0))
                        .child(
                            canvas(
                                |_, _, _| (),
                                move |bounds, _, window, _| {
                                    let r = shape.resolve(
                                        bounds,
                                        window.scale_factor(),
                                        Some(&concentric_ctx),
                                    );
                                    paint_geometry_surface(
                                        window,
                                        &r,
                                        &GeometryPaintStyle::fill_and_border(
                                            fill_col,
                                            1.5,
                                            active_stroke,
                                        ),
                                    );
                                },
                            )
                            .size_full(),
                        ),
                )
                .child(
                    div()
                        .text_size(px(10.5))
                        .font_weight(if selected {
                            gpui::FontWeight::BOLD
                        } else {
                            gpui::FontWeight::MEDIUM
                        })
                        .text_color(if selected {
                            palette.accent
                        } else {
                            palette.text_secondary
                        })
                        .child(kind.label()),
                ),
        );
    }

    let stage_card = ContinuousCard::new("geo-stage-card", palette)
        .title("Curvature & Continuous Corner Inspector")
        .subtitle("GPU SDF & WGSL Lamé superellipse compared live against circular arc (smoothing = 0.0)")
        .radius(20.0)
        .padding(14.0)
        .child(curvature_stage)
        .child(telemetry_strip)
        .child(primitives_row);

    // Panel B1: Concentricity Nesting Live Inspector (3 levels)
    let pad = geo.concentric_padding;
    let c0 = ConcentricContext::new(geo.active_radii(), geo.corner_smoothing);
    let c1 = c0.inset(pad);
    let c2 = c1.inset(pad);

    let nesting_card = ContinuousCard::new("geo-concentric-card", palette)
        .title("Concentric Nesting Chain")
        .subtitle(SharedString::from(format!(
            "r_inner = max(0, r_outer - {:.0}px)",
            pad
        )))
        .radius(20.0)
        .padding(14.0)
        .child(
            ConcentricContainer::new("nest-0", c0.radii.max_radius(), pad)
                .corners(c0.radii)
                .smoothing(c0.smoothing)
                .background(palette.secondary_fill)
                .hairline_border(1.0, palette.hairline_border)
                .child(
                    div()
                        .pb(px(6.0))
                        .text_size(px(10.5))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(palette.text_secondary)
                        .child(SharedString::from(format!(
                            "L0 Outer · r={:.1}px  s={:.2}",
                            c0.radii.max_radius(),
                            c0.smoothing
                        ))),
                )
                .child(
                    ConcentricContainer::nested("nest-1", &c0, pad)
                        .background(palette.grouped_surface_bg)
                        .hairline_border(1.0, palette.accent)
                        .child(
                            div()
                                .pb(px(6.0))
                                .text_size(px(10.5))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(palette.accent)
                                .child(SharedString::from(format!(
                                    "L1 Mid · r={:.1}px (concentric)",
                                    c1.radii.max_radius()
                                ))),
                        )
                        .child_with_concentric(move |ctx2| {
                            div()
                                .w_full()
                                .p(px(10.0))
                                .bg(palette.accent_tint)
                                .concentric_corners(&ctx2)
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(2.0))
                                        .child(
                                            div()
                                                .text_size(px(11.0))
                                                .font_weight(gpui::FontWeight::BOLD)
                                                .text_color(palette.text_primary)
                                                .child(SharedString::from(format!(
                                                    "L2 Inner · r={:.1}px",
                                                    c2.radii.max_radius()
                                                ))),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(10.0))
                                                .text_color(palette.text_secondary)
                                                .child("Input / media / card slot"),
                                        ),
                                )
                                .child(
                                    CapsuleButton::new("nested-cta", "Nested", palette)
                                        .size(SurfaceButtonSize::Small)
                                        .variant(SurfaceButtonVariant::Filled),
                                )
                                .into_any_element()
                        }),
                ),
        );

    // Panel B2: Shared Geometry Definition Across Layers (Fill, Clip Mask, Shadow, Liquid Glass)
    let shadow_col = if palette.mode.is_dark() {
        hsla(0.0, 0.0, 0.0, 0.68)
    } else {
        hsla(0.62, 0.25, 0.12, 0.28)
    };
    let shadow_card_bg = if palette.mode.is_dark() {
        palette.tertiary_fill
    } else {
        palette.grouped_surface_bg
    };
    let mut glass_mat = theme.material;
    glass_mat.corner_smoothing = resolved.smoothing;
    let glass_preview = glass_surface("geo-glass-sync", glass_mat, theme.mode)
        .shape(active_shape)
        .concentric(concentric_ctx)
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .text_size(px(10.5))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme.palette.text_primary)
                .child("Liquid Glass"),
        );

    let shared_layers_card = ContinuousCard::new("geo-layers-card", palette)
        .title("Unified Shape Consumers")
        .subtitle("Fill, GPU clip mask, shadow & Liquid Glass share 1 ResolvedGeometry")
        .radius(20.0)
        .padding(14.0)
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .gap(px(10.0))
                .child(
                    // 1. Fill & Border
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(4.0))
                        .child(
                            div()
                                .w_full()
                                .h(px(64.0))
                                .child(
                                    canvas(
                                        |_, _, _| (),
                                        move |bounds, _, window, _| {
                                            let r = active_shape.resolve(
                                                bounds,
                                                window.scale_factor(),
                                                Some(&concentric_ctx),
                                            );
                                            paint_geometry_surface(
                                                window,
                                                &r,
                                                &GeometryPaintStyle::fill_and_border(
                                                    fill_col,
                                                    1.8,
                                                    active_stroke,
                                                ),
                                            );
                                        },
                                    )
                                    .size_full(),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(10.0))
                                .text_color(palette.text_secondary)
                                .child("Fill + Border"),
                        ),
                )
                .child(
                    // 2. GPU Clipping Mask over stripes
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(4.0))
                        .child(
                            div()
                                .w_full()
                                .h(px(64.0))
                                .child(
                                    canvas(
                                        |_, _, _| (),
                                        move |bounds, _, window, _| {
                                            let r = active_shape.resolve(
                                                bounds,
                                                window.scale_factor(),
                                                Some(&concentric_ctx),
                                            );
                                            paint_geometry_surface(
                                                window,
                                                &r,
                                                &GeometryPaintStyle::fill(palette.secondary_fill),
                                            );
                                            with_geometry_clip(window, &r, |window| {
                                                let stripes = [
                                                    palette.accent,
                                                    palette.green,
                                                    palette.orange,
                                                    palette.purple,
                                                ];
                                                let sw = f32::from(bounds.size.width) / 4.0;
                                                for (i, col) in stripes.iter().enumerate() {
                                                    let b = Bounds {
                                                        origin: point(
                                                            bounds.origin.x + px(i as f32 * sw),
                                                            bounds.origin.y,
                                                        ),
                                                        size: size(px(sw + 1.0), bounds.size.height),
                                                    };
                                                    window.paint_quad(gpui::fill(b, *col));
                                                }
                                            });
                                        },
                                    )
                                    .size_full(),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(10.0))
                                .text_color(palette.text_secondary)
                                .child("Clip Mask"),
                        ),
                )
                .child(
                    // 3. Continuous Drop Shadow
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(4.0))
                        .child(
                            div()
                                .w_full()
                                .h(px(64.0))
                                .p(px(5.0))
                                .child(
                                    canvas(
                                        |_, _, _| (),
                                        move |bounds, _, window, _| {
                                            let r = active_shape.resolve(
                                                bounds,
                                                window.scale_factor(),
                                                Some(&concentric_ctx),
                                            );
                                            paint_geometry_surface(
                                                window,
                                                &r,
                                                &GeometryPaintStyle::fill_and_border(
                                                    shadow_card_bg,
                                                    1.0,
                                                    palette.hairline_border,
                                                )
                                                .with_drop_shadow(BoxShadow {
                                                    color: shadow_col,
                                                    offset: point(px(0.0), px(6.0)),
                                                    blur_radius: px(12.0),
                                                    spread_radius: px(0.0),
                                                    inset: false,
                                                }),
                                            );
                                        },
                                    )
                                    .size_full(),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(10.0))
                                .text_color(palette.text_secondary)
                                .child("Shadow"),
                        ),
                )
                .child(
                    // 4. Unified Liquid Glass Lens over chromatic stripes
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(4.0))
                        .child(
                            div()
                                .w_full()
                                .h(px(64.0))
                                .p(px(5.0))
                                .relative()
                                .overflow_hidden()
                                .continuous_rounded(12.0, CornerSmoothing::APPLE_CONTINUOUS)
                                .child(
                                    div()
                                        .absolute()
                                        .inset_0()
                                        .flex()
                                        .flex_row()
                                        .child(div().flex_1().h_full().bg(palette.accent))
                                        .child(div().flex_1().h_full().bg(palette.orange))
                                        .child(div().flex_1().h_full().bg(palette.purple))
                                        .child(div().flex_1().h_full().bg(palette.green)),
                                )
                                .child(glass_preview),
                        )
                        .child(
                            div()
                                .text_size(px(10.0))
                                .text_color(palette.text_secondary)
                                .child("Liquid Glass"),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .pt(px(4.0))
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(palette.text_secondary)
                        .child("Avatar & Squircle Clip Sync:"),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            Avatar::new("pg-av-circle", "CC", palette)
                                .size_px(30.0)
                                .shape(AvatarShape::Circle)
                                .status(AvatarStatus::Online),
                        )
                        .child(
                            Avatar::new("pg-av-squircle", "SQ", palette)
                                .size_px(30.0)
                                .shape(AvatarShape::Squircle)
                                .fill(palette.purple)
                                .status(AvatarStatus::Away),
                        ),
                ),
        );

    let bottom_row = div()
        .w_full()
        .flex()
        .flex_row()
        .gap(px(12.0))
        .child(div().flex_1().min_w_0().child(nesting_card))
        .child(div().flex_1().min_w_0().child(shared_layers_card));

    let left_col = div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(stage_card)
        .child(bottom_row);

    let right_panel = render_geometry_controls_panel(view, entity, theme, palette);

    div()
        .size_full()
        .p(px(16.0))
        .bg(palette.grouped_canvas_bg)
        .flex()
        .flex_row()
        .gap(px(14.0))
        .child(left_col)
        .child(right_panel)
}

fn render_geometry_controls_panel(
    view: &GalleryView,
    entity: Entity<GalleryView>,
    theme: GlassTheme,
    palette: SurfacePalette,
) -> impl IntoElement {
    let geo = &view.geometry;
    let e_reset = entity.clone();
    let e_indep = entity.clone();
    let e_overlay = entity.clone();
    let e_s0 = entity.clone();
    let e_s6 = entity.clone();
    let e_s1 = entity.clone();

    let mut sliders = div()
        .id("geo-controls-scroll")
        .w_full()
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .pr(px(4.0))
        .flex()
        .flex_col()
        .gap(px(9.0));

    if !geo.independent_corners {
        sliders = sliders.child(geo_slider(
            "g-radius",
            "Corner Radius",
            format!("{:.1} px", geo.uniform_radius),
            geo.uniform_radius,
            0.0,
            90.0,
            theme,
            entity.clone(),
            |g, v| {
                g.uniform_radius = v;
            },
        ));
    } else {
        sliders = sliders
            .child(geo_slider(
                "g-tl",
                "Top-Left Radius",
                format!("{:.1} px", geo.corner_radii.top_left),
                geo.corner_radii.top_left,
                0.0,
                90.0,
                theme,
                entity.clone(),
                |g, v| g.corner_radii.top_left = v,
            ))
            .child(geo_slider(
                "g-tr",
                "Top-Right Radius",
                format!("{:.1} px", geo.corner_radii.top_right),
                geo.corner_radii.top_right,
                0.0,
                90.0,
                theme,
                entity.clone(),
                |g, v| g.corner_radii.top_right = v,
            ))
            .child(geo_slider(
                "g-br",
                "Bottom-Right Radius",
                format!("{:.1} px", geo.corner_radii.bottom_right),
                geo.corner_radii.bottom_right,
                0.0,
                90.0,
                theme,
                entity.clone(),
                |g, v| g.corner_radii.bottom_right = v,
            ))
            .child(geo_slider(
                "g-bl",
                "Bottom-Left Radius",
                format!("{:.1} px", geo.corner_radii.bottom_left),
                geo.corner_radii.bottom_left,
                0.0,
                90.0,
                theme,
                entity.clone(),
                |g, v| g.corner_radii.bottom_left = v,
            ));
    }

    sliders = sliders
        .child(geo_slider(
            "g-smooth",
            "Corner Smoothing",
            format!("{:.2}", geo.corner_smoothing),
            geo.corner_smoothing,
            0.0,
            1.0,
            theme,
            entity.clone(),
            |g, v| g.corner_smoothing = v,
        ))
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .gap(px(6.0))
                .child(
                    CapsuleButton::new("sm-0", "0.0 Circ", palette)
                        .size(SurfaceButtonSize::Small)
                        .variant(if geo.corner_smoothing < 0.05 {
                            SurfaceButtonVariant::Tinted
                        } else {
                            SurfaceButtonVariant::Secondary
                        })
                        .on_click(move |_, _, cx| {
                            e_s0.update(cx, |s, cx| {
                                s.geometry.corner_smoothing = 0.0;
                                cx.notify();
                            });
                        }),
                )
                .child(
                    CapsuleButton::new("sm-6", "0.65 Cont", palette)
                        .size(SurfaceButtonSize::Small)
                        .variant(
                            if (geo.corner_smoothing - CornerSmoothing::APPLE_CONTINUOUS).abs()
                                < 0.04
                            {
                                SurfaceButtonVariant::Tinted
                            } else {
                                SurfaceButtonVariant::Secondary
                            },
                        )
                        .on_click(move |_, _, cx| {
                            e_s6.update(cx, |s, cx| {
                                s.geometry.corner_smoothing = CornerSmoothing::APPLE_CONTINUOUS;
                                cx.notify();
                            });
                        }),
                )
                .child(
                    CapsuleButton::new("sm-1", "1.0 Squircle", palette)
                        .size(SurfaceButtonSize::Small)
                        .variant(if geo.corner_smoothing > 0.95 {
                            SurfaceButtonVariant::Tinted
                        } else {
                            SurfaceButtonVariant::Secondary
                        })
                        .on_click(move |_, _, cx| {
                            e_s1.update(cx, |s, cx| {
                                s.geometry.corner_smoothing = 1.0;
                                cx.notify();
                            });
                        }),
                ),
        )
        .child(geo_slider(
            "g-exp",
            "Superellipse Exponent (n)",
            format!("{:.2}", geo.superellipse_exponent),
            geo.superellipse_exponent,
            2.0,
            8.0,
            theme,
            entity.clone(),
            |g, v| g.superellipse_exponent = v,
        ))
        .child(geo_slider(
            "g-pad",
            "Concentric Padding",
            format!("{:.0} px", geo.concentric_padding),
            geo.concentric_padding,
            4.0,
            36.0,
            theme,
            entity.clone(),
            |g, v| g.concentric_padding = v,
        ))
        .child(geo_slider(
            "g-w",
            "Container Width",
            format!("{:.0} px", geo.container_width),
            geo.container_width,
            140.0,
            440.0,
            theme,
            entity.clone(),
            |g, v| g.container_width = v,
        ))
        .child(geo_slider(
            "g-h",
            "Container Height",
            format!("{:.0} px", geo.container_height),
            geo.container_height,
            70.0,
            196.0,
            theme,
            entity.clone(),
            |g, v| g.container_height = v,
        ));

    div()
        .w(px(336.0))
        .h_full()
        .p(px(16.0))
        .bg(palette.grouped_surface_bg)
        .continuous_rounded(22.0, CornerSmoothing::APPLE_CONTINUOUS)
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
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
                                .text_color(palette.text_primary)
                                .child("Geometry Controls"),
                        )
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(palette.text_secondary)
                                .child("Dynamic bounds, smoothing & concentricity"),
                        ),
                )
                .child(
                    CapsuleButton::new("geo-reset", "Reset", palette)
                        .size(SurfaceButtonSize::Small)
                        .variant(SurfaceButtonVariant::Secondary)
                        .on_click(move |_, _, cx| {
                            e_reset.update(cx, |s, cx| {
                                s.geometry.reset();
                                cx.notify();
                            });
                        }),
                ),
        )
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    Toggle::new("geo-indep-corners", geo.independent_corners, theme)
                        .label("4 Corners")
                        .on_change(move |on, _, cx| {
                            e_indep.update(cx, |s, cx| {
                                s.geometry.independent_corners = on;
                                cx.notify();
                            });
                        }),
                )
                .child(
                    Toggle::new("geo-circ-overlay", geo.show_circular_overlay, theme)
                        .label("Arc Overlay")
                        .on_change(move |on, _, cx| {
                            e_overlay.update(cx, |s, cx| {
                                s.geometry.show_circular_overlay = on;
                                cx.notify();
                            });
                        }),
                ),
        )
        .child(sliders)
}
