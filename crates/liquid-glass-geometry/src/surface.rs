use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, LayoutId,
    ParentElement, Pixels, Refineable, StyleRefinement, Styled, Window,
};
use smallvec::SmallVec;

use crate::concentric::ConcentricContext;
use crate::paint::{GeometryPaintStyle, paint_geometry_surface, with_geometry_clip};
use crate::shape::GeometryShape;

/// Reusable GPUI container element whose geometry (Continuous, Squircle, Superellipse,
/// Capsule, Circle, or Concentric) resolves dynamically at paint time against its laid-out
/// bounds and current display DPI scale factor, driving fill, border, shadows, and optional
/// child clipping from a single geometry definition.
pub struct GeometryBox {
    id: ElementId,
    shape: GeometryShape,
    concentric: Option<ConcentricContext>,
    paint_style: GeometryPaintStyle,
    style: StyleRefinement,
    children: SmallVec<[AnyElement; 2]>,
}

/// Constructs a new [`GeometryBox`] container with the given ID and [`GeometryShape`].
pub fn geometry_box(id: impl Into<ElementId>, shape: GeometryShape) -> GeometryBox {
    GeometryBox {
        id: id.into(),
        shape,
        concentric: None,
        paint_style: GeometryPaintStyle::default(),
        style: StyleRefinement::default(),
        children: SmallVec::new(),
    }
}

impl GeometryBox {
    pub fn shape(mut self, shape: GeometryShape) -> Self {
        self.shape = shape;
        self
    }

    pub fn concentric(mut self, ctx: ConcentricContext) -> Self {
        self.concentric = Some(ctx);
        self
    }

    pub fn paint_style(mut self, paint_style: GeometryPaintStyle) -> Self {
        self.paint_style = paint_style;
        self
    }

    pub fn clip_children(mut self, clip: bool) -> Self {
        self.paint_style.clip_children = clip;
        self
    }
}

impl Styled for GeometryBox {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for GeometryBox {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Element for GeometryBox {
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
        let resolved = self
            .shape
            .resolve(bounds, window.scale_factor(), self.concentric.as_ref());
        paint_geometry_surface(window, &resolved, &self.paint_style);

        if self.paint_style.clip_children {
            with_geometry_clip(window, &resolved, |window| {
                for child in &mut self.children {
                    child.paint(window, cx);
                }
            });
        } else {
            for child in &mut self.children {
                child.paint(window, cx);
            }
        }
    }
}
