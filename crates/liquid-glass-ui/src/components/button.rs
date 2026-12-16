use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, ElementId, InteractiveElement, IntoElement,
    MouseButton, ParentElement, RenderOnce, SharedString, StatefulInteractiveElement, Styled,
    Window, div, px,
};
use liquid_glass_engine::{GlassMaterial, glass_surface};

use crate::{GlassIcon, GlassTheme, icon_element};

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

#[derive(Clone, Copy, Default)]
struct ButtonInteraction {
    hovered: bool,
    pressed: bool,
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
        self.theme.material.corner_radius = radius.max(0.0);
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
            |_, _| ButtonInteraction::default(),
        );
        let state = *interaction.read(cx);

        let (height, px_h, text_size, icon_size, radius): (_, _, _, _, f32) = match self.size {
            GlassButtonSize::Small => (px(30.0), px(12.0), px(12.5), px(13.0), 15.0),
            GlassButtonSize::Medium => (px(38.0), px(16.0), px(14.0), px(15.0), 19.0),
            GlassButtonSize::Large => (px(46.0), px(22.0), px(15.5), px(17.0), 23.0),
        };

        let mut material = match self.variant {
            GlassButtonVariant::Regular => self.theme.material,
            GlassButtonVariant::Prominent => self.theme.prominent_material(),
            GlassButtonVariant::Clear => self.theme.clear_material(),
            GlassButtonVariant::Destructive => self
                .theme
                .material
                .with_tint(self.theme.palette.destructive, 0.42),
        }
        .with_corner_radius(radius.min(self.theme.material.corner_radius.max(10.0)));

        if self.disabled {
            material = material.disabled();
        } else if state.pressed {
            material = material.pressed();
        } else if state.hovered {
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

        let mut content_children: Vec<AnyElement> = Vec::with_capacity(2);
        if let Some(icon) = self.icon {
            content_children.push(icon_element(icon, icon_size, fg_color));
        }
        if !self.label.is_empty() {
            content_children.push(
                div()
                    .text_size(text_size)
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(fg_color)
                    .child(self.label)
                    .into_any_element(),
            );
        }

        let surface = glass_surface((self.id.clone(), "btn-surface"), material, self.theme.mode)
            .h(height)
            .px(px_h)
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .gap(px(7.0))
            .children(content_children);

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
