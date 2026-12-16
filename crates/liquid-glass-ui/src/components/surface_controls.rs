use std::rc::Rc;

use gpui::{
    App, ClickEvent, CursorStyle, ElementId, FocusHandle, Hsla, InteractiveElement, IntoElement,
    KeyDownEvent, MouseButton, ParentElement, RenderOnce, SharedString, StatefulInteractiveElement,
    Styled, Window, div, px,
};
use liquid_glass_geometry::{CornerSmoothing, GeometryShape, InsetEdges, StyledGeometryExt};

use crate::icons::{GlassIcon, icon_element};
use crate::theme::{
    SurfacePalette, default_cjk_font_family, focus_ring_overlay, resolve_ui_environment,
};

/// Visual emphasis variants for pure-geometry [`CapsuleButton`] and [`CircularButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SurfaceButtonVariant {
    #[default]
    Filled,
    Tinted,
    Secondary,
    Plain,
}

/// Standard control height / diameter scale.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SurfaceButtonSize {
    Small,
    #[default]
    Medium,
    Large,
}

struct ControlInteraction {
    hovered: bool,
    pressed: bool,
    focus_handle: FocusHandle,
}

/// Pure-capsule action button (`GeometryShape::Capsule`, `radius = height / 2`) using clean
/// tonal contrast, spacing, and typography without unnecessary glass or shadow effects.
///
/// Supports per-instance overrides for shape, corner radius, padding, colors, and size.
#[derive(IntoElement)]
pub struct CapsuleButton {
    id: ElementId,
    label: SharedString,
    icon: Option<GlassIcon>,
    variant: SurfaceButtonVariant,
    size: SurfaceButtonSize,
    disabled: bool,
    shape_override: Option<GeometryShape>,
    padding_override: Option<InsetEdges>,
    height_override: Option<f32>,
    background_override: Option<Hsla>,
    text_color_override: Option<Hsla>,
    full_width: bool,
    palette: SurfacePalette,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl CapsuleButton {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        palette: SurfacePalette,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            variant: SurfaceButtonVariant::Filled,
            size: SurfaceButtonSize::Medium,
            disabled: false,
            shape_override: None,
            padding_override: None,
            height_override: None,
            background_override: None,
            text_color_override: None,
            full_width: false,
            palette,
            on_click: None,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn icon(mut self, icon: GlassIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn variant(mut self, variant: SurfaceButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: SurfaceButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn shape(mut self, shape: GeometryShape) -> Self {
        self.shape_override = Some(shape);
        self
    }

    pub fn radius(mut self, radius_px: f32) -> Self {
        self.shape_override = Some(GeometryShape::continuous(
            radius_px.max(0.0),
            CornerSmoothing::APPLE_CONTINUOUS,
        ));
        self
    }

    pub fn padding(mut self, padding: impl Into<InsetEdges>) -> Self {
        self.padding_override = Some(padding.into());
        self
    }

    pub fn height(mut self, height_px: f32) -> Self {
        self.height_override = Some(height_px.max(28.0));
        self
    }

    pub fn background(mut self, color: Hsla) -> Self {
        self.background_override = Some(color);
        self
    }

    pub fn text_color(mut self, color: Hsla) -> Self {
        self.text_color_override = Some(color);
        self
    }

    pub fn full_width(mut self, full: bool) -> Self {
        self.full_width = full;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for CapsuleButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state_entity = window.use_keyed_state(
            (self.id.clone(), "capsule-btn"),
            cx,
            |_, cx| ControlInteraction {
                hovered: false,
                pressed: false,
                focus_handle: cx.focus_handle().tab_stop(true),
            },
        );
        let (hovered, pressed, focus_handle) = {
            let s = state_entity.read(cx);
            (s.hovered, s.pressed, s.focus_handle.clone())
        };
        let env = resolve_ui_environment(window, cx);
        let is_focused = !self.disabled && focus_handle.is_focused(window) && env.uses_desktop_focus();

        let (def_h, px_h, font_sz, icon_sz) = match self.size {
            SurfaceButtonSize::Small => (32.0, 14.0, px(13.0), px(13.5)),
            SurfaceButtonSize::Medium => (38.0, 18.0, px(14.5), px(15.0)),
            SurfaceButtonSize::Large => (48.0, 22.0, px(15.5), px(16.5)),
        };
        let min_h = env.min_hit_target_px();
        let height_f = self.height_override.unwrap_or(def_h).max(min_h);
        let height = px(height_f);
        let pad = self
            .padding_override
            .unwrap_or_else(|| InsetEdges::xy(px_h, 0.0));

        let (mut bg, mut fg) = match self.variant {
            SurfaceButtonVariant::Filled => (self.palette.accent, self.palette.on_accent),
            SurfaceButtonVariant::Tinted => (self.palette.accent_tint, self.palette.accent),
            SurfaceButtonVariant::Secondary => {
                (self.palette.secondary_fill, self.palette.text_primary)
            }
            SurfaceButtonVariant::Plain => (Hsla::transparent_black(), self.palette.accent),
        };
        if let Some(bg_ov) = self.background_override {
            bg = bg_ov;
        }
        if let Some(fg_ov) = self.text_color_override {
            fg = fg_ov;
        }

        if self.disabled {
            bg.a *= 0.42;
            fg.a *= 0.42;
        } else if pressed {
            bg.a = (bg.a + 0.10).min(1.0);
            if self.variant == SurfaceButtonVariant::Filled || self.background_override.is_some() {
                bg.l = (bg.l - 0.06).max(0.05);
            } else {
                bg = self.palette.tertiary_fill;
            }
        } else if hovered {
            if self.variant == SurfaceButtonVariant::Plain && self.background_override.is_none() {
                bg = self.palette.accent_tint;
            } else if self.variant == SurfaceButtonVariant::Filled
                || self.background_override.is_some()
            {
                bg.l = (bg.l + 0.04).min(0.95);
            } else {
                bg = self.palette.tertiary_fill;
            }
        }

        let label_weight = match self.variant {
            SurfaceButtonVariant::Filled => gpui::FontWeight::SEMIBOLD,
            SurfaceButtonVariant::Tinted | SurfaceButtonVariant::Secondary => {
                gpui::FontWeight::MEDIUM
            }
            SurfaceButtonVariant::Plain => gpui::FontWeight::NORMAL,
        };
        let on_click = self.on_click;
        let shape = self.shape_override.unwrap_or_else(GeometryShape::capsule);
        let (ring_r, ring_smoothing) = match shape {
            GeometryShape::ContinuousRoundedRect { radii, smoothing } => {
                (radii.top_left, smoothing)
            }
            GeometryShape::Squircle { radii } => (radii.top_left, CornerSmoothing::SQUIRCLE),
            _ => (height_f * 0.5, 0.0),
        };

        let mut btn = div()
            .id(self.id)
            .relative()
            .h(height)
            .pt(px(pad.top))
            .pr(px(pad.right))
            .pb(px(pad.bottom))
            .pl(px(pad.left))
            .bg(bg)
            .font_family(default_cjk_font_family())
            .geometry_shape(shape)
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .gap(px(6.0))
            .cursor(if self.disabled {
                CursorStyle::Arrow
            } else {
                CursorStyle::PointingHand
            });

        if !self.disabled {
            btn = btn.track_focus(&focus_handle);
            let hover_setter = state_entity.clone();
            let down_setter = state_entity.clone();
            let up_setter = state_entity;
            btn = btn
                .on_hover(move |hovered, _, cx| {
                    hover_setter.update(cx, |s, _| s.hovered = *hovered);
                })
                .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                    down_setter.update(cx, |s, _| s.pressed = true);
                })
                .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                    up_setter.update(cx, |s, _| s.pressed = false);
                });
        }

        if self.full_width {
            btn = btn.w_full();
        }
        if let Some(icon) = self.icon {
            btn = btn.child(icon_element(icon, icon_sz, fg));
        }

        btn = btn.child(
            div()
                .text_size(font_sz)
                .font_weight(label_weight)
                .text_color(fg)
                .child(self.label),
        );

        if is_focused {
            btn = btn.child(focus_ring_overlay(ring_r, ring_smoothing, self.palette.accent));
        }

        if !self.disabled
            && let Some(cb) = on_click
        {
            let key_cb = cb.clone();
            btn = btn
                .on_key_down(move |ev: &KeyDownEvent, window, cx| {
                    if matches!(ev.keystroke.key.as_str(), "enter" | "space") {
                        key_cb(&ClickEvent::default(), window, cx);
                        cx.stop_propagation();
                    }
                })
                .on_click(move |ev, window, cx| {
                    (cb)(ev, window, cx);
                });
        }

        btn
    }
}

/// Exact circle icon button (`GeometryShape::Circle`, `width == height`), with optional
/// custom shape/diameter/color overrides and disabled state.
#[derive(IntoElement)]
pub struct CircularButton {
    id: ElementId,
    icon: GlassIcon,
    variant: SurfaceButtonVariant,
    size: SurfaceButtonSize,
    disabled: bool,
    diameter_override: Option<f32>,
    shape_override: Option<GeometryShape>,
    background_override: Option<Hsla>,
    icon_color_override: Option<Hsla>,
    palette: SurfacePalette,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl CircularButton {
    pub fn new(id: impl Into<ElementId>, icon: GlassIcon, palette: SurfacePalette) -> Self {
        Self {
            id: id.into(),
            icon,
            variant: SurfaceButtonVariant::Secondary,
            size: SurfaceButtonSize::Medium,
            disabled: false,
            diameter_override: None,
            shape_override: None,
            background_override: None,
            icon_color_override: None,
            palette,
            on_click: None,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn variant(mut self, variant: SurfaceButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: SurfaceButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn diameter(mut self, diameter_px: f32) -> Self {
        self.diameter_override = Some(diameter_px.max(28.0));
        self
    }

    pub fn shape(mut self, shape: GeometryShape) -> Self {
        self.shape_override = Some(shape);
        self
    }

    pub fn background(mut self, color: Hsla) -> Self {
        self.background_override = Some(color);
        self
    }

    pub fn icon_color(mut self, color: Hsla) -> Self {
        self.icon_color_override = Some(color);
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for CircularButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state_entity = window.use_keyed_state(
            (self.id.clone(), "circle-btn"),
            cx,
            |_, cx| ControlInteraction {
                hovered: false,
                pressed: false,
                focus_handle: cx.focus_handle().tab_stop(true),
            },
        );
        let (hovered, pressed, focus_handle) = {
            let s = state_entity.read(cx);
            (s.hovered, s.pressed, s.focus_handle.clone())
        };
        let env = resolve_ui_environment(window, cx);
        let is_focused = !self.disabled && focus_handle.is_focused(window) && env.uses_desktop_focus();

        let (def_d, icon_sz) = match self.size {
            SurfaceButtonSize::Small => (32.0, px(14.5)),
            SurfaceButtonSize::Medium => (36.0, px(16.0)),
            SurfaceButtonSize::Large => (44.0, px(19.0)),
        };
        let min_d = env.min_hit_target_px();
        let d = self.diameter_override.unwrap_or(def_d).max(min_d);
        let icon_sz = if self.diameter_override.is_some() {
            px((d * 0.44).max(11.0))
        } else {
            icon_sz
        };

        let (mut bg, mut fg) = match self.variant {
            SurfaceButtonVariant::Filled => (self.palette.accent, self.palette.on_accent),
            SurfaceButtonVariant::Tinted => (self.palette.accent_tint, self.palette.accent),
            SurfaceButtonVariant::Secondary => {
                (self.palette.secondary_fill, self.palette.text_primary)
            }
            SurfaceButtonVariant::Plain => (Hsla::transparent_black(), self.palette.text_primary),
        };
        if let Some(bg_ov) = self.background_override {
            bg = bg_ov;
        }
        if let Some(fg_ov) = self.icon_color_override {
            fg = fg_ov;
        }

        if self.disabled {
            bg.a *= 0.42;
            fg.a *= 0.42;
        } else if pressed {
            bg.a = (bg.a + 0.10).min(1.0);
            if self.variant == SurfaceButtonVariant::Filled || self.background_override.is_some() {
                bg.l = (bg.l - 0.06).max(0.05);
            } else {
                bg = self.palette.tertiary_fill;
            }
        } else if hovered {
            if self.variant == SurfaceButtonVariant::Plain && self.background_override.is_none() {
                bg = self.palette.secondary_fill;
            } else if self.variant == SurfaceButtonVariant::Filled
                || self.background_override.is_some()
            {
                bg.l = (bg.l + 0.04).min(0.95);
            } else {
                bg = self.palette.tertiary_fill;
            }
        }

        let on_click = self.on_click;
        let shape = self.shape_override.unwrap_or_else(GeometryShape::circle);
        let (ring_r, ring_smoothing) = match shape {
            GeometryShape::ContinuousRoundedRect { radii, smoothing } => {
                (radii.top_left, smoothing)
            }
            GeometryShape::Squircle { radii } => (radii.top_left, CornerSmoothing::SQUIRCLE),
            _ => (d * 0.5, 0.0),
        };

        let mut btn = div()
            .id(self.id)
            .relative()
            .w(px(d))
            .h(px(d))
            .bg(bg)
            .geometry_shape(shape)
            .flex()
            .items_center()
            .justify_center()
            .cursor(if self.disabled {
                CursorStyle::Arrow
            } else {
                CursorStyle::PointingHand
            })
            .child(icon_element(self.icon, icon_sz, fg));

        if is_focused {
            btn = btn.child(focus_ring_overlay(ring_r, ring_smoothing, self.palette.accent));
        }

        if !self.disabled {
            btn = btn.track_focus(&focus_handle);
            let hover_setter = state_entity.clone();
            let down_setter = state_entity.clone();
            let up_setter = state_entity;
            btn = btn
                .on_hover(move |hovered, _, cx| {
                    hover_setter.update(cx, |s, _| s.hovered = *hovered);
                })
                .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                    down_setter.update(cx, |s, _| s.pressed = true);
                })
                .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                    up_setter.update(cx, |s, _| s.pressed = false);
                });
        }

        if !self.disabled
            && let Some(cb) = on_click
        {
            let key_cb = cb.clone();
            btn = btn
                .on_key_down(move |ev: &KeyDownEvent, window, cx| {
                    if matches!(ev.keystroke.key.as_str(), "enter" | "space") {
                        key_cb(&ClickEvent::default(), window, cx);
                        cx.stop_propagation();
                    }
                })
                .on_click(move |ev, window, cx| {
                    (cb)(ev, window, cx);
                });
        }

        btn
    }
}

/// Geometry variant for [`Avatar`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AvatarShape {
    #[default]
    Circle,
    Squircle,
}

/// Optional status indicator dot on an [`Avatar`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AvatarStatus {
    Online,
    Away,
    Offline,
}

/// Reusable identity avatar rendered with GPU-clipped continuous geometry (`Circle` or
/// `Squircle`), concentric outer border ring, and crisp status indicator.
#[derive(IntoElement)]
pub struct Avatar {
    id: ElementId,
    initials: SharedString,
    size_px: f32,
    shape: AvatarShape,
    radius_override: Option<f32>,
    smoothing_override: Option<f32>,
    fill: Option<Hsla>,
    text_color: Option<Hsla>,
    ring_color: Option<Hsla>,
    status: Option<AvatarStatus>,
    palette: SurfacePalette,
}

impl Avatar {
    pub fn new(
        id: impl Into<ElementId>,
        initials: impl Into<SharedString>,
        palette: SurfacePalette,
    ) -> Self {
        Self {
            id: id.into(),
            initials: initials.into(),
            size_px: 44.0,
            shape: AvatarShape::Circle,
            radius_override: None,
            smoothing_override: None,
            fill: None,
            text_color: None,
            ring_color: None,
            status: None,
            palette,
        }
    }

    pub fn size_px(mut self, size: f32) -> Self {
        self.size_px = size.max(20.0);
        self
    }

    pub fn shape(mut self, shape: AvatarShape) -> Self {
        self.shape = shape;
        self
    }

    pub fn radius(mut self, radius_px: f32) -> Self {
        self.radius_override = Some(radius_px.max(0.0));
        self
    }

    pub fn smoothing(mut self, smoothing: f32) -> Self {
        self.smoothing_override = Some(CornerSmoothing::clamp(smoothing));
        self
    }

    pub fn fill(mut self, fill: Hsla) -> Self {
        self.fill = Some(fill);
        self
    }

    pub fn text_color(mut self, color: Hsla) -> Self {
        self.text_color = Some(color);
        self
    }

    pub fn ring(mut self, color: Hsla) -> Self {
        self.ring_color = Some(color);
        self
    }

    pub fn status(mut self, status: AvatarStatus) -> Self {
        self.status = Some(status);
        self
    }
}

impl RenderOnce for Avatar {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let s = self.size_px;
        let (fill, default_text_col) = if let Some(custom_fill) = self.fill {
            let auto_fg = SurfacePalette::contrasting_foreground_over(
                custom_fill,
                self.palette.grouped_surface_bg,
            );
            (custom_fill, auto_fg)
        } else {
            (self.palette.accent_tint, self.palette.accent)
        };
        let text_col = self.text_color.unwrap_or(default_text_col);
        let font_sz = (s * 0.34).clamp(11.0, 30.0);
        let squircle_r = self.radius_override.unwrap_or(s * 0.28);
        let squircle_s = self.smoothing_override.unwrap_or(CornerSmoothing::SQUIRCLE);
        let inner_shape = match self.shape {
            AvatarShape::Circle if self.radius_override.is_none() => GeometryShape::circle(),
            AvatarShape::Circle | AvatarShape::Squircle => {
                GeometryShape::continuous(squircle_r, squircle_s)
            }
        };

        let avatar_body = div()
            .id((self.id.clone(), "avatar-body"))
            .w(px(s))
            .h(px(s))
            .bg(fill)
            .font_family(default_cjk_font_family())
            .geometry_shape(inner_shape)
            .overflow_hidden()
            .clip_corners()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .text_size(px(font_sz))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(text_col)
                    .child(self.initials),
            );

        let wrapped = if let Some(ring) = self.ring_color {
            let pad = 2.5;
            let stroke = 1.5;
            let outer_s = s + (pad + stroke) * 2.0;
            let outer_shape = match self.shape {
                AvatarShape::Circle if self.radius_override.is_none() => GeometryShape::circle(),
                AvatarShape::Circle | AvatarShape::Squircle => {
                    GeometryShape::continuous(squircle_r + pad + stroke, squircle_s)
                }
            };
            div()
                .id(self.id)
                .w(px(outer_s))
                .h(px(outer_s))
                .p(px(pad))
                .border(px(stroke))
                .border_color(ring)
                .geometry_shape(outer_shape)
                .flex()
                .items_center()
                .justify_center()
                .relative()
                .child(avatar_body)
        } else {
            div()
                .id(self.id)
                .w(px(s))
                .h(px(s))
                .relative()
                .child(avatar_body)
        };

        if let Some(status) = self.status {
            let dot_col = match status {
                AvatarStatus::Online => self.palette.green,
                AvatarStatus::Away => self.palette.orange,
                AvatarStatus::Offline => self.palette.text_tertiary,
            };
            let dot_sz = (s * 0.26).clamp(9.0, 16.0);
            wrapped.child(
                div()
                    .w(px(dot_sz))
                    .h(px(dot_sz))
                    .rounded_full()
                    .bg(dot_col)
                    .border(px(2.0))
                    .border_color(self.palette.grouped_surface_bg)
                    .absolute()
                    .bottom(px(0.0))
                    .right(px(0.0)),
            )
        } else {
            wrapped
        }
    }
}
