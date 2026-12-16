use gpui::{AbsoluteLength, Bounds, Corners, Pixels, StyleRefinement, Styled, px};

use crate::concentric::{ConcentricContext, InsetEdges};

/// Visual polarity of the host interface (shared across geometry-only and Liquid Glass modes).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ThemeMode {
    #[default]
    Light,
    Dark,
}

impl ThemeMode {
    #[inline]
    pub fn is_dark(self) -> bool {
        matches!(self, Self::Dark)
    }

    #[inline]
    pub fn toggled(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }
}

/// Reach multiplier derived from Apple/Figma continuous corner squircle geometry
/// (matches `sonorahq/gpui`'s Metal fragment shader `SQUIRCLE_REACH`).
pub const SQUIRCLE_REACH: f32 = 0.528_665;

/// Standard corner smoothing constants.
pub struct CornerSmoothing;

impl CornerSmoothing {
    /// Pure circular arc (`G1` tangent continuity at straight-to-curve transition).
    pub const CIRCULAR: f32 = 0.0;
    /// Balanced Figma-style continuous corner (`60%` smoothing).
    pub const CONTINUOUS: f32 = 0.60;
    /// Default Apple-inspired continuous rounded corner (`65%` smoothing).
    pub const APPLE_CONTINUOUS: f32 = 0.65;
    /// Full squircle corner transition (`100%` smoothing).
    pub const SQUIRCLE: f32 = 1.0;

    /// Clamps any smoothing scalar to `0.0..=1.0`.
    #[inline]
    pub fn clamp(value: f32) -> f32 {
        if value.is_finite() {
            value.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// Computes `(superellipse_exponent, tangent_reach_px)` mirroring the GPU shader math
    /// for a corner of `radius` inside a container with `half_width`/`half_height`.
    pub fn corner_metrics(
        radius: f32,
        smoothing: f32,
        half_width: f32,
        half_height: f32,
    ) -> (f32, f32) {
        let s = Self::clamp(smoothing);
        let room = half_width.min(half_height).max(0.0);
        let r = radius.clamp(0.0, room);
        if r <= 0.0 || s <= 0.0 {
            return (2.0, r);
        }
        let extent = (r * (1.0 + SQUIRCLE_REACH * s)).min(room).max(r);
        if extent <= 0.0 {
            return (2.0, r);
        }
        let inset = (1.0 - std::f32::consts::FRAC_1_SQRT_2) * r / extent;
        if inset <= 0.0 || inset >= 1.0 {
            return (2.0, extent);
        }
        let exponent = (-1.0 / (1.0 - inset).log2()).max(2.0);
        (exponent, extent)
    }
}

/// Independent corner radii in logical pixels (`top_left`, `top_right`, `bottom_right`, `bottom_left`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CornerRadii {
    pub top_left: f32,
    pub top_right: f32,
    pub bottom_right: f32,
    pub bottom_left: f32,
}

impl CornerRadii {
    /// Zero radii on all four corners (sharp rectangle).
    #[inline]
    pub const fn zero() -> Self {
        Self::all(0.0)
    }

    /// Uniform radius on all four corners.
    #[inline]
    pub const fn all(radius: f32) -> Self {
        Self {
            top_left: radius,
            top_right: radius,
            bottom_right: radius,
            bottom_left: radius,
        }
    }

    /// Independent corner radii in CSS clockwise order (`tl, tr, br, bl`).
    #[inline]
    pub const fn new(top_left: f32, top_right: f32, bottom_right: f32, bottom_left: f32) -> Self {
        Self {
            top_left,
            top_right,
            bottom_right,
            bottom_left,
        }
    }

    /// Rounded top edge (`top_left` and `top_right` set to `radius`).
    #[inline]
    pub const fn top(radius: f32) -> Self {
        Self::new(radius, radius, 0.0, 0.0)
    }

    /// Rounded bottom edge (`bottom_left` and `bottom_right` set to `radius`).
    #[inline]
    pub const fn bottom(radius: f32) -> Self {
        Self::new(0.0, 0.0, radius, radius)
    }

    /// Rounded left edge (`top_left` and `bottom_left` set to `radius`).
    #[inline]
    pub const fn left(radius: f32) -> Self {
        Self::new(radius, 0.0, 0.0, radius)
    }

    /// Rounded right edge (`top_right` and `bottom_right` set to `radius`).
    #[inline]
    pub const fn right(radius: f32) -> Self {
        Self::new(0.0, radius, radius, 0.0)
    }

    /// Maximum radius among the four corners.
    #[inline]
    pub fn max_radius(self) -> f32 {
        self.top_left
            .max(self.top_right)
            .max(self.bottom_right)
            .max(self.bottom_left)
            .max(0.0)
    }

    /// Average non-negative corner radius across all four corners.
    #[inline]
    pub fn average_radius(self) -> f32 {
        (self.top_left.max(0.0)
            + self.top_right.max(0.0)
            + self.bottom_right.max(0.0)
            + self.bottom_left.max(0.0))
            * 0.25
    }

    /// Proportionally scales all corners so no pair of adjacent corners exceeds its edge length,
    /// matching CSS/Figma corner-overlap clamping.
    pub fn clamped_to(self, width: f32, height: f32) -> Self {
        let w = width.max(0.0);
        let h = height.max(0.0);
        if w <= 0.0 || h <= 0.0 {
            return Self::zero();
        }
        let tl = self.top_left.max(0.0);
        let tr = self.top_right.max(0.0);
        let br = self.bottom_right.max(0.0);
        let bl = self.bottom_left.max(0.0);

        let mut f = 1.0_f32;
        for (sum, side) in [
            (tl + tr, w),
            (bl + br, w),
            (tl + bl, h),
            (tr + br, h),
        ] {
            if sum > 0.0 {
                f = f.min(side / sum);
            }
        }
        Self {
            top_left: tl * f,
            top_right: tr * f,
            bottom_right: br * f,
            bottom_left: bl * f,
        }
    }

    /// Converts to GPUI `Corners<Pixels>`.
    #[inline]
    pub fn to_gpui_corners(self) -> Corners<Pixels> {
        Corners {
            top_left: px(self.top_left.max(0.0)),
            top_right: px(self.top_right.max(0.0)),
            bottom_right: px(self.bottom_right.max(0.0)),
            bottom_left: px(self.bottom_left.max(0.0)),
        }
    }

    /// Applies all four corner radii directly onto a GPUI `StyleRefinement`.
    pub fn apply_to_style(self, style: &mut StyleRefinement) {
        style.corner_radii.top_left = Some(AbsoluteLength::Pixels(px(self.top_left.max(0.0))));
        style.corner_radii.top_right = Some(AbsoluteLength::Pixels(px(self.top_right.max(0.0))));
        style.corner_radii.bottom_right =
            Some(AbsoluteLength::Pixels(px(self.bottom_right.max(0.0))));
        style.corner_radii.bottom_left =
            Some(AbsoluteLength::Pixels(px(self.bottom_left.max(0.0))));
    }
}

impl From<f32> for CornerRadii {
    fn from(radius: f32) -> Self {
        Self::all(radius)
    }
}

impl From<Corners<Pixels>> for CornerRadii {
    fn from(c: Corners<Pixels>) -> Self {
        Self {
            top_left: f32::from(c.top_left),
            top_right: f32::from(c.top_right),
            bottom_right: f32::from(c.bottom_right),
            bottom_left: f32::from(c.bottom_left),
        }
    }
}

/// High-level declarative shape specification resolved dynamically against element bounds
/// and concentric parent contexts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GeometryShape {
    /// Continuous rounded rectangle with independent corner radii and curvature smoothing (`0..=1`).
    ContinuousRoundedRect {
        radii: CornerRadii,
        smoothing: f32,
    },
    /// Full squircle rounded rectangle (`smoothing = 1.0`).
    Squircle {
        radii: CornerRadii,
    },
    /// True full-perimeter Lamé superellipse (`|x/a|^n + |y/b|^n = 1`), rendered via GPU shader.
    Superellipse {
        exponent: f32,
    },
    /// Full-height or full-width pill capsule (`radius = min(w, h) * 0.5`).
    Capsule,
    /// Circle inscribed in bounds (`radius = min(w, h) * 0.5`).
    Circle,
    /// Automatically derives radii from an enclosing `ConcentricContext` when available.
    ConcentricRoundedRect {
        fallback_radii: CornerRadii,
        smoothing: Option<f32>,
    },
}

impl Default for GeometryShape {
    fn default() -> Self {
        Self::continuous(16.0, CornerSmoothing::APPLE_CONTINUOUS)
    }
}

impl GeometryShape {
    /// Continuous rounded rectangle with uniform radius and smoothing (`0.0..=1.0`).
    #[inline]
    pub const fn continuous(radius: f32, smoothing: f32) -> Self {
        Self::ContinuousRoundedRect {
            radii: CornerRadii::all(radius),
            smoothing,
        }
    }

    /// Continuous rounded rectangle with independent 4-corner radii.
    #[inline]
    pub const fn continuous_corners(radii: CornerRadii, smoothing: f32) -> Self {
        Self::ContinuousRoundedRect { radii, smoothing }
    }

    /// Squircle with uniform radius (`smoothing = 1.0`).
    #[inline]
    pub const fn squircle(radius: f32) -> Self {
        Self::Squircle {
            radii: CornerRadii::all(radius),
        }
    }

    /// Squircle with independent 4-corner radii (`smoothing = 1.0`).
    #[inline]
    pub const fn squircle_corners(radii: CornerRadii) -> Self {
        Self::Squircle { radii }
    }

    /// Full-perimeter Lamé superellipse (`|x/a|^n + |y/b|^n = 1`).
    #[inline]
    pub const fn superellipse(exponent: f32) -> Self {
        Self::Superellipse { exponent }
    }

    /// Full capsule / pill stadium shape.
    #[inline]
    pub const fn capsule() -> Self {
        Self::Capsule
    }

    /// Exact circle shape (`r = min(w, h) * 0.5`).
    #[inline]
    pub const fn circle() -> Self {
        Self::Circle
    }

    /// Concentric shape resolving against the parent container's `ConcentricContext`, or
    /// falling back to `fallback_radius` when rendered outside a concentric parent.
    #[inline]
    pub const fn concentric(fallback_radius: f32) -> Self {
        Self::ConcentricRoundedRect {
            fallback_radii: CornerRadii::all(fallback_radius),
            smoothing: None,
        }
    }

    /// Concentric shape with explicit fallback corner radii and optional smoothing override.
    #[inline]
    pub const fn concentric_corners(fallback_radii: CornerRadii, smoothing: Option<f32>) -> Self {
        Self::ConcentricRoundedRect {
            fallback_radii,
            smoothing,
        }
    }

    /// Resolves this shape into concrete pixel geometry for `bounds` at `scale_factor`.
    pub fn resolve(
        &self,
        bounds: Bounds<Pixels>,
        scale_factor: f32,
        concentric: Option<&ConcentricContext>,
    ) -> ResolvedGeometry {
        let width = f32::from(bounds.size.width).max(0.0);
        let height = f32::from(bounds.size.height).max(0.0);
        let half_min = width.min(height) * 0.5;
        let scale_factor = if scale_factor.is_finite() && scale_factor > 0.0 {
            scale_factor
        } else {
            1.0
        };

        match *self {
            Self::ContinuousRoundedRect { radii, smoothing } => ResolvedGeometry {
                kind: *self,
                bounds,
                radii: radii.clamped_to(width, height),
                smoothing: CornerSmoothing::clamp(smoothing),
                superellipse_exponent: None,
                scale_factor,
            },
            Self::Squircle { radii } => ResolvedGeometry {
                kind: *self,
                bounds,
                radii: radii.clamped_to(width, height),
                smoothing: CornerSmoothing::SQUIRCLE,
                superellipse_exponent: None,
                scale_factor,
            },
            Self::Superellipse { exponent } => {
                let n = if exponent.is_finite() {
                    exponent.clamp(2.0, 12.0)
                } else {
                    4.0
                };
                // Equivalent approximate radii for drop shadow / clipping interoperability.
                let approx_r = (half_min * (0.38 + 0.16 * ((4.0 / n).min(1.0)))).min(half_min);
                ResolvedGeometry {
                    kind: *self,
                    bounds,
                    radii: CornerRadii::all(approx_r),
                    smoothing: CornerSmoothing::SQUIRCLE,
                    superellipse_exponent: Some(n),
                    scale_factor,
                }
            }
            Self::Capsule => ResolvedGeometry {
                kind: *self,
                bounds,
                radii: CornerRadii::all(half_min),
                smoothing: CornerSmoothing::CIRCULAR,
                superellipse_exponent: None,
                scale_factor,
            },
            Self::Circle => {
                let side = width.min(height);
                let cx = f32::from(bounds.origin.x) + (width - side) * 0.5;
                let cy = f32::from(bounds.origin.y) + (height - side) * 0.5;
                let circle_bounds = Bounds {
                    origin: gpui::point(px(cx), px(cy)),
                    size: gpui::size(px(side), px(side)),
                };
                ResolvedGeometry {
                    kind: *self,
                    bounds: circle_bounds,
                    radii: CornerRadii::all(side * 0.5),
                    smoothing: CornerSmoothing::CIRCULAR,
                    superellipse_exponent: None,
                    scale_factor,
                }
            }
            Self::ConcentricRoundedRect {
                fallback_radii,
                smoothing,
            } => {
                let (raw_radii, resolved_smoothing) = match concentric {
                    Some(ctx) => (
                        ctx.radii,
                        CornerSmoothing::clamp(smoothing.unwrap_or(ctx.smoothing)),
                    ),
                    None => (
                        fallback_radii,
                        CornerSmoothing::clamp(
                            smoothing.unwrap_or(CornerSmoothing::APPLE_CONTINUOUS),
                        ),
                    ),
                };
                ResolvedGeometry {
                    kind: *self,
                    bounds,
                    radii: raw_radii.clamped_to(width, height),
                    smoothing: resolved_smoothing,
                    superellipse_exponent: None,
                    scale_factor,
                }
            }
        }
    }

    /// Applies static shape corner properties (for non-size-dependent shapes) onto a GPUI element.
    pub fn apply_to_element<E: Styled>(&self, mut element: E) -> E {
        match *self {
            Self::ContinuousRoundedRect { radii, smoothing } => {
                radii.apply_to_style(element.style());
                element.corner_smoothing(CornerSmoothing::clamp(smoothing))
            }
            Self::Squircle { radii } => {
                radii.apply_to_style(element.style());
                element.squircle()
            }
            Self::Capsule | Self::Circle => {
                element.rounded_full().corner_smoothing(0.0)
            }
            Self::Superellipse { .. } => {
                element.rounded(px(28.0)).squircle()
            }
            Self::ConcentricRoundedRect {
                fallback_radii,
                smoothing,
            } => {
                fallback_radii.apply_to_style(element.style());
                element.corner_smoothing(
                    smoothing
                        .map(CornerSmoothing::clamp)
                        .unwrap_or(CornerSmoothing::APPLE_CONTINUOUS),
                )
            }
        }
    }
}

/// Concrete resolved geometry for a laid-out element bounds and DPI scale factor.
///
/// Serves as the single source of truth shared across solid backgrounds, borders, shadows,
/// rounded clipping masks, custom WGSL superellipse shaders, and Liquid Glass surfaces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResolvedGeometry {
    pub kind: GeometryShape,
    pub bounds: Bounds<Pixels>,
    pub radii: CornerRadii,
    pub smoothing: f32,
    pub superellipse_exponent: Option<f32>,
    pub scale_factor: f32,
}

impl ResolvedGeometry {
    /// Returns GPUI `Corners<Pixels>` for quad, shadow, clip mask, and Liquid Glass primitives.
    #[inline]
    pub fn gpui_corners(&self) -> Corners<Pixels> {
        self.radii.to_gpui_corners()
    }

    /// Derives a child `ConcentricContext` inset by `padding` logical pixels.
    #[inline]
    pub fn child_concentric(&self, padding: InsetEdges) -> ConcentricContext {
        ConcentricContext::from_resolved(self).inset(padding)
    }

    /// Analytical `(exponent, tangent_reach_px)` of the top-left / average corner.
    pub fn corner_metrics(&self) -> (f32, f32) {
        if let Some(n) = self.superellipse_exponent {
            let half_min = (f32::from(self.bounds.size.width)
                .min(f32::from(self.bounds.size.height))
                * 0.5)
                .max(0.0);
            return (n, half_min);
        }
        CornerSmoothing::corner_metrics(
            self.radii.max_radius(),
            self.smoothing,
            f32::from(self.bounds.size.width) * 0.5,
            f32::from(self.bounds.size.height) * 0.5,
        )
    }

    /// Applies resolved corner radii and smoothing to a GPUI `StyleRefinement`.
    pub fn apply_to_style(&self, style: &mut StyleRefinement) {
        self.radii.apply_to_style(style);
        style.corner_smoothing = Some(self.smoothing);
    }
}
