use gpui::{Styled, px};

use crate::shape::{CornerRadii, CornerSmoothing, GeometryShape, ResolvedGeometry};

/// Logical pixel insets passed to concentric radius calculation.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct InsetEdges {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl InsetEdges {
    /// Zero inset on all edges.
    #[inline]
    pub const fn zero() -> Self {
        Self::all(0.0)
    }

    /// Uniform inset on all four edges.
    #[inline]
    pub const fn all(inset: f32) -> Self {
        Self {
            top: inset,
            right: inset,
            bottom: inset,
            left: inset,
        }
    }

    /// Symmetric horizontal (`x`) and vertical (`y`) insets.
    #[inline]
    pub const fn xy(horizontal: f32, vertical: f32) -> Self {
        Self {
            top: vertical,
            right: horizontal,
            bottom: vertical,
            left: horizontal,
        }
    }

    /// Explicit per-edge insets in CSS order (`top, right, bottom, left`).
    #[inline]
    pub const fn new(top: f32, right: f32, bottom: f32, left: f32) -> Self {
        Self {
            top,
            right,
            bottom,
            left,
        }
    }

    /// Effective corner offset for each quadrant (using the larger adjacent edge inset).
    #[inline]
    fn corner_offsets(self) -> (f32, f32, f32, f32) {
        (
            self.left.max(self.top).max(0.0),
            self.right.max(self.top).max(0.0),
            self.right.max(self.bottom).max(0.0),
            self.left.max(self.bottom).max(0.0),
        )
    }
}

impl From<f32> for InsetEdges {
    fn from(value: f32) -> Self {
        Self::all(value)
    }
}

/// Carries outer corner radii and smoothing into nested children so buttons, cards,
/// inputs, images, sheets, and popovers maintain mathematical concentricity:
/// `r_inner = max(0, r_outer - padding)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConcentricContext {
    pub radii: CornerRadii,
    pub smoothing: f32,
}

impl Default for ConcentricContext {
    fn default() -> Self {
        Self {
            radii: CornerRadii::all(24.0),
            smoothing: CornerSmoothing::APPLE_CONTINUOUS,
        }
    }
}

impl ConcentricContext {
    /// Creates a new concentric context from explicit corner radii and smoothing.
    #[inline]
    pub fn new(radii: CornerRadii, smoothing: f32) -> Self {
        Self {
            radii,
            smoothing: CornerSmoothing::clamp(smoothing),
        }
    }

    /// Creates a uniform concentric context from a single outer radius and smoothing.
    #[inline]
    pub fn uniform(radius: f32, smoothing: f32) -> Self {
        Self::new(CornerRadii::all(radius.max(0.0)), smoothing)
    }

    /// Derives a concentric context directly from a parent's `ResolvedGeometry`.
    #[inline]
    pub fn from_resolved(resolved: &ResolvedGeometry) -> Self {
        Self {
            radii: resolved.radii,
            smoothing: resolved.smoothing,
        }
    }

    /// Derives the inner concentric context when inset by `padding` logical pixels.
    ///
    /// For each corner `(outer_r - max(adj_pad_x, adj_pad_y)).max(0.0)` preserves equal visual
    /// margin thickness around the entire corner arc.
    pub fn inset(&self, padding: impl Into<InsetEdges>) -> Self {
        let pad = padding.into();
        let (tl_off, tr_off, br_off, bl_off) = pad.corner_offsets();
        Self {
            radii: CornerRadii::new(
                (self.radii.top_left - tl_off).max(0.0),
                (self.radii.top_right - tr_off).max(0.0),
                (self.radii.bottom_right - br_off).max(0.0),
                (self.radii.bottom_left - bl_off).max(0.0),
            ),
            smoothing: self.smoothing,
        }
    }

    /// Like [`Self::inset`], but preserves at least `min_radius` on corners that were already
    /// rounded (`outer_r > 0`) so deeply nested controls keep a subtle continuous corner.
    pub fn inset_with_minimum(&self, padding: impl Into<InsetEdges>, min_radius: f32) -> Self {
        let pad = padding.into();
        let (tl_off, tr_off, br_off, bl_off) = pad.corner_offsets();
        let floor = |outer: f32, off: f32| -> f32 {
            if outer <= 0.0 {
                0.0
            } else {
                (outer - off).max(min_radius.min(outer)).max(0.0)
            }
        };
        Self {
            radii: CornerRadii::new(
                floor(self.radii.top_left, tl_off),
                floor(self.radii.top_right, tr_off),
                floor(self.radii.bottom_right, br_off),
                floor(self.radii.bottom_left, bl_off),
            ),
            smoothing: self.smoothing,
        }
    }

    /// Returns a continuous rounded rectangle [`GeometryShape`] representing this concentric context.
    #[inline]
    pub fn to_shape(&self) -> GeometryShape {
        GeometryShape::ContinuousRoundedRect {
            radii: self.radii,
            smoothing: self.smoothing,
        }
    }

    /// Applies the concentric corner radii and smoothing to any GPUI `Styled` element.
    pub fn apply_to_element<E: Styled>(&self, mut element: E) -> E {
        self.radii.apply_to_style(element.style());
        element.corner_smoothing(self.smoothing)
    }

    /// Helper returning formatted corner radius pixel values (for HUD / inspectors).
    pub fn summary_radii(&self) -> [f32; 4] {
        [
            self.radii.top_left,
            self.radii.top_right,
            self.radii.bottom_right,
            self.radii.bottom_left,
        ]
    }

    /// Returns the uniform scalar radius if all four corners match within 0.05px.
    pub fn uniform_radius(&self) -> Option<f32> {
        let r = self.radii.top_left;
        if (self.radii.top_right - r).abs() < 0.05
            && (self.radii.bottom_right - r).abs() < 0.05
            && (self.radii.bottom_left - r).abs() < 0.05
        {
            Some(r)
        } else {
            None
        }
    }

    /// Converts to GPUI `Corners<Pixels>`.
    #[inline]
    pub fn gpui_corners(&self) -> gpui::Corners<gpui::Pixels> {
        gpui::Corners {
            top_left: px(self.radii.top_left.max(0.0)),
            top_right: px(self.radii.top_right.max(0.0)),
            bottom_right: px(self.radii.bottom_right.max(0.0)),
            bottom_left: px(self.radii.bottom_left.max(0.0)),
        }
    }
}
