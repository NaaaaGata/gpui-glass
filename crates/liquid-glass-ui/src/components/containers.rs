use gpui::{
    AnyElement, App, ElementId, Hsla, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    ScrollHandle, SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use liquid_glass_geometry::{
    ConcentricContext, CornerRadii, CornerSmoothing, GeometryShape, InsetEdges, StyledGeometryExt,
};
use smallvec::SmallVec;

use crate::theme::{SurfacePalette, default_cjk_font_family};

/// Container applying continuous corner geometry and computing an inset [`ConcentricContext`]
/// for child components (buttons, inputs, images, cards, avatars, sheets) so nested radii
/// stay mathematically concentric (`r_inner = max(0, r_outer - padding)`).
#[derive(IntoElement)]
pub struct ConcentricContainer {
    id: ElementId,
    outer_radii: CornerRadii,
    smoothing: f32,
    padding: InsetEdges,
    background: Option<Hsla>,
    border_width: f32,
    border_color: Option<Hsla>,
    clip_children: bool,
    children: SmallVec<[AnyElement; 4]>,
    #[allow(clippy::type_complexity)]
    builder: Option<Box<dyn FnOnce(ConcentricContext) -> AnyElement>>,
}

impl ConcentricContainer {
    /// Creates a new concentric container with uniform outer `radius` and `padding`.
    pub fn new(id: impl Into<ElementId>, radius: f32, padding: f32) -> Self {
        Self {
            id: id.into(),
            outer_radii: CornerRadii::all(radius.max(0.0)),
            smoothing: CornerSmoothing::APPLE_CONTINUOUS,
            padding: InsetEdges::all(padding.max(0.0)),
            background: None,
            border_width: 0.0,
            border_color: None,
            clip_children: false,
            children: SmallVec::new(),
            builder: None,
        }
    }

    /// Creates a concentric container inheriting and insetting from a parent [`ConcentricContext`].
    pub fn nested(
        id: impl Into<ElementId>,
        parent: &ConcentricContext,
        padding: impl Into<InsetEdges>,
    ) -> Self {
        Self {
            id: id.into(),
            outer_radii: parent.radii,
            smoothing: parent.smoothing,
            padding: padding.into(),
            background: None,
            border_width: 0.0,
            border_color: None,
            clip_children: false,
            children: SmallVec::new(),
            builder: None,
        }
    }

    pub fn corners(mut self, radii: CornerRadii) -> Self {
        self.outer_radii = radii;
        self
    }

    pub fn smoothing(mut self, smoothing: f32) -> Self {
        self.smoothing = CornerSmoothing::clamp(smoothing);
        self
    }

    pub fn padding_edges(mut self, padding: impl Into<InsetEdges>) -> Self {
        self.padding = padding.into();
        self
    }

    pub fn background(mut self, color: Hsla) -> Self {
        self.background = Some(color);
        self
    }

    pub fn hairline_border(mut self, width: f32, color: Hsla) -> Self {
        self.border_width = width.max(0.0);
        self.border_color = Some(color);
        self
    }

    pub fn clip_children(mut self, clip: bool) -> Self {
        self.clip_children = clip;
        self
    }

    /// Computes the inner [`ConcentricContext`] after subtracting `self.padding`.
    pub fn inner_concentric(&self) -> ConcentricContext {
        ConcentricContext::new(self.outer_radii, self.smoothing).inset(self.padding)
    }

    /// Builds child content directly from the computed inner [`ConcentricContext`].
    pub fn child_with_concentric(
        mut self,
        f: impl FnOnce(ConcentricContext) -> AnyElement + 'static,
    ) -> Self {
        self.builder = Some(Box::new(f));
        self
    }
}

impl ParentElement for ConcentricContainer {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ConcentricContainer {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let inner = self.inner_concentric();
        let mut container = div()
            .id(self.id)
            .flex()
            .flex_col()
            .pt(px(self.padding.top))
            .pr(px(self.padding.right))
            .pb(px(self.padding.bottom))
            .pl(px(self.padding.left))
            .continuous_corners(self.outer_radii, self.smoothing);

        if let Some(bg) = self.background {
            container = container.bg(bg);
        }
        if self.border_width > 0.0
            && let Some(bc) = self.border_color
        {
            container = container.border(px(self.border_width)).border_color(bc);
        }
        if self.clip_children {
            container = container.overflow_hidden().clip_corners();
        }
        container = container.children(self.children);
        if let Some(builder) = self.builder {
            container = container.child(builder(inner));
        }
        container
    }
}

/// Clean continuous-corner card using tonal separation, spacing, and typography instead of
/// unnecessary shadows, decorative borders, or glass overlays.
#[derive(IntoElement)]
pub struct ContinuousCard {
    id: ElementId,
    title: Option<SharedString>,
    subtitle: Option<SharedString>,
    radii: CornerRadii,
    smoothing: f32,
    padding: InsetEdges,
    gap_px: f32,
    background: Option<Hsla>,
    border_color: Option<Hsla>,
    title_color: Option<Hsla>,
    subtitle_color: Option<Hsla>,
    clip_children: bool,
    palette: SurfacePalette,
    children: SmallVec<[AnyElement; 4]>,
}

impl ContinuousCard {
    pub fn new(id: impl Into<ElementId>, palette: SurfacePalette) -> Self {
        Self {
            id: id.into(),
            title: None,
            subtitle: None,
            radii: CornerRadii::all(24.0),
            smoothing: CornerSmoothing::APPLE_CONTINUOUS,
            padding: InsetEdges::all(20.0),
            gap_px: 12.0,
            background: None,
            border_color: None,
            title_color: None,
            subtitle_color: None,
            clip_children: true,
            palette,
            children: SmallVec::new(),
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radii = CornerRadii::all(radius.max(0.0));
        self
    }

    pub fn corners(mut self, radii: CornerRadii) -> Self {
        self.radii = radii;
        self
    }

    pub fn smoothing(mut self, smoothing: f32) -> Self {
        self.smoothing = CornerSmoothing::clamp(smoothing);
        self
    }

    pub fn concentric(mut self, ctx: &ConcentricContext) -> Self {
        self.radii = ctx.radii;
        self.smoothing = ctx.smoothing;
        self
    }

    pub fn padding(mut self, padding: impl Into<InsetEdges>) -> Self {
        self.padding = padding.into();
        self
    }

    pub fn gap(mut self, gap_px: f32) -> Self {
        self.gap_px = gap_px.max(0.0);
        self
    }

    pub fn background(mut self, bg: Hsla) -> Self {
        self.background = Some(bg);
        self
    }

    pub fn hairline_border(mut self, color: Hsla) -> Self {
        self.border_color = Some(color);
        self
    }

    pub fn title_color(mut self, color: Hsla) -> Self {
        self.title_color = Some(color);
        self
    }

    pub fn subtitle_color(mut self, color: Hsla) -> Self {
        self.subtitle_color = Some(color);
        self
    }

    pub fn clip_children(mut self, clip: bool) -> Self {
        self.clip_children = clip;
        self
    }

    /// Returns the concentric child context for nested controls or media inside this card.
    pub fn inner_concentric(&self) -> ConcentricContext {
        ConcentricContext::new(self.radii, self.smoothing).inset(self.padding)
    }

    /// Returns the declarative [`GeometryShape`] representing this card's outer contour.
    pub fn shape(&self) -> GeometryShape {
        GeometryShape::continuous_corners(self.radii, self.smoothing)
    }
}

impl ParentElement for ContinuousCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ContinuousCard {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let bg = self.background.unwrap_or(self.palette.grouped_surface_bg);
        let title_col = self.title_color.unwrap_or(self.palette.text_primary);
        let subtitle_col = self.subtitle_color.unwrap_or(self.palette.text_secondary);
        let mut card = div()
            .id(self.id)
            .flex()
            .flex_col()
            .gap(px(self.gap_px))
            .pt(px(self.padding.top))
            .pr(px(self.padding.right))
            .pb(px(self.padding.bottom))
            .pl(px(self.padding.left))
            .bg(bg)
            .font_family(default_cjk_font_family())
            .continuous_corners(self.radii, self.smoothing);

        if let Some(bc) = self.border_color {
            card = card.border(px(1.0)).border_color(bc);
        }
        if self.clip_children {
            card = card.overflow_hidden().clip_corners();
        }

        if self.title.is_some() || self.subtitle.is_some() {
            let mut header = div().flex().flex_col().gap(px(2.0));
            if let Some(title) = self.title {
                header = header.child(
                    div()
                        .text_size(px(16.0))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(title_col)
                        .child(title),
                );
            }
            if let Some(sub) = self.subtitle {
                header = header.child(
                    div()
                        .text_size(px(13.0))
                        .font_weight(gpui::FontWeight::NORMAL)
                        .text_color(subtitle_col)
                        .child(sub),
                );
            }
            card = card.child(header);
        }

        card.children(self.children)
    }
}

/// Top navigation header using clean shape, spacing, typography, and an optional hairline divider.
#[derive(IntoElement)]
pub struct NavigationHeader {
    id: ElementId,
    title: SharedString,
    subtitle: Option<SharedString>,
    leading: Option<AnyElement>,
    trailing: SmallVec<[AnyElement; 3]>,
    padding: InsetEdges,
    min_height: Option<f32>,
    centered_title: bool,
    show_divider: bool,
    background: Option<Hsla>,
    border_color: Option<Hsla>,
    text_color: Option<Hsla>,
    palette: SurfacePalette,
}

impl NavigationHeader {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        palette: SurfacePalette,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            leading: None,
            trailing: SmallVec::new(),
            padding: InsetEdges::xy(20.0, 11.0),
            min_height: Some(54.0),
            centered_title: false,
            show_divider: true,
            background: None,
            border_color: None,
            text_color: None,
            palette,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn centered_title(mut self, centered: bool) -> Self {
        self.centered_title = centered;
        self
    }

    pub fn show_divider(mut self, show: bool) -> Self {
        self.show_divider = show;
        self
    }

    pub fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading = Some(element.into_any_element());
        self
    }

    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing.push(element.into_any_element());
        self
    }

    pub fn padding(mut self, padding: impl Into<InsetEdges>) -> Self {
        self.padding = padding.into();
        self
    }

    pub fn height(mut self, height_px: f32) -> Self {
        self.min_height = Some(height_px.max(36.0));
        self
    }

    pub fn background(mut self, color: Hsla) -> Self {
        self.background = Some(color);
        self
    }

    pub fn border_color(mut self, color: Hsla) -> Self {
        self.border_color = Some(color);
        self
    }

    pub fn text_color(mut self, color: Hsla) -> Self {
        self.text_color = Some(color);
        self
    }
}

impl RenderOnce for NavigationHeader {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let bg = self.background.unwrap_or(self.palette.nav_bar_bg);
        let border = self.border_color.unwrap_or(self.palette.divider);
        let title_col = self.text_color.unwrap_or(self.palette.text_primary);
        let mut root = div()
            .id(self.id)
            .w_full()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .pt(px(self.padding.top))
            .pr(px(self.padding.right))
            .pb(px(self.padding.bottom))
            .pl(px(self.padding.left))
            .bg(bg)
            .font_family(default_cjk_font_family());

        if self.show_divider {
            root = root.border_b(px(1.0)).border_color(border);
        }

        if let Some(h) = self.min_height {
            root = root.min_h(px(h));
        }

        let mut title_stack = div()
            .flex()
            .flex_col()
            .gap(px(1.0))
            .child(
                div()
                    .text_size(px(17.0))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(title_col)
                    .child(self.title),
            )
            .when_some(self.subtitle, |this, sub| {
                this.child(
                    div()
                        .text_size(px(12.0))
                        .text_color(self.palette.text_secondary)
                        .child(sub),
                )
            });

        if self.centered_title {
            title_stack = title_stack.items_center();
            return root
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_start()
                        .children(self.leading),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .px(px(8.0))
                        .child(title_stack),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_end()
                        .gap(px(8.0))
                        .children(self.trailing),
                );
        }

        root.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(12.0))
                .children(self.leading)
                .child(title_stack),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .children(self.trailing),
        )
    }
}

/// Responsive vertical scroll container with optional centered content width constraint,
/// padding, gap, and continuous corner clipping.
#[derive(IntoElement)]
pub struct ScrollContainer {
    id: ElementId,
    handle: Option<ScrollHandle>,
    padding: InsetEdges,
    gap_px: f32,
    max_content_width: Option<f32>,
    background: Option<Hsla>,
    radii: CornerRadii,
    smoothing: f32,
    clip_children: bool,
    children: SmallVec<[AnyElement; 8]>,
}

impl ScrollContainer {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            handle: None,
            padding: InsetEdges::xy(20.0, 24.0),
            gap_px: 24.0,
            max_content_width: None,
            background: None,
            radii: CornerRadii::zero(),
            smoothing: CornerSmoothing::APPLE_CONTINUOUS,
            clip_children: false,
            children: SmallVec::new(),
        }
    }

    pub fn scroll_handle(mut self, handle: ScrollHandle) -> Self {
        self.handle = Some(handle);
        self
    }

    pub fn padding(mut self, padding: impl Into<InsetEdges>) -> Self {
        self.padding = padding.into();
        self
    }

    pub fn gap(mut self, gap_px: f32) -> Self {
        self.gap_px = gap_px.max(0.0);
        self
    }

    /// Constrains and centers inner content up to `max_px` when the window is wide,
    /// while shrinking fluidly on narrow windows.
    pub fn max_content_width(mut self, max_px: f32) -> Self {
        self.max_content_width = Some(max_px.max(120.0));
        self
    }

    pub fn background(mut self, color: Hsla) -> Self {
        self.background = Some(color);
        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radii = CornerRadii::all(radius.max(0.0));
        self
    }

    pub fn smoothing(mut self, smoothing: f32) -> Self {
        self.smoothing = CornerSmoothing::clamp(smoothing);
        self
    }

    pub fn clip_children(mut self, clip: bool) -> Self {
        self.clip_children = clip;
        self
    }
}

impl ParentElement for ScrollContainer {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ScrollContainer {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut scroller = div()
            .id(self.id)
            .w_full()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .font_family(default_cjk_font_family())
            .continuous_corners(self.radii, self.smoothing);

        if let Some(h) = self.handle {
            scroller = scroller.track_scroll(&h);
        }
        if let Some(bg) = self.background {
            scroller = scroller.bg(bg);
        }
        if self.clip_children {
            scroller = scroller.clip_corners();
        }

        let mut inner = div()
            .w_full()
            .mx_auto()
            .pt(px(self.padding.top))
            .pr(px(self.padding.right))
            .pb(px(self.padding.bottom))
            .pl(px(self.padding.left))
            .flex()
            .flex_col()
            .gap(px(self.gap_px))
            .children(self.children);

        if let Some(max_w) = self.max_content_width {
            inner = inner.max_w(px(max_w));
        }

        scroller.child(inner)
    }
}

trait DivWhenSome {
    fn when_some<T>(self, option: Option<T>, f: impl FnOnce(Self, T) -> Self) -> Self
    where
        Self: Sized;
}

impl<E> DivWhenSome for E {
    fn when_some<T>(self, option: Option<T>, f: impl FnOnce(Self, T) -> Self) -> Self {
        match option {
            Some(v) => f(self, v),
            None => self,
        }
    }
}
