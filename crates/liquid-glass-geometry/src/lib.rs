//! Independent Continuous Geometry Engine for GPUI.
//!
//! Provides unified curvature-continuous rounded rectangles, squircles, full-perimeter
//! Lamé superellipses (`|x/a|^n + |y/b|^n = 1`), capsules, circles, and concentric nested
//! corner radius derivation shared across solid fills, borders, shadows, clipping masks,
//! and Liquid Glass material surfaces.

mod concentric;
mod environment;
mod paint;
mod shaders;
mod shape;
mod surface;

pub use concentric::{ConcentricContext, InsetEdges};
pub use environment::{
    COMPACT_VIEWPORT_BREAKPOINT_PX, EXPANDED_VIEWPORT_BREAKPOINT_PX, InputModality, TargetPlatform,
    UiEnvironment, ViewportClass, detect_target_platform, viewport_from_width,
};
pub use paint::{
    GeometryPaintStyle, StyledGeometryExt, paint_curvature_comparison, paint_geometry_surface,
    with_geometry_clip,
};
pub use shaders::{curvature_compare_shader, superellipse_shader, validate_geometry_shaders};
pub use shape::{
    CornerRadii, CornerSmoothing, GeometryShape, ResolvedGeometry, SQUIRCLE_REACH, ThemeMode,
};
pub use surface::{GeometryBox, geometry_box};

#[cfg(test)]
mod tests {
    use gpui::{Bounds, point, px, size};

    use super::*;

    fn rect(w: f32, h: f32) -> Bounds<gpui::Pixels> {
        Bounds {
            origin: point(px(10.0), px(20.0)),
            size: size(px(w), px(h)),
        }
    }

    #[test]
    fn four_corner_proportional_clamping_prevents_overlap() {
        let radii = CornerRadii::new(80.0, 80.0, 20.0, 20.0);
        // top edge sum is 160 in a 100px wide box -> scale = 100 / 160 = 0.625
        let clamped = radii.clamped_to(100.0, 120.0);
        assert!((clamped.top_left - 50.0).abs() < 1e-4);
        assert!((clamped.top_right - 50.0).abs() < 1e-4);
        assert!((clamped.bottom_right - 12.5).abs() < 1e-4);
        assert!((clamped.bottom_left - 12.5).abs() < 1e-4);
    }

    #[test]
    fn concentric_insets_derive_uniform_and_asymmetric_radii() {
        let outer = ConcentricContext::uniform(28.0, CornerSmoothing::APPLE_CONTINUOUS);
        let mid = outer.inset(InsetEdges::all(10.0));
        assert!((mid.radii.top_left - 18.0).abs() < 1e-4);
        assert!((mid.radii.bottom_right - 18.0).abs() < 1e-4);
        assert!((mid.smoothing - CornerSmoothing::APPLE_CONTINUOUS).abs() < 1e-4);

        // Asymmetric padding takes the larger adjacent edge per corner
        let asym = outer.inset(InsetEdges::new(8.0, 14.0, 20.0, 6.0));
        assert!((asym.radii.top_left - 20.0).abs() < 1e-4); // 28 - max(6, 8)
        assert!((asym.radii.top_right - 14.0).abs() < 1e-4); // 28 - max(14, 8)
        assert!((asym.radii.bottom_right - 8.0).abs() < 1e-4); // 28 - max(14, 20)
        assert!((asym.radii.bottom_left - 8.0).abs() < 1e-4); // 28 - max(6, 20)

        // Floor at zero when padding exceeds outer radius
        let deep = mid.inset(InsetEdges::all(24.0));
        assert_eq!(deep.radii, CornerRadii::zero());
    }

    #[test]
    fn all_six_shapes_resolve_and_recompute_on_resize() {
        let b_small = rect(120.0, 60.0);
        let b_large = rect(240.0, 96.0);

        let continuous = GeometryShape::continuous(18.0, 0.72);
        let r_cont = continuous.resolve(b_small, 2.0, None);
        assert_eq!(r_cont.radii, CornerRadii::all(18.0));
        assert!((r_cont.smoothing - 0.72).abs() < 1e-5);
        assert_eq!(r_cont.scale_factor, 2.0);

        let squircle = GeometryShape::squircle(22.0);
        assert!((squircle.resolve(b_small, 2.0, None).smoothing - 1.0).abs() < 1e-5);

        let superellipse = GeometryShape::superellipse(4.5);
        assert_eq!(
            superellipse.resolve(b_small, 2.0, None).superellipse_exponent,
            Some(4.5)
        );

        let capsule = GeometryShape::capsule();
        assert!((capsule.resolve(b_small, 1.0, None).radii.top_left - 30.0).abs() < 1e-4);
        assert!((capsule.resolve(b_large, 2.0, None).radii.top_left - 48.0).abs() < 1e-4);

        let circle = GeometryShape::circle();
        let rc = circle.resolve(b_large, 2.0, None);
        assert_eq!(f32::from(rc.bounds.size.width), 96.0);
        assert_eq!(f32::from(rc.bounds.size.height), 96.0);
        assert!((rc.radii.top_left - 48.0).abs() < 1e-4);

        let parent_ctx = ConcentricContext::uniform(26.0, 0.65).inset(8.0);
        let concentric = GeometryShape::concentric(10.0);
        let r_con = concentric.resolve(b_small, 2.0, Some(&parent_ctx));
        assert!((r_con.radii.top_left - 18.0).abs() < 1e-4);
        let r_fallback = concentric.resolve(b_small, 2.0, None);
        assert!((r_fallback.radii.top_left - 10.0).abs() < 1e-4);
    }

    #[test]
    fn corner_smoothing_exponent_increases_strictly_with_smoothing() {
        let (exp0, reach0) = CornerSmoothing::corner_metrics(20.0, 0.0, 120.0, 80.0);
        let (exp6, reach6) = CornerSmoothing::corner_metrics(20.0, 0.6, 120.0, 80.0);
        let (exp10, reach10) = CornerSmoothing::corner_metrics(20.0, 1.0, 120.0, 80.0);
        assert!((exp0 - 2.0).abs() < 1e-4);
        assert!(exp6 > exp0 && exp10 > exp6);
        assert!(reach6 > reach0 && reach10 > reach6);
    }

    #[test]
    fn wgsl_geometry_shaders_validate_cleanly() {
        validate_geometry_shaders().expect("WGSL geometry shaders must pass naga validation");
    }
}
