use std::rc::Rc;

use gpui::{
    App, ClickEvent, CursorStyle, ElementId, InteractiveElement, IntoElement, MouseButton,
    ParentElement, RenderOnce, StatefulInteractiveElement, Styled, Window, div, px,
};
use liquid_glass_engine::{GlassMaterial, glass_surface};

use crate::{GlassButtonSize, GlassTheme, icons::GlassIcon, icons::icon_element};

#[derive(Clone, Copy, Default)]
struct IconButtonState {
    hovered: bool,
    pressed: bool,
}

/// Circular or squircle Liquid Glass icon button with optional active state.
#[derive(IntoElement)]
pub struct GlassIconButton {
    id: ElementId,
    icon: GlassIcon,
    size: GlassButtonSize,
    active: bool,
    squircle: bool,
    disabled: bool,
    theme: GlassTheme,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl GlassIconButton {
    pub fn new(id: impl Into<ElementId>, icon: GlassIcon, theme: GlassTheme) -> Self {
        Self {
            id: id.into(),
            icon,
            size: GlassButtonSize::Medium,
            active: false,
            squircle: false,
            disabled: false,
            theme,
            on_click: None,
        }
    }

    pub fn size(mut self, size: GlassButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn squircle(mut self, squircle: bool) -> Self {
        self.squircle = squircle;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    pub fn material(mut self, material: GlassMaterial) -> Self {
        self.theme.material = material;
        self
    }

    pub fn corner_radius(mut self, radius: f32) -> Self {
        self.theme.material.corner_radius = radius.max(0.0);
        self
    }

    pub fn corner_smoothing(mut self, smoothing: f32) -> Self {
        self.theme.material.corner_smoothing = smoothing.clamp(0.0, 1.0);
        self
    }
}

impl RenderOnce for GlassIconButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let interaction = window.use_keyed_state(
            (self.id.clone(), "icon-btn-state"),
            cx,
            |_, _| IconButtonState::default(),
        );
        let state = *interaction.read(cx);

        let (side, icon_sz): (f32, f32) = match self.size {
            GlassButtonSize::Small => (32.0, 14.0),
            GlassButtonSize::Medium => (40.0, 17.0),
            GlassButtonSize::Large => (48.0, 20.0),
        };

        let radius = if self.squircle {
            (side * 0.30).min(self.theme.material.corner_radius.max(8.0))
        } else {
            side * 0.5
        };

        let mut material = if self.active {
            self.theme.prominent_material()
        } else {
            self.theme.material
        }
        .with_corner_radius(radius);

        if self.disabled {
            material = material.disabled();
        } else if state.pressed {
            material = material.pressed();
        } else if state.hovered {
            material = material.hovered();
        }

        let icon_color = if self.active {
            self.theme.palette.text_on_prominent
        } else if self.disabled {
            self.theme.palette.text_primary.opacity(0.42)
        } else {
            self.theme.palette.text_primary
        };

        let surface = glass_surface((self.id.clone(), "icon-surface"), material, self.theme.mode)
            .w(px(side))
            .h(px(side))
            .flex()
            .items_center()
            .justify_center()
            .child(icon_element(self.icon, px(icon_sz), icon_color));

        let mut root = div().id(self.id).child(surface);

        if !self.disabled {
            root = root.cursor(CursorStyle::PointingHand);
            let hover_state = interaction.clone();
            root = root.on_hover(move |hovered, _, cx| {
                hover_state.update(cx, |s, cx| {
                    s.hovered = *hovered;
                    if !*hovered {
                        s.pressed = false;
                    }
                    cx.notify();
                });
            });

            let down_state = interaction.clone();
            root = root.on_mouse_down(MouseButton::Left, move |_, _, cx| {
                down_state.update(cx, |s, cx| {
                    s.pressed = true;
                    cx.notify();
                });
            });

            let up_state = interaction.clone();
            root = root.on_mouse_up(MouseButton::Left, move |_, _, cx| {
                up_state.update(cx, |s, cx| {
                    s.pressed = false;
                    cx.notify();
                });
            });

            if let Some(on_click) = self.on_click {
                let click_state = interaction;
                root = root.on_click(move |ev, window, cx| {
                    click_state.update(cx, |s, cx| {
                        s.pressed = false;
                        cx.notify();
                    });
                    on_click(ev, window, cx);
                });
            }
        }

        root
    }
}
