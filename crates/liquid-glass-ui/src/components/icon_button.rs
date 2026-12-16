use std::rc::Rc;

use gpui::{
    App, ClickEvent, CursorStyle, ElementId, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, MouseButton, ParentElement, RenderOnce, StatefulInteractiveElement, Styled,
    Window, div, px,
};
use liquid_glass_engine::{GlassMaterial, glass_surface};
use liquid_glass_geometry::{CornerSmoothing, StyledGeometryExt};

use crate::theme::{focus_ring_overlay, resolve_ui_environment};
use crate::{GlassButtonSize, GlassTheme, default_cjk_font_family, icons::GlassIcon, icons::icon_element};

struct IconButtonState {
    hovered: bool,
    pressed: bool,
    focus_handle: FocusHandle,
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
    corner_radius_override: Option<f32>,
    corner_smoothing_override: Option<f32>,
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
            corner_radius_override: None,
            corner_smoothing_override: None,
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
        let r = radius.max(0.0);
        self.corner_radius_override = Some(r);
        self.theme.material.corner_radius = r;
        self
    }

    pub fn corner_smoothing(mut self, smoothing: f32) -> Self {
        let s = smoothing.clamp(0.0, 1.0);
        self.corner_smoothing_override = Some(s);
        self.theme.material.corner_smoothing = s;
        self
    }
}

impl RenderOnce for GlassIconButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let interaction = window.use_keyed_state(
            (self.id.clone(), "icon-btn-state"),
            cx,
            |_, cx| IconButtonState {
                hovered: false,
                pressed: false,
                focus_handle: cx.focus_handle().tab_stop(true),
            },
        );
        let (hovered, pressed, focus_handle) = {
            let s = interaction.read(cx);
            (s.hovered, s.pressed, s.focus_handle.clone())
        };
        let env = resolve_ui_environment(window, cx);
        let is_focused = !self.disabled && focus_handle.is_focused(window) && env.uses_desktop_focus();

        let (base_side, icon_sz): (f32, f32) = match self.size {
            GlassButtonSize::Small => (32.0, 14.0),
            GlassButtonSize::Medium => (40.0, 17.0),
            GlassButtonSize::Large => (48.0, 20.0),
        };
        let side = base_side.max(env.min_hit_target_px().max(32.0));

        let radius = self.corner_radius_override.unwrap_or_else(|| {
            if self.squircle {
                side * 0.30
            } else {
                side * 0.5
            }
        });

        let mut material = if self.active {
            self.theme.prominent_material()
        } else {
            self.theme.material
        }
        .with_corner_radius(radius);

        if self.squircle && self.corner_smoothing_override.is_none() {
            material.corner_smoothing = CornerSmoothing::SQUIRCLE;
        }

        if self.disabled {
            material = material.disabled();
        } else if pressed {
            material = material.pressed();
        } else if hovered {
            material = material.hovered();
        }

        let icon_color = if self.active {
            self.theme.palette.text_on_prominent
        } else if self.disabled {
            self.theme.palette.text_primary.opacity(0.42)
        } else {
            self.theme.palette.text_primary
        };

        let mut surface = glass_surface((self.id.clone(), "icon-surface"), material, self.theme.mode)
            .relative()
            .w(px(side))
            .h(px(side))
            .font_family(default_cjk_font_family())
            .flex()
            .items_center()
            .justify_center()
            .child(icon_element(self.icon, px(icon_sz), icon_color));

        if self.active {
            let mut ring_col = self.theme.palette.text_on_prominent.opacity(0.75);
            if self.disabled {
                ring_col.a *= 0.45;
            }
            let inner_smoothing = if self.squircle || self.corner_radius_override.is_some() {
                material.corner_smoothing
            } else {
                0.0
            };
            surface = surface.child(
                div()
                    .absolute()
                    .inset(px(1.5))
                    .border(px(1.5))
                    .border_color(ring_col)
                    .continuous_rounded((radius - 1.5).max(4.0), inner_smoothing),
            );
        }

        let ring_smoothing = if self.squircle
            || self.corner_radius_override.is_some()
            || self.corner_smoothing_override.is_some()
        {
            material.corner_smoothing
        } else {
            0.0
        };
        let mut root = div().id(self.id).relative().child(surface);
        if is_focused {
            root = root.child(focus_ring_overlay(
                radius,
                ring_smoothing,
                self.theme.palette.accent,
            ));
        }

        if self.disabled {
            root = root.cursor(CursorStyle::Arrow);
        } else {
            root = root
                .cursor(CursorStyle::PointingHand)
                .track_focus(&focus_handle);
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
                let key_cb = on_click.clone();
                root = root.on_key_down(move |ev: &KeyDownEvent, window, cx| {
                    if matches!(ev.keystroke.key.as_str(), "enter" | "space") {
                        key_cb(&ClickEvent::default(), window, cx);
                        cx.stop_propagation();
                    }
                });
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
