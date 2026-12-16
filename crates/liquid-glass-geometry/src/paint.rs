use gpui::{
    BorderStyle, BoxShadow, Corners, Edges, Hsla, LayerFilter, ShaderInstance, Styled, Window, px,
    quad,
};
use smallvec::SmallVec;

use crate::concentric::ConcentricContext;
use crate::shaders::{curvature_compare_shader, superellipse_shader};
use crate::shape::{CornerRadii, CornerSmoothing, GeometryShape, ResolvedGeometry};

/// Unified visual paint specification driven by a single [`ResolvedGeometry`].
///
/// Ensures background fills, borders, outer drop shadows, inset shadows, and child
/// clipping masks all follow the exact same continuous curve / superellipse definition.
#[derive(Clone, Debug, Default)]
pub struct GeometryPaintStyle {
    pub background: Option<Hsla>,
    pub border_color: Option<Hsla>,
    pub border_width: f32,
    pub rim_highlight: f32,
    pub drop_shadows: SmallVec<[BoxShadow; 2]>,
    pub inset_shadows: SmallVec<[BoxShadow; 2]>,
    pub clip_children: bool,
}

impl GeometryPaintStyle {
    /// Solid background fill with no border or shadows.
    pub fn fill(background: Hsla) -> Self {
        Self {
            background: Some(background),
            ..Self::default()
        }
    }

    /// Background fill + crisp hairline border.
    pub fn fill_and_border(background: Hsla, border_width: f32, border_color: Hsla) -> Self {
        Self {
            background: Some(background),
            border_color: Some(border_color),
            border_width,
            ..Self::default()
        }
    }

    /// Border-only outline surface.
    pub fn outline(border_width: f32, border_color: Hsla) -> Self {
        Self {
            border_color: Some(border_color),
            border_width,
            ..Self::default()
        }
    }

    pub fn with_clip_children(mut self, clip: bool) -> Self {
        self.clip_children = clip;
        self
    }

    pub fn with_drop_shadow(mut self, shadow: BoxShadow) -> Self {
        self.drop_shadows.push(shadow);
        self
    }

    pub fn with_inset_shadow(mut self, shadow: BoxShadow) -> Self {
        self.inset_shadows.push(shadow);
        self
    }

    pub fn with_rim_highlight(mut self, strength: f32) -> Self {
        self.rim_highlight = strength.clamp(0.0, 1.0);
        self
    }
}

/// Paints outer drop shadows, fill + border (either GPU continuous SDF quad or custom WGSL
/// Lamé superellipse shader), and inset shadows from one unified [`ResolvedGeometry`].
pub fn paint_geometry_surface(
    window: &mut Window,
    geom: &ResolvedGeometry,
    style: &GeometryPaintStyle,
) {
    let corners = geom.gpui_corners();

    if !style.drop_shadows.is_empty() {
        window.paint_drop_shadows(geom.bounds, corners, geom.smoothing, &style.drop_shadows);
    }

    let bg = style.background.unwrap_or_else(Hsla::transparent_black);
    let border_col = style.border_color.unwrap_or_else(Hsla::transparent_black);
    let border_w = style.border_width.max(0.0);

    if let Some(exponent) = geom.superellipse_exponent {
        if let Ok(shader) = superellipse_shader() {
            let instance = ShaderInstance::at(0.0)
                .params(0, &[exponent, border_w, style.rim_highlight, 0.8])
                .color(0, bg)
                .color(1, border_col);
            window.paint_shader(geom.bounds, Corners::default(), &shader, instance);
        } else {
            let bw = px(border_w);
            window.paint_quad(
                quad(
                    geom.bounds,
                    corners,
                    bg,
                    Edges::all(bw),
                    border_col,
                    BorderStyle::Solid,
                )
                .corner_smoothing(geom.smoothing),
            );
        }
    } else if style.background.is_some() || (border_w > 0.0 && style.border_color.is_some()) {
        let bw = px(border_w);
        window.paint_quad(
            quad(
                geom.bounds,
                corners,
                bg,
                Edges::all(bw),
                border_col,
                BorderStyle::Solid,
            )
            .corner_smoothing(geom.smoothing),
        );
    }

    if !style.inset_shadows.is_empty() {
        window.paint_inset_shadows(geom.bounds, corners, geom.smoothing, &style.inset_shadows);
    }
}

/// Paints the GPU curvature comparison overlay (`curvature_compare_shader`) comparing any
/// resolved geometry contour against a pure-circular (`smoothing = 0.0`) reference contour.
pub fn paint_curvature_comparison(
    window: &mut Window,
    geom: &ResolvedGeometry,
    fill: Hsla,
    active_stroke: Hsla,
    circular_ref_stroke: Hsla,
    tangent_tick_color: Hsla,
    stroke_width: f32,
    show_circular_overlay: bool,
) {
    let Ok(shader) = curvature_compare_shader() else {
        return;
    };
    let lame_n = geom.superellipse_exponent.unwrap_or(0.0);
    let r = geom.radii;
    let instance = ShaderInstance::at(0.0)
        .params(
            0,
            &[
                r.top_left,
                r.top_right,
                r.bottom_right,
                r.bottom_left,
                geom.smoothing,
                lame_n,
                if show_circular_overlay { 1.0 } else { 0.0 },
                stroke_width.max(1.2),
            ],
        )
        .color(0, fill)
        .color(1, active_stroke)
        .color(2, circular_ref_stroke)
        .color(3, tangent_tick_color);
    window.paint_shader(geom.bounds, Corners::default(), &shader, instance);
}

/// Clips all painting inside `f` to `geom`'s exact continuous rounded perimeter using
/// GPUI's GPU `LayerFilter::clip_corners`.
pub fn with_geometry_clip<R>(
    window: &mut Window,
    geom: &ResolvedGeometry,
    f: impl FnOnce(&mut Window) -> R,
) -> R {
    let filter = LayerFilter {
        clip_corners: true,
        ..Default::default()
    };
    window.with_clipped_filter(
        geom.bounds,
        filter,
        geom.gpui_corners(),
        geom.smoothing,
        px(0.0),
        f,
    )
}

/// Extension trait adding ergonomic Continuous Geometry helpers to any GPUI [`Styled`] element.
pub trait StyledGeometryExt: Styled + Sized {
    /// Applies a [`GeometryShape`]'s corner radii and smoothing to this element's style.
    fn geometry_shape(self, shape: GeometryShape) -> Self {
        shape.apply_to_element(self)
    }

    /// Applies a derived [`ConcentricContext`] (4 independent corner radii + smoothing) directly.
    fn concentric_corners(self, ctx: &ConcentricContext) -> Self {
        ctx.apply_to_element(self)
    }

    /// Applies uniform continuous rounded corners (`smoothing` clamped to `0.0..=1.0`).
    fn continuous_rounded(mut self, radius: f32, smoothing: f32) -> Self {
        CornerRadii::all(radius).apply_to_style(self.style());
        self.corner_smoothing(CornerSmoothing::clamp(smoothing))
    }

    /// Applies independent 4-corner continuous radii (`tl, tr, br, bl`) and smoothing.
    fn continuous_corners(mut self, radii: CornerRadii, smoothing: f32) -> Self {
        radii.apply_to_style(self.style());
        self.corner_smoothing(CornerSmoothing::clamp(smoothing))
    }
}

impl<T: Styled> StyledGeometryExt for T {}
