use gpui::{
    AnyElement, App, Bounds, Corners, Element, ElementId, GlobalElementId, InspectorElementId,
    LayoutId, ParentElement, Pixels, Refineable, StyleRefinement, Styled, Window, px,
};
use liquid_glass_geometry::{ConcentricContext, GeometryShape, ResolvedGeometry};
use smallvec::SmallVec;

use crate::material::{GlassMaterial, GlassThemeMode};
use crate::morph::GlassMorphConfig;

/// Paints outside shadows + the GPU Liquid Glass material driven directly by a shared
/// [`ResolvedGeometry`] from `liquid-glass-geometry`.
pub fn paint_glass_with_geometry(
    window: &mut Window,
    geometry: &ResolvedGeometry,
    mut material: GlassMaterial,
    morph: Option<GlassMorphConfig>,
    mode: GlassThemeMode,
) {
    material.corner_smoothing = geometry.smoothing;
    let corners = geometry.gpui_corners();
    let shadows = material.outer_shadows(mode);
    if !shadows.is_empty() {
        window.paint_drop_shadows(geometry.bounds, corners, geometry.smoothing, &shadows);
    }
    window.paint_liquid_glass(material.to_spec(geometry.bounds, corners, mode, morph));
}

/// Paints outside shadows + the GPU Liquid Glass material for any rounded rectangle.
pub fn paint_glass_surface(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    corner_radii: Corners<Pixels>,
    material: GlassMaterial,
    morph: Option<GlassMorphConfig>,
    mode: GlassThemeMode,
) {
    let shadows = material.outer_shadows(mode);
    if !shadows.is_empty() {
        window.paint_drop_shadows(bounds, corner_radii, material.corner_smoothing, &shadows);
    }
    window.paint_liquid_glass(material.to_spec(bounds, corner_radii, mode, morph));
}

/// Reusable GPUI container element that paints a physical Liquid Glass material behind
/// its children without tying rendering logic to any specific UI component.
///
/// Can optionally bind a [`GeometryShape`] (and optional [`ConcentricContext`]) so the
/// glass lens shares the exact same continuous / squircle / capsule / concentric shape
/// definition as solid fills, borders, shadows, and clipping masks.
pub struct GlassSurface {
    id: ElementId,
    material: GlassMaterial,
    mode: GlassThemeMode,
    morph: Option<GlassMorphConfig>,
    shape: Option<GeometryShape>,
    concentric: Option<ConcentricContext>,
    style: StyleRefinement,
    children: SmallVec<[AnyElement; 2]>,
}

/// Creates a new `GlassSurface` container with the given element ID and material.
pub fn glass_surface(
    id: impl Into<ElementId>,
    material: GlassMaterial,
    mode: GlassThemeMode,
) -> GlassSurface {
    let mut style = StyleRefinement::default();
    let r = gpui::AbsoluteLength::Pixels(px(material.corner_radius));
    style.corner_radii.top_left = Some(r);
    style.corner_radii.top_right = Some(r);
    style.corner_radii.bottom_right = Some(r);
    style.corner_radii.bottom_left = Some(r);

    GlassSurface {
        id: id.into(),
        material,
        mode,
        morph: None,
        shape: None,
        concentric: None,
        style,
        children: SmallVec::new(),
    }
}

impl GlassSurface {
    pub fn morph(mut self, morph: GlassMorphConfig) -> Self {
        self.morph = Some(morph);
        self
    }

    pub fn material(mut self, material: GlassMaterial) -> Self {
        self.material = material;
        self
    }

    /// Binds a shared [`GeometryShape`] to resolve this glass surface's corners and smoothing.
    pub fn shape(mut self, shape: GeometryShape) -> Self {
        self.shape = Some(shape);
        self
    }

    /// Supplies a parent [`ConcentricContext`] when `shape` is [`GeometryShape::ConcentricRoundedRect`].
    pub fn concentric(mut self, ctx: ConcentricContext) -> Self {
        self.concentric = Some(ctx);
        self
    }
}

impl Styled for GlassSurface {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for GlassSurface {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Element for GlassSurface {
    type RequestLayoutState = SmallVec<[LayoutId; 2]>;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = gpui::Style::default();
        style.refine(&self.style);
        let child_ids: SmallVec<[LayoutId; 2]> = self
            .children
            .iter_mut()
            .map(|child| child.request_layout(window, cx))
            .collect();
        let layout_id = window.request_layout(style, child_ids.iter().copied(), cx);
        (layout_id, child_ids)
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        for child in &mut self.children {
            child.prepaint(window, cx);
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(shape) = self.shape {
            let resolved =
                shape.resolve(bounds, window.scale_factor(), self.concentric.as_ref());
            paint_glass_with_geometry(window, &resolved, self.material, self.morph, self.mode);
        } else {
            let mut style = gpui::Style::default();
            style.refine(&self.style);
            let radii = style.corner_radii.to_pixels(window.rem_size());
            paint_glass_surface(window, bounds, radii, self.material, self.morph, self.mode);
        }
        for child in &mut self.children {
            child.paint(window, cx);
        }
    }
}
