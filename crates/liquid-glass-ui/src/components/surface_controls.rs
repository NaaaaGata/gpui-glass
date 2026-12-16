use std::rc::Rc;

use gpui::{
    App, ClickEvent, CursorStyle, ElementId, Hsla, InteractiveElement, IntoElement, MouseButton,
    ParentElement, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use liquid_glass_geometry::{CornerSmoothing, GeometryShape, StyledGeometryExt};

use crate::icons::{GlassIcon, icon_element};
use crate::theme::SurfacePalette;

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

#[derive(Clone, Copy, Default)]
struct ControlInteraction {
    hovered: bool,
    pressed: bool,
}

/// Pure-capsule action button (`GeometryShape::Capsule`, `radius = height / 2`) using clean
/// tonal contrast, spacing, and typography without unnecessary glass or shadow effects.
#[derive(IntoElement)]
pub struct CapsuleButton {
    id: ElementId,
    label: SharedString,
    icon: Option<GlassIcon>,
    variant: SurfaceButtonVariant,
    size: SurfaceButtonSize,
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
            palette,
            on_click: None,
        }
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
            |_, _| ControlInteraction::default(),
        );
        let state = *state_entity.read(cx);

        let (height, px_h, font_sz, icon_sz) = match self.size {
            SurfaceButtonSize::Small => (px(30.0), px(12.0), px(12.0), px(13.0)),
            SurfaceButtonSize::Medium => (px(36.0), px(16.0), px(13.5), px(14.5)),
            SurfaceButtonSize::Large => (px(44.0), px(20.0), px(15.0), px(16.0)),
        };

        let (mut bg, fg) = match self.variant {
            SurfaceButtonVariant::Filled => (self.palette.accent, self.palette.on_accent),
            SurfaceButtonVariant::Tinted => (self.palette.accent_tint, self.palette.accent),
            SurfaceButtonVariant::Secondary => {
                (self.palette.secondary_fill, self.palette.text_primary)
            }
            SurfaceButtonVariant::Plain => (
                gpui::Hsla::transparent_black(),
                self.palette.accent,
            ),
        };

        if state.pressed {
            bg.a = (bg.a + 0.12).min(1.0);
            if self.variant == SurfaceButtonVariant::Filled {
                bg.l = (bg.l - 0.08).max(0.05);
            }
        } else if state.hovered {
            if self.variant == SurfaceButtonVariant::Plain {
                bg = self.palette.accent_tint;
            } else if self.variant == SurfaceButtonVariant::Filled {
                bg.l = (bg.l + 0.05).min(0.95);
            } else {
                bg = self.palette.tertiary_fill;
            }
        }

        let hover_setter = state_entity.clone();
        let down_setter = state_entity.clone();
        let up_setter = state_entity;
        let on_click = self.on_click;

        let mut btn = div()
            .id(self.id)
            .h(height)
            .px(px_h)
            .bg(bg)
            .geometry_shape(GeometryShape::capsule())
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .gap(px(6.0))
            .cursor(CursorStyle::PointingHand)
            .on_hover(move |hovered, _, cx| {
                hover_setter.update(cx, |s, _| s.hovered = *hovered);
            })
            .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                down_setter.update(cx, |s, _| s.pressed = true);
            })
            .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                up_setter.update(cx, |s, _| s.pressed = false);
            });

        if let Some(icon) = self.icon {
            btn = btn.child(icon_element(icon, icon_sz, fg));
        }

        btn = btn.child(
            div()
                .text_size(font_sz)
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(fg)
                .child(self.label),
        );

        if let Some(cb) = on_click {
            btn = btn.on_click(move |ev, window, cx| {
                (cb)(ev, window, cx);
            });
        }

        btn
    }
}

/// Exact circle icon button (`GeometryShape::Circle`, `width == height`).
#[derive(IntoElement)]
pub struct CircularButton {
    id: ElementId,
    icon: GlassIcon,
    variant: SurfaceButtonVariant,
    size: SurfaceButtonSize,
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
            palette,
            on_click: None,
        }
    }

    pub fn variant(mut self, variant: SurfaceButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: SurfaceButtonSize) -> Self {
        self.size = size;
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
            |_, _| ControlInteraction::default(),
        );
        let state = *state_entity.read(cx);

        let (diameter, icon_sz) = match self.size {
            SurfaceButtonSize::Small => (px(30.0), px(14.0)),
            SurfaceButtonSize::Medium => (px(36.0), px(16.0)),
            SurfaceButtonSize::Large => (px(44.0), px(19.0)),
        };

        let (mut bg, fg) = match self.variant {
            SurfaceButtonVariant::Filled => (self.palette.accent, self.palette.on_accent),
            SurfaceButtonVariant::Tinted => (self.palette.accent_tint, self.palette.accent),
            SurfaceButtonVariant::Secondary => {
                (self.palette.secondary_fill, self.palette.text_primary)
            }
            SurfaceButtonVariant::Plain => (
                gpui::Hsla::transparent_black(),
                self.palette.text_primary,
            ),
        };

        if state.pressed {
            bg.a = (bg.a + 0.14).min(1.0);
        } else if state.hovered {
            if self.variant == SurfaceButtonVariant::Plain {
                bg = self.palette.secondary_fill;
            } else if self.variant == SurfaceButtonVariant::Filled {
                bg.l = (bg.l + 0.05).min(0.95);
            } else {
                bg = self.palette.tertiary_fill;
            }
        }

        let hover_setter = state_entity.clone();
        let down_setter = state_entity.clone();
        let up_setter = state_entity;
        let on_click = self.on_click;

        let mut btn = div()
            .id(self.id)
            .w(diameter)
            .h(diameter)
            .bg(bg)
            .geometry_shape(GeometryShape::circle())
            .flex()
            .items_center()
            .justify_center()
            .cursor(CursorStyle::PointingHand)
            .on_hover(move |hovered, _, cx| {
                hover_setter.update(cx, |s, _| s.hovered = *hovered);
            })
            .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                down_setter.update(cx, |s, _| s.pressed = true);
            })
            .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                up_setter.update(cx, |s, _| s.pressed = false);
            })
            .child(icon_element(self.icon, icon_sz, fg));

        if let Some(cb) = on_click {
            btn = btn.on_click(move |ev, window, cx| {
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
    fill: Option<Hsla>,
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
            fill: None,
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

    pub fn fill(mut self, fill: Hsla) -> Self {
        self.fill = Some(fill);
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
        let fill = self.fill.unwrap_or(self.palette.accent);
        let font_sz = (s * 0.36).clamp(10.0, 28.0);
        let inner_shape = match self.shape {
            AvatarShape::Circle => GeometryShape::circle(),
            AvatarShape::Squircle => GeometryShape::squircle(s * 0.28),
        };

        let avatar_body = div()
            .id((self.id.clone(), "avatar-body"))
            .w(px(s))
            .h(px(s))
            .bg(fill)
            .geometry_shape(inner_shape)
            .overflow_hidden()
            .clip_corners()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .text_size(px(font_sz))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(self.palette.on_accent)
                    .child(self.initials),
            );

        let wrapped = if let Some(ring) = self.ring_color {
            let pad = 3.0;
            let outer_s = s + pad * 2.0 + 4.0;
            let outer_shape = match self.shape {
                AvatarShape::Circle => GeometryShape::circle(),
                AvatarShape::Squircle => {
                    GeometryShape::continuous(s * 0.28 + pad + 2.0, CornerSmoothing::SQUIRCLE)
                }
            };
            div()
                .id(self.id)
                .w(px(outer_s))
                .h(px(outer_s))
                .p(px(pad))
                .border(px(2.0))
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
