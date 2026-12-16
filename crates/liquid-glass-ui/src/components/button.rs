use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, ElementId, FocusHandle, InteractiveElement,
    IntoElement, KeyDownEvent, MouseButton, ParentElement, RenderOnce, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px, rgba,
};
use liquid_glass_engine::{GlassMaterial, glass_surface};

use crate::theme::{focus_ring_overlay, resolve_ui_environment};
use crate::{GlassIcon, GlassTheme, default_cjk_font_family, icon_element};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GlassButtonVariant {
    #[default]
    Regular,
    Prominent,
    Clear,
    Destructive,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GlassButtonSize {
    Small,
    #[default]
    Medium,
    Large,
}

struct ButtonInteraction {
    hovered: bool,
    pressed: bool,
    focus_handle: FocusHandle,
}

/// Interactive Liquid Glass capsule/squircle button.
#[derive(IntoElement)]
pub struct GlassButton {
    id: ElementId,
    label: SharedString,
    icon: Option<GlassIcon>,
    variant: GlassButtonVariant,
    size: GlassButtonSize,
    disabled: bool,
    corner_radius_override: Option<f32>,
    theme: GlassTheme,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl GlassButton {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        theme: GlassTheme,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            variant: GlassButtonVariant::Regular,
            size: GlassButtonSize::Medium,
            disabled: false,
            corner_radius_override: None,
            theme,
            on_click: None,
        }
    }

    pub fn icon(mut self, icon: GlassIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn variant(mut self, variant: GlassButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: GlassButtonSize) -> Self {
        self.size = size;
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

    /// Overrides the Liquid Glass material used by this button instance.
    pub fn material(mut self, material: GlassMaterial) -> Self {
        self.theme.material = material;
        self
    }

    /// Overrides the corner radius (in logical px) for this button instance.
    pub fn corner_radius(mut self, radius: f32) -> Self {
        let r = radius.max(0.0);
        self.corner_radius_override = Some(r);
        self.theme.material.corner_radius = r;
        self
    }

    /// Overrides the continuous corner smoothing factor (`0.0..=1.0`).
    pub fn corner_smoothing(mut self, smoothing: f32) -> Self {
        self.theme.material.corner_smoothing = smoothing.clamp(0.0, 1.0);
        self
    }
}

impl RenderOnce for GlassButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let interaction = window.use_keyed_state(
            (self.id.clone(), "btn-state"),
            cx,
            |_, cx| ButtonInteraction {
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

        let (base_h, px_h, text_size, icon_size, base_r): (f32, _, _, _, f32) = match self.size {
            GlassButtonSize::Small => (32.0, px(13.0), px(12.5), px(13.5), 16.0),
            GlassButtonSize::Medium => (38.0, px(16.0), px(14.0), px(15.0), 19.0),
            GlassButtonSize::Large => (46.0, px(22.0), px(15.5), px(17.0), 23.0),
        };
        let min_hit = env.min_hit_target_px().max(32.0);
        let height_f = base_h.max(min_hit);
        let height = px(height_f);
        let radius = if env.requires_touch_target() && base_h < min_hit {
            height_f * 0.5
        } else {
            base_r
        };

        let effective_radius = self.corner_radius_override.unwrap_or(radius);
        let mut material = match self.variant {
            GlassButtonVariant::Regular => self.theme.material,
            GlassButtonVariant::Prominent => self.theme.prominent_material(),
            GlassButtonVariant::Clear => self.theme.clear_material(),
            GlassButtonVariant::Destructive => {
                if self.theme.mode.is_dark() {
                    self.theme
                        .material
                        .with_tint(gpui::Hsla::from(rgba(0xB8242CEB)), 0.84)
                } else {
                    self.theme
                        .material
                        .with_tint(self.theme.palette.destructive, 0.88)
                }
            }
        }
        .with_corner_radius(effective_radius);

        if self.disabled {
            material = material.disabled();
        } else if pressed {
            material = material.pressed();
        } else if hovered {
            material = material.hovered();
        }

        let fg_color = match self.variant {
            GlassButtonVariant::Prominent | GlassButtonVariant::Destructive => {
                self.theme.palette.text_on_prominent
            }
            _ => self.theme.palette.text_primary,
        };
        let fg_color = if self.disabled {
            fg_color.opacity(0.45)
        } else {
            fg_color
        };

        let label_weight = match self.variant {
            GlassButtonVariant::Prominent | GlassButtonVariant::Destructive => {
                gpui::FontWeight::SEMIBOLD
            }
            GlassButtonVariant::Regular | GlassButtonVariant::Clear => gpui::FontWeight::MEDIUM,
        };

        let mut content_children: Vec<AnyElement> = Vec::with_capacity(2);
        if let Some(icon) = self.icon {
            content_children.push(icon_element(icon, icon_size, fg_color));
        }
        if !self.label.is_empty() {
            content_children.push(
                div()
                    .text_size(text_size)
                    .font_weight(label_weight)
                    .text_color(fg_color)
                    .child(self.label)
                    .into_any_element(),
            );
        }

        let surface = glass_surface((self.id.clone(), "btn-surface"), material, self.theme.mode)
            .h(height)
            .px(px_h)
            .font_family(default_cjk_font_family())
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .gap(px(7.0))
            .children(content_children);

        let ring_smoothing = if self.corner_radius_override.is_some() {
            material.corner_smoothing
        } else {
            0.0
        };
        let mut root = div().id(self.id).relative().child(surface);
        if is_focused {
            root = root.child(focus_ring_overlay(
                effective_radius,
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
