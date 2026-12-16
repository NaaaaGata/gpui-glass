use std::rc::Rc;

use gpui::{
    AnyElement, App, CursorStyle, ElementId, Entity, Focusable, FontWeight, Hsla,
    InteractiveElement, IntoElement, KeyDownEvent, MouseButton, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use liquid_glass_geometry::{CornerRadii, CornerSmoothing, InsetEdges, StyledGeometryExt};

use super::grouped_list::FormLayout;
use super::text_input::{InputFocusStyle, TextInput, TextInputState};
use crate::icons::{GlassIcon, icon_element};
use crate::theme::{
    SurfacePalette, default_cjk_font_family, focus_ring_overlay, resolve_ui_environment,
};

/// Outer container geometry for standalone floating input fields.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StandaloneInputShape {
    /// Full pill capsule (`radius = height / 2`) with smooth continuous corners.
    Capsule,
    /// Fixed continuous rounded rectangle corner radius in logical pixels.
    ContinuousRounded(f32),
}

impl Default for StandaloneInputShape {
    fn default() -> Self {
        Self::Capsule
    }
}

/// Visual layout mode for [`SecureInput`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SecureInputStyle {
    /// Placed flat inside a [`FormSection`](crate::FormSection) without an inner box.
    #[default]
    Grouped,
    /// Rendered directly on the canvas inside its own capsule or continuous rounded pill.
    Standalone,
}

fn resolve_shape_radii(shape: StandaloneInputShape, height: f32) -> CornerRadii {
    match shape {
        StandaloneInputShape::Capsule => CornerRadii::all((height * 0.5).max(16.0)),
        StandaloneInputShape::ContinuousRounded(r) => CornerRadii::all(r.max(0.0)),
    }
}

fn default_smoothing_for_shape(shape: StandaloneInputShape) -> f32 {
    match shape {
        StandaloneInputShape::Capsule => 0.0,
        StandaloneInputShape::ContinuousRounded(_) => CornerSmoothing::APPLE_CONTINUOUS,
    }
}

fn render_input_error(msg: SharedString, palette: SurfacePalette) -> impl IntoElement {
    div()
        .px(px(6.0))
        .text_size(px(12.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(palette.red)
        .font_family(default_cjk_font_family())
        .child(format!("⚠ {msg}"))
}

/// Borderless inline input row intended to live directly inside a grouped
/// [`FormSection`](crate::FormSection) or [`InsetGroupedList`](crate::InsetGroupedList).
///
/// Renders zero inner background box, zero inner border, and zero decorative mobile
/// focus underline—relying on spacing, alignment, and typography to form hierarchy.
#[derive(IntoElement)]
pub struct GroupedInlineInput {
    id: ElementId,
    label: SharedString,
    state: Entity<TextInputState>,
    placeholder: SharedString,
    layout: FormLayout,
    label_width: f32,
    focus_style: InputFocusStyle,
    padding: Option<InsetEdges>,
    font_size: f32,
    label_color: Option<Hsla>,
    text_color: Option<Hsla>,
    placeholder_color: Option<Hsla>,
    focus_color: Option<Hsla>,
    error: Option<SharedString>,
    disabled: bool,
    palette: SurfacePalette,
}

impl GroupedInlineInput {
    /// Creates a new borderless grouped input row with `label` and `state`.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: Entity<TextInputState>,
        palette: SurfacePalette,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            state,
            placeholder: "".into(),
            layout: FormLayout::Horizontal,
            label_width: 112.0,
            focus_style: InputFocusStyle::Adaptive,
            padding: None,
            font_size: 15.0,
            label_color: None,
            text_color: None,
            placeholder_color: None,
            focus_color: None,
            error: None,
            disabled: false,
            palette,
        }
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn layout(mut self, layout: FormLayout) -> Self {
        self.layout = layout;
        self
    }

    pub fn label_width(mut self, width_px: f32) -> Self {
        self.label_width = width_px.max(48.0);
        self
    }

    pub fn focus_style(mut self, style: InputFocusStyle) -> Self {
        self.focus_style = style;
        self
    }

    pub fn padding(mut self, edges: InsetEdges) -> Self {
        self.padding = Some(edges);
        self
    }

    pub fn font_size(mut self, size_px: f32) -> Self {
        self.font_size = size_px.max(11.0);
        self
    }

    pub fn label_color(mut self, color: Hsla) -> Self {
        self.label_color = Some(color);
        self
    }

    pub fn text_color(mut self, color: Hsla) -> Self {
        self.text_color = Some(color);
        self
    }

    pub fn placeholder_color(mut self, color: Hsla) -> Self {
        self.placeholder_color = Some(color);
        self
    }

    pub fn focus_color(mut self, color: Hsla) -> Self {
        self.focus_color = Some(color);
        self
    }

    pub fn error(mut self, error: Option<SharedString>) -> Self {
        self.error = error;
        self
    }

    pub fn error_message(mut self, message: impl Into<SharedString>) -> Self {
        self.error = Some(message.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for GroupedInlineInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let env = resolve_ui_environment(window, cx);
        let min_hit = env.min_hit_target_px();
        let focus_handle = self.state.read(cx).focus_handle(cx);
        let has_error = !self.disabled && self.error.is_some();
        let pad = self.padding.unwrap_or(match self.layout {
            FormLayout::Horizontal => InsetEdges::xy(16.0, 6.0),
            FormLayout::Stacked => InsetEdges::xy(16.0, 9.0),
        });
        let text_col = if self.disabled {
            self.palette.text_tertiary
        } else {
            self.text_color.unwrap_or(self.palette.text_primary)
        };
        let label_col = if self.disabled {
            self.palette.text_tertiary
        } else {
            self.label_color.unwrap_or(match self.layout {
                FormLayout::Horizontal => self.palette.text_primary,
                FormLayout::Stacked => self.palette.text_secondary,
            })
        };

        let mut field = TextInput::borderless((self.id.clone(), "field"), self.state, self.palette)
            .placeholder(self.placeholder)
            .focus_style(self.focus_style)
            .font_size(self.font_size)
            .text_color(text_col)
            .placeholder_color(
                self.placeholder_color
                    .unwrap_or(self.palette.text_tertiary),
            )
            .padding(InsetEdges::new(1.0, 0.0, 1.0, 0.0))
            .disabled(self.disabled);
        if has_error {
            field = field.focus_ring_color(self.palette.red);
        } else if let Some(fc) = self.focus_color {
            field = field.focus_ring_color(fc);
        }

        let mut row = div()
            .id(self.id)
            .w_full()
            .pt(px(pad.top))
            .pr(px(pad.right))
            .pb(px(pad.bottom))
            .pl(px(pad.left))
            .font_family(default_cjk_font_family());

        if self.disabled {
            row = row.cursor(CursorStyle::Arrow);
        } else {
            let fh = focus_handle.clone();
            row = row.cursor(CursorStyle::IBeam).on_mouse_down(
                MouseButton::Left,
                move |_, window, cx| {
                    window.focus(&fh, cx);
                },
            );
        }

        let content_row = match self.layout {
            FormLayout::Horizontal => row
                .min_h(px(40.0_f32.max(min_hit)))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(16.0))
                .child(
                    div()
                        .w(px(self.label_width))
                        .flex_shrink_0()
                        .text_size(px(self.font_size))
                        .font_weight(FontWeight::NORMAL)
                        .text_color(label_col)
                        .child(self.label),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .pl(px(6.0))
                        .ml(px(-6.0))
                        .overflow_hidden()
                        .child(field),
                ),
            FormLayout::Stacked => row
                .min_h(px(min_hit))
                .flex()
                .flex_col()
                .gap(px(3.0))
                .child(
                    div()
                        .text_size(px((self.font_size - 3.0).max(11.5)))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(label_col)
                        .child(self.label),
                )
                .child(
                    div()
                        .w_full()
                        .pl(px(6.0))
                        .ml(px(-6.0))
                        .overflow_hidden()
                        .child(field),
                ),
        };

        if !self.disabled
            && let Some(err) = self.error
            && !err.is_empty()
        {
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .pb(px(4.0))
                .child(content_row)
                .child(div().px(px(10.0)).child(render_input_error(err, self.palette)))
                .into_any_element()
        } else {
            content_row.into_any_element()
        }
    }
}

/// Standalone floating text input where the entire row forms a `Capsule` or smooth
/// `Continuous Rounded Rectangle` directly on the canvas (inspired by Apple's
/// `Name | Network Name` standalone field).
#[derive(IntoElement)]
pub struct StandaloneInput {
    id: ElementId,
    state: Entity<TextInputState>,
    label: Option<SharedString>,
    label_width: Option<f32>,
    placeholder: SharedString,
    shape: StandaloneInputShape,
    smoothing: f32,
    smoothing_override: Option<f32>,
    focus_style: InputFocusStyle,
    padding: InsetEdges,
    background: Option<Hsla>,
    border_color: Option<Hsla>,
    focus_color: Option<Hsla>,
    text_color: Option<Hsla>,
    placeholder_color: Option<Hsla>,
    error: Option<SharedString>,
    height: f32,
    font_size: f32,
    disabled: bool,
    trailing: Option<AnyElement>,
    palette: SurfacePalette,
}

impl StandaloneInput {
    /// Creates a new standalone capsule-shaped input directly on the canvas surface.
    pub fn new(
        id: impl Into<ElementId>,
        state: Entity<TextInputState>,
        palette: SurfacePalette,
    ) -> Self {
        Self {
            id: id.into(),
            state,
            label: None,
            label_width: None,
            placeholder: "".into(),
            shape: StandaloneInputShape::Capsule,
            smoothing: 0.0,
            smoothing_override: None,
            focus_style: InputFocusStyle::Adaptive,
            padding: InsetEdges::xy(18.0, 0.0),
            background: None,
            border_color: None,
            focus_color: None,
            text_color: None,
            placeholder_color: None,
            error: None,
            height: 44.0,
            font_size: 15.0,
            disabled: false,
            trailing: None,
            palette,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn label_width(mut self, width_px: f32) -> Self {
        self.label_width = Some(width_px.max(32.0));
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn shape(mut self, shape: StandaloneInputShape) -> Self {
        self.shape = shape;
        self
    }

    pub fn corner_radius(mut self, radius_px: f32) -> Self {
        self.shape = StandaloneInputShape::ContinuousRounded(radius_px);
        self
    }

    pub fn smoothing(mut self, smoothing: f32) -> Self {
        let s = smoothing.clamp(0.0, 1.0);
        self.smoothing = s;
        self.smoothing_override = Some(s);
        self
    }

    pub fn focus_style(mut self, style: InputFocusStyle) -> Self {
        self.focus_style = style;
        self
    }

    pub fn padding(mut self, edges: InsetEdges) -> Self {
        self.padding = edges;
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

    pub fn focus_color(mut self, color: Hsla) -> Self {
        self.focus_color = Some(color);
        self
    }

    pub fn text_color(mut self, color: Hsla) -> Self {
        self.text_color = Some(color);
        self
    }

    pub fn placeholder_color(mut self, color: Hsla) -> Self {
        self.placeholder_color = Some(color);
        self
    }

    pub fn error(mut self, error: Option<SharedString>) -> Self {
        self.error = error;
        self
    }

    pub fn error_message(mut self, message: impl Into<SharedString>) -> Self {
        self.error = Some(message.into());
        self
    }

    pub fn height(mut self, height_px: f32) -> Self {
        self.height = height_px.max(32.0);
        self
    }

    pub fn font_size(mut self, size_px: f32) -> Self {
        self.font_size = size_px.max(11.0);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }
}

impl RenderOnce for StandaloneInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let env = resolve_ui_environment(window, cx);
        let height = self.height.max(env.min_hit_target_px());
        let focus_handle = self.state.read(cx).focus_handle(cx);
        let is_focused = !self.disabled && focus_handle.is_focused(window);
        let desktop_focus = self.focus_style.resolves_desktop_focus_in_env(env);
        let has_error = !self.disabled && self.error.is_some();
        let radii = resolve_shape_radii(self.shape, height);
        let smoothing = self
            .smoothing_override
            .unwrap_or_else(|| default_smoothing_for_shape(self.shape));

        let bg = self.background.unwrap_or(self.palette.grouped_surface_bg);
        let focus_col = if has_error {
            self.palette.red
        } else {
            self.focus_color.unwrap_or(self.palette.accent)
        };
        let (border_w, border_col) = if has_error {
            (1.5, self.palette.red)
        } else if is_focused && desktop_focus {
            (1.5, focus_col)
        } else {
            (
                1.0,
                self.border_color.unwrap_or(self.palette.hairline_border),
            )
        };

        let mut field = TextInput::borderless((self.id.clone(), "field"), self.state, self.palette)
            .placeholder(self.placeholder)
            .focus_style(self.focus_style)
            .suppress_inline_focus_cue(true)
            .font_size(self.font_size)
            .text_color(if self.disabled {
                self.palette.text_tertiary
            } else {
                self.text_color.unwrap_or(self.palette.text_primary)
            })
            .placeholder_color(
                self.placeholder_color
                    .unwrap_or(self.palette.text_tertiary),
            )
            .padding(InsetEdges::zero())
            .disabled(self.disabled);
        if has_error {
            field = field.focus_ring_color(self.palette.red);
        } else if let Some(fc) = self.focus_color {
            field = field.focus_ring_color(fc);
        }

        let mut root = div()
            .id(self.id)
            .w_full()
            .h(px(height))
            .pt(px(self.padding.top))
            .pr(px(self.padding.right))
            .pb(px(self.padding.bottom))
            .pl(px(self.padding.left))
            .bg(bg)
            .border(px(border_w))
            .border_color(border_col)
            .continuous_corners(radii, smoothing)
            .overflow_hidden()
            .clip_corners()
            .font_family(default_cjk_font_family())
            .flex()
            .flex_row()
            .items_center()
            .gap(px(12.0));

        if self.disabled {
            root = root.cursor(CursorStyle::Arrow);
        } else {
            let fh = focus_handle.clone();
            root = root.cursor(CursorStyle::IBeam).on_mouse_down(
                MouseButton::Left,
                move |_, window, cx| {
                    window.focus(&fh, cx);
                },
            );
        }

        if let Some(lbl) = self.label {
            let mut l = div()
                .flex_shrink_0()
                .text_size(px(self.font_size))
                .font_weight(FontWeight::NORMAL)
                .text_color(if self.disabled {
                    self.palette.text_tertiary
                } else {
                    self.palette.text_primary
                })
                .child(lbl);
            if let Some(w) = self.label_width {
                l = l.w(px(w));
            }
            root = root.child(l);
        }

        root = root.child(div().flex_1().min_w_0().overflow_hidden().child(field));

        if let Some(tr) = self.trailing {
            root = root.child(tr);
        }

        if !self.disabled
            && let Some(err) = self.error
            && !err.is_empty()
        {
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(root)
                .child(render_input_error(err, self.palette))
                .into_any_element()
        } else {
            root.into_any_element()
        }
    }
}

/// Dedicated Apple-style Capsule search input with a leading search glyph,
/// borderless input canvas, and contextual circular clear (`×`) action.
#[derive(IntoElement)]
pub struct SearchField {
    id: ElementId,
    state: Entity<TextInputState>,
    placeholder: SharedString,
    focus_style: InputFocusStyle,
    radii: Option<CornerRadii>,
    smoothing: f32,
    smoothing_override: Option<f32>,
    background: Option<Hsla>,
    border_color: Option<Hsla>,
    focus_color: Option<Hsla>,
    error: Option<SharedString>,
    height: f32,
    font_size: f32,
    disabled: bool,
    on_clear: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
    palette: SurfacePalette,
}

impl SearchField {
    /// Creates an Apple-style capsule [`SearchField`].
    pub fn new(
        id: impl Into<ElementId>,
        state: Entity<TextInputState>,
        palette: SurfacePalette,
    ) -> Self {
        Self {
            id: id.into(),
            state,
            placeholder: "検索".into(),
            focus_style: InputFocusStyle::Adaptive,
            radii: None,
            smoothing: 0.0,
            smoothing_override: None,
            background: None,
            border_color: None,
            focus_color: None,
            error: None,
            height: 38.0,
            font_size: 14.0,
            disabled: false,
            on_clear: None,
            palette,
        }
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn focus_style(mut self, style: InputFocusStyle) -> Self {
        self.focus_style = style;
        self
    }

    pub fn corners(mut self, radii: CornerRadii) -> Self {
        self.radii = Some(radii);
        self
    }

    pub fn smoothing(mut self, smoothing: f32) -> Self {
        let s = smoothing.clamp(0.0, 1.0);
        self.smoothing = s;
        self.smoothing_override = Some(s);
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

    pub fn focus_color(mut self, color: Hsla) -> Self {
        self.focus_color = Some(color);
        self
    }

    pub fn error(mut self, error: Option<SharedString>) -> Self {
        self.error = error;
        self
    }

    pub fn error_message(mut self, message: impl Into<SharedString>) -> Self {
        self.error = Some(message.into());
        self
    }

    pub fn height(mut self, height_px: f32) -> Self {
        self.height = height_px.max(30.0);
        self
    }

    pub fn font_size(mut self, size_px: f32) -> Self {
        self.font_size = size_px.max(11.0);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_clear(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_clear = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SearchField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let env = resolve_ui_environment(window, cx);
        let min_hit = env.min_hit_target_px();
        let height = self.height.max(min_hit);
        let state_read = self.state.read(cx);
        let focus_handle = state_read.focus_handle(cx);
        let has_query = !state_read.value().is_empty();
        let is_focused = !self.disabled && focus_handle.is_focused(window);
        let desktop_focus = self.focus_style.resolves_desktop_focus_in_env(env);
        let has_error = !self.disabled && self.error.is_some();

        let is_capsule = self.radii.is_none();
        let radii = self
            .radii
            .unwrap_or_else(|| CornerRadii::all((height * 0.5).max(15.0)));
        let smoothing = self.smoothing_override.unwrap_or(if is_capsule {
            0.0
        } else {
            CornerSmoothing::APPLE_CONTINUOUS
        });
        let bg = self.background.unwrap_or(self.palette.grouped_surface_bg);
        let focus_col = if has_error {
            self.palette.red
        } else {
            self.focus_color.unwrap_or(self.palette.accent)
        };
        let (border_w, border_col) = if has_error {
            (1.5, self.palette.red)
        } else if is_focused && desktop_focus {
            (1.5, focus_col)
        } else {
            (
                1.0,
                self.border_color.unwrap_or(self.palette.hairline_border),
            )
        };

        let mut field =
            TextInput::borderless((self.id.clone(), "query"), self.state.clone(), self.palette)
                .placeholder(self.placeholder)
                .focus_style(self.focus_style)
                .suppress_inline_focus_cue(true)
                .font_size(self.font_size)
                .padding(InsetEdges::zero())
                .disabled(self.disabled);
        if has_error {
            field = field.focus_ring_color(self.palette.red);
        } else if let Some(fc) = self.focus_color {
            field = field.focus_ring_color(fc);
        }

        let mut root = div()
            .id(self.id.clone())
            .w_full()
            .h(px(height))
            .pl(px(14.0))
            .pr(px(6.0))
            .bg(bg)
            .border(px(border_w))
            .border_color(border_col)
            .continuous_corners(radii, smoothing)
            .overflow_hidden()
            .clip_corners()
            .font_family(default_cjk_font_family())
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.0));

        if self.disabled {
            root = root.cursor(CursorStyle::Arrow);
        } else {
            let fh = focus_handle.clone();
            root = root.cursor(CursorStyle::IBeam).on_mouse_down(
                MouseButton::Left,
                move |_, window, cx| {
                    window.focus(&fh, cx);
                },
            );
        }

        root = root
            .child(icon_element(
                GlassIcon::Search,
                px(15.0),
                if has_error {
                    self.palette.red
                } else if is_focused {
                    focus_col
                } else {
                    self.palette.text_tertiary
                },
            ))
            .child(div().flex_1().min_w_0().overflow_hidden().child(field));

        if has_query && !self.disabled {
            let state_clr = self.state;
            let on_clear = self.on_clear;
            let palette = self.palette;
            let clear_sz = min_hit;
            let clear_btn = div()
                .id((self.id, "clear"))
                .w(px(clear_sz))
                .h(px(clear_sz))
                .rounded_full()
                .cursor(CursorStyle::PointingHand)
                .flex()
                .items_center()
                .justify_center()
                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                    cx.stop_propagation();
                })
                .on_click(move |_, window, cx| {
                    state_clr.update(cx, |s, cx| s.clear(window, cx));
                    if let Some(cb) = &on_clear {
                        cb(window, cx);
                    }
                })
                .child(
                    div()
                        .w(px(20.0))
                        .h(px(20.0))
                        .rounded_full()
                        .bg(palette.secondary_fill)
                        .hover(|s| s.bg(palette.tertiary_fill))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon_element(GlassIcon::Close, px(11.0), palette.text_secondary)),
                );
            root = root.child(clear_btn);
        }

        if !self.disabled
            && let Some(err) = self.error
            && !err.is_empty()
        {
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(root)
                .child(render_input_error(err, self.palette))
                .into_any_element()
        } else {
            root.into_any_element()
        }
    }
}

/// Password / secret entry component supporting both [`SecureInputStyle::Grouped`]
/// (flat borderless row inside [`FormSection`](crate::FormSection)) and
/// [`SecureInputStyle::Standalone`] (floating capsule or continuous rounded pill).
#[derive(IntoElement)]
pub struct SecureInput {
    id: ElementId,
    state: Entity<TextInputState>,
    style: SecureInputStyle,
    label: Option<SharedString>,
    label_width: f32,
    label_width_override: Option<f32>,
    placeholder: SharedString,
    layout: FormLayout,
    shape: StandaloneInputShape,
    smoothing: f32,
    smoothing_override: Option<f32>,
    focus_style: InputFocusStyle,
    revealed: bool,
    reveal_labels: (SharedString, SharedString),
    on_toggle_reveal: Option<Rc<dyn Fn(bool, &mut Window, &mut App)>>,
    padding: Option<InsetEdges>,
    background: Option<Hsla>,
    border_color: Option<Hsla>,
    focus_color: Option<Hsla>,
    error: Option<SharedString>,
    height: f32,
    font_size: f32,
    disabled: bool,
    palette: SurfacePalette,
}

impl SecureInput {
    /// Creates a [`SecureInput`] defaulting to [`SecureInputStyle::Grouped`].
    pub fn new(
        id: impl Into<ElementId>,
        state: Entity<TextInputState>,
        palette: SurfacePalette,
    ) -> Self {
        Self {
            id: id.into(),
            state,
            style: SecureInputStyle::Grouped,
            label: Some("Password".into()),
            label_width: 112.0,
            label_width_override: None,
            placeholder: "".into(),
            layout: FormLayout::Horizontal,
            shape: StandaloneInputShape::ContinuousRounded(16.0),
            smoothing: CornerSmoothing::APPLE_CONTINUOUS,
            smoothing_override: None,
            focus_style: InputFocusStyle::Adaptive,
            revealed: false,
            reveal_labels: ("表示".into(), "隠す".into()),
            on_toggle_reveal: None,
            padding: None,
            background: None,
            border_color: None,
            focus_color: None,
            error: None,
            height: 44.0,
            font_size: 15.0,
            disabled: false,
            palette,
        }
    }

    /// Creates a flat borderless [`SecureInput`] ready to embed directly in a `FormSection`.
    pub fn grouped(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: Entity<TextInputState>,
        palette: SurfacePalette,
    ) -> Self {
        Self::new(id, state, palette)
            .style(SecureInputStyle::Grouped)
            .label(label)
    }

    /// Creates a floating [`SecureInput`] pill directly on the canvas surface.
    pub fn standalone(
        id: impl Into<ElementId>,
        state: Entity<TextInputState>,
        palette: SurfacePalette,
    ) -> Self {
        Self::new(id, state, palette)
            .style(SecureInputStyle::Standalone)
            .shape(StandaloneInputShape::Capsule)
            .placeholder("Password")
    }

    pub fn style(mut self, style: SecureInputStyle) -> Self {
        self.style = style;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn without_label(mut self) -> Self {
        self.label = None;
        self
    }

    pub fn label_width(mut self, width_px: f32) -> Self {
        let w = width_px.max(48.0);
        self.label_width = w;
        self.label_width_override = Some(w);
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn layout(mut self, layout: FormLayout) -> Self {
        self.layout = layout;
        self
    }

    pub fn shape(mut self, shape: StandaloneInputShape) -> Self {
        self.shape = shape;
        self
    }

    pub fn smoothing(mut self, smoothing: f32) -> Self {
        let s = smoothing.clamp(0.0, 1.0);
        self.smoothing = s;
        self.smoothing_override = Some(s);
        self
    }

    pub fn focus_style(mut self, style: InputFocusStyle) -> Self {
        self.focus_style = style;
        self
    }

    /// Controls whether the input displays plain text (`true`) or `•` mask bullets (`false`).
    pub fn revealed(mut self, revealed: bool) -> Self {
        self.revealed = revealed;
        self
    }

    pub fn reveal_labels(
        mut self,
        show_label: impl Into<SharedString>,
        hide_label: impl Into<SharedString>,
    ) -> Self {
        self.reveal_labels = (show_label.into(), hide_label.into());
        self
    }

    /// Registers an optional visibility toggle action on the trailing edge of the row.
    pub fn on_toggle_reveal(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle_reveal = Some(Rc::new(handler));
        self
    }

    pub fn padding(mut self, edges: InsetEdges) -> Self {
        self.padding = Some(edges);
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

    pub fn focus_color(mut self, color: Hsla) -> Self {
        self.focus_color = Some(color);
        self
    }

    pub fn error(mut self, error: Option<SharedString>) -> Self {
        self.error = error;
        self
    }

    pub fn error_message(mut self, message: impl Into<SharedString>) -> Self {
        self.error = Some(message.into());
        self
    }

    pub fn height(mut self, height_px: f32) -> Self {
        self.height = height_px.max(34.0);
        self
    }

    pub fn font_size(mut self, size_px: f32) -> Self {
        self.font_size = size_px.max(11.0);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for SecureInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let env = resolve_ui_environment(window, cx);
        let min_hit = env.min_hit_target_px();
        let focus_handle = self.state.read(cx).focus_handle(cx);
        let is_focused = !self.disabled && focus_handle.is_focused(window);
        let desktop_focus = self.focus_style.resolves_desktop_focus_in_env(env);
        let has_error = !self.disabled && self.error.is_some();
        let accent = if has_error {
            self.palette.red
        } else {
            self.focus_color.unwrap_or(self.palette.accent)
        };

        let suppress_inline = matches!(self.style, SecureInputStyle::Standalone);
        let mut field = TextInput::borderless((self.id.clone(), "field"), self.state, self.palette)
            .placeholder(self.placeholder)
            .secure(!self.revealed)
            .focus_style(self.focus_style)
            .suppress_inline_focus_cue(suppress_inline)
            .font_size(self.font_size)
            .padding(InsetEdges::new(1.0, 0.0, 1.0, 0.0))
            .disabled(self.disabled);
        if has_error {
            field = field.focus_ring_color(self.palette.red);
        } else if let Some(fc) = self.focus_color {
            field = field.focus_ring_color(fc);
        }

        let reveal_control: Option<AnyElement> =
            if let Some(on_toggle) = self.on_toggle_reveal.filter(|_| !self.disabled) {
                let reveal_fh = window
                    .use_keyed_state((self.id.clone(), "reveal-focus"), cx, |_, cx| {
                        cx.focus_handle().tab_stop(true)
                    })
                    .read(cx)
                    .clone();
                let reveal_focused = reveal_fh.is_focused(window) && env.uses_desktop_focus();
                let rev_sz = min_hit;
                let next_revealed = !self.revealed;
                let text = if self.revealed {
                    self.reveal_labels.1
                } else {
                    self.reveal_labels.0
                };
                let key_toggle = on_toggle.clone();
                let mut btn = div()
                    .id((self.id.clone(), "reveal"))
                    .relative()
                    .min_w(px(rev_sz))
                    .min_h(px(rev_sz))
                    .px(px(10.0))
                    .py(px(4.0))
                    .rounded_full()
                    .hover(|s| s.bg(self.palette.grouped_surface_hover))
                    .cursor(CursorStyle::PointingHand)
                    .track_focus(&reveal_fh)
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(12.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(self.palette.accent)
                    .on_key_down(move |ev: &KeyDownEvent, window, cx| {
                        if matches!(ev.keystroke.key.as_str(), "enter" | "space") {
                            key_toggle(next_revealed, window, cx);
                            cx.stop_propagation();
                        }
                    })
                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .on_click(move |_, window, cx| {
                        on_toggle(next_revealed, window, cx);
                    })
                    .child(text);
                if reveal_focused {
                    btn = btn.child(focus_ring_overlay(
                        rev_sz * 0.5,
                        0.0,
                        self.palette.accent,
                    ));
                }
                Some(btn.into_any_element())
            } else {
                None
            };

        match self.style {
            SecureInputStyle::Grouped => {
                let pad = self.padding.unwrap_or(match self.layout {
                    FormLayout::Horizontal => InsetEdges::xy(16.0, 6.0),
                    FormLayout::Stacked => InsetEdges::xy(16.0, 9.0),
                });
                let mut row = div()
                    .id(self.id)
                    .w_full()
                    .pt(px(pad.top))
                    .pr(px(pad.right))
                    .pb(px(pad.bottom))
                    .pl(px(pad.left))
                    .font_family(default_cjk_font_family());

                if self.disabled {
                    row = row.cursor(CursorStyle::Arrow);
                } else {
                    let fh = focus_handle;
                    row = row.cursor(CursorStyle::IBeam).on_mouse_down(
                        MouseButton::Left,
                        move |_, window, cx| {
                            window.focus(&fh, cx);
                        },
                    );
                }

                let grouped_row = match self.layout {
                    FormLayout::Horizontal => {
                        let mut r = row
                            .min_h(px(40.0_f32.max(min_hit)))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(14.0));
                        if let Some(lbl) = self.label {
                            r = r.child(
                                div()
                                    .w(px(self.label_width))
                                    .flex_shrink_0()
                                    .text_size(px(self.font_size))
                                    .font_weight(FontWeight::NORMAL)
                                    .text_color(if self.disabled {
                                        self.palette.text_tertiary
                                    } else {
                                        self.palette.text_primary
                                    })
                                    .child(lbl),
                            );
                        }
                        r = r.child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .pl(px(6.0))
                                .ml(px(-6.0))
                                .overflow_hidden()
                                .child(field),
                        );
                        if let Some(rc) = reveal_control {
                            r = r.child(rc);
                        }
                        r
                    }
                    FormLayout::Stacked => {
                        let mut r = row
                            .min_h(px(min_hit))
                            .flex()
                            .flex_col()
                            .gap(px(3.0));
                        if let Some(lbl) = self.label {
                            r = r.child(
                                div()
                                    .text_size(px((self.font_size - 3.0).max(11.5)))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(if self.disabled {
                                        self.palette.text_tertiary
                                    } else {
                                        self.palette.text_secondary
                                    })
                                    .child(lbl),
                            );
                        }
                        let mut input_line = div()
                            .w_full()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .pl(px(6.0))
                                    .ml(px(-6.0))
                                    .overflow_hidden()
                                    .child(field),
                            );
                        if let Some(rc) = reveal_control {
                            input_line = input_line.child(rc);
                        }
                        r.child(input_line)
                    }
                };

                if !self.disabled
                    && let Some(err) = self.error
                    && !err.is_empty()
                {
                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .pb(px(4.0))
                        .child(grouped_row)
                        .child(div().px(px(10.0)).child(render_input_error(err, self.palette)))
                        .into_any_element()
                } else {
                    grouped_row.into_any_element()
                }
            }
            SecureInputStyle::Standalone => {
                let height = self.height.max(min_hit);
                let radii = resolve_shape_radii(self.shape, height);
                let smoothing = self
                    .smoothing_override
                    .unwrap_or_else(|| default_smoothing_for_shape(self.shape));
                let bg = self.background.unwrap_or(self.palette.grouped_surface_bg);
                let (border_w, border_col) = if has_error {
                    (1.5, self.palette.red)
                } else if is_focused && desktop_focus {
                    (1.5, accent)
                } else {
                    (
                        1.0,
                        self.border_color.unwrap_or(self.palette.hairline_border),
                    )
                };
                let pad = self.padding.unwrap_or(InsetEdges::xy(16.0, 0.0));
                let mut root = div()
                    .id(self.id)
                    .w_full()
                    .h(px(height))
                    .pt(px(pad.top))
                    .pr(px(pad.right))
                    .pb(px(pad.bottom))
                    .pl(px(pad.left))
                    .bg(bg)
                    .border(px(border_w))
                    .border_color(border_col)
                    .continuous_corners(radii, smoothing)
                    .overflow_hidden()
                    .clip_corners()
                    .font_family(default_cjk_font_family())
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(12.0));

                if self.disabled {
                    root = root.cursor(CursorStyle::Arrow);
                } else {
                    let fh = focus_handle;
                    root = root.cursor(CursorStyle::IBeam).on_mouse_down(
                        MouseButton::Left,
                        move |_, window, cx| {
                            window.focus(&fh, cx);
                        },
                    );
                }

                if let Some(lbl) = self.label {
                    let mut l = div()
                        .flex_shrink_0()
                        .text_size(px(self.font_size))
                        .font_weight(FontWeight::NORMAL)
                        .text_color(if self.disabled {
                            self.palette.text_tertiary
                        } else {
                            self.palette.text_primary
                        })
                        .child(lbl);
                    if let Some(w) = self.label_width_override {
                        l = l.w(px(w));
                    }
                    root = root.child(l);
                }
                root = root.child(div().flex_1().min_w_0().overflow_hidden().child(field));
                if let Some(rc) = reveal_control {
                    root = root.child(rc);
                }

                if !self.disabled
                    && let Some(err) = self.error
                    && !err.is_empty()
                {
                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(root)
                        .child(render_input_error(err, self.palette))
                        .into_any_element()
                } else {
                    root.into_any_element()
                }
            }
        }
    }
}

/// Borderless multiline text input intended to sit directly inside a grouped
/// [`FormSection`](crate::FormSection) without extra inner backgrounds or borders.
///
/// Back `state` with `TextInputState::new(cx).multiline(true)` (or `.with_value(cx, ...).multiline(true)`)
/// so wrapping and `Enter` line breaks are enabled.
#[derive(IntoElement)]
pub struct MultilineInput {
    id: ElementId,
    state: Entity<TextInputState>,
    label: Option<SharedString>,
    layout: FormLayout,
    label_width: f32,
    placeholder: SharedString,
    min_height: f32,
    padding: InsetEdges,
    font_size: f32,
    focus_style: InputFocusStyle,
    focus_color: Option<Hsla>,
    text_color: Option<Hsla>,
    placeholder_color: Option<Hsla>,
    error: Option<SharedString>,
    disabled: bool,
    palette: SurfacePalette,
}

impl MultilineInput {
    /// Creates a flat borderless multiline input for grouped sections.
    pub fn new(
        id: impl Into<ElementId>,
        state: Entity<TextInputState>,
        palette: SurfacePalette,
    ) -> Self {
        Self {
            id: id.into(),
            state,
            label: None,
            layout: FormLayout::Stacked,
            label_width: 112.0,
            placeholder: "".into(),
            min_height: 54.0,
            padding: InsetEdges::xy(16.0, 9.0),
            font_size: 14.5,
            focus_style: InputFocusStyle::Adaptive,
            focus_color: None,
            text_color: None,
            placeholder_color: None,
            error: None,
            disabled: false,
            palette,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn layout(mut self, layout: FormLayout) -> Self {
        self.layout = layout;
        self
    }

    pub fn label_width(mut self, width_px: f32) -> Self {
        self.label_width = width_px.max(48.0);
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn min_height(mut self, height_px: f32) -> Self {
        self.min_height = height_px.max(36.0);
        self
    }

    pub fn padding(mut self, edges: InsetEdges) -> Self {
        self.padding = edges;
        self
    }

    pub fn font_size(mut self, size_px: f32) -> Self {
        self.font_size = size_px.max(11.0);
        self
    }

    pub fn focus_style(mut self, style: InputFocusStyle) -> Self {
        self.focus_style = style;
        self
    }

    pub fn focus_color(mut self, color: Hsla) -> Self {
        self.focus_color = Some(color);
        self
    }

    pub fn text_color(mut self, color: Hsla) -> Self {
        self.text_color = Some(color);
        self
    }

    pub fn placeholder_color(mut self, color: Hsla) -> Self {
        self.placeholder_color = Some(color);
        self
    }

    pub fn error(mut self, error: Option<SharedString>) -> Self {
        self.error = error;
        self
    }

    pub fn error_message(mut self, message: impl Into<SharedString>) -> Self {
        self.error = Some(message.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for MultilineInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let env = resolve_ui_environment(window, cx);
        let focus_handle = self.state.read(cx).focus_handle(cx);
        let has_error = !self.disabled && self.error.is_some();
        let min_h = self.min_height.max(env.min_hit_target_px());
        let mut field = TextInput::borderless((self.id.clone(), "area"), self.state, self.palette)
            .placeholder(self.placeholder)
            .focus_style(self.focus_style)
            .font_size(self.font_size)
            .min_height(min_h)
            .padding(InsetEdges::new(1.0, 0.0, 1.0, 0.0))
            .text_color(if self.disabled {
                self.palette.text_tertiary
            } else {
                self.text_color.unwrap_or(self.palette.text_primary)
            })
            .placeholder_color(
                self.placeholder_color
                    .unwrap_or(self.palette.text_tertiary),
            )
            .disabled(self.disabled);
        if has_error {
            field = field.focus_ring_color(self.palette.red);
        } else if let Some(fc) = self.focus_color {
            field = field.focus_ring_color(fc);
        }

        let mut root = div()
            .id(self.id)
            .w_full()
            .min_h(px(min_h))
            .pt(px(self.padding.top))
            .pr(px(self.padding.right))
            .pb(px(self.padding.bottom))
            .pl(px(self.padding.left))
            .font_family(default_cjk_font_family());

        if self.disabled {
            root = root.cursor(CursorStyle::Arrow);
        } else {
            root = root.cursor(CursorStyle::IBeam).on_mouse_down(
                MouseButton::Left,
                move |_, window, cx| {
                    window.focus(&focus_handle, cx);
                },
            );
        }

        let field_wrap = div()
            .w_full()
            .pl(px(6.0))
            .ml(px(-6.0))
            .overflow_hidden()
            .child(field);

        let body = match self.layout {
            FormLayout::Horizontal if self.label.is_some() => {
                let lbl = self.label.unwrap();
                root.flex()
                    .flex_row()
                    .items_start()
                    .gap(px(16.0))
                    .child(
                        div()
                            .w(px(self.label_width))
                            .flex_shrink_0()
                            .pt(px(2.0))
                            .text_size(px(15.0))
                            .font_weight(FontWeight::NORMAL)
                            .text_color(if self.disabled {
                                self.palette.text_tertiary
                            } else {
                                self.palette.text_primary
                            })
                            .child(lbl),
                    )
                    .child(div().flex_1().min_w_0().child(field_wrap))
            }
            _ => {
                let mut col = root.flex().flex_col().gap(px(4.0));
                if let Some(lbl) = self.label {
                    col = col.child(
                        div()
                            .text_size(px((self.font_size - 2.5).max(11.5)))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(if self.disabled {
                                self.palette.text_tertiary
                            } else {
                                self.palette.text_secondary
                            })
                            .child(lbl),
                    );
                }
                col.child(field_wrap)
            }
        };

        if !self.disabled
            && let Some(err) = self.error
            && !err.is_empty()
        {
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .pb(px(4.0))
                .child(body)
                .child(div().px(px(10.0)).child(render_input_error(err, self.palette)))
                .into_any_element()
        } else {
            body.into_any_element()
        }
    }
}
