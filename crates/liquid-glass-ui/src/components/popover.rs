use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, ElementId, InteractiveElement, IntoElement,
    MouseButton, ParentElement, RenderOnce, SharedString, StatefulInteractiveElement, Styled,
    Window, div, px,
};
use liquid_glass_engine::{GlassMaterial, glass_surface};

use crate::{GlassIcon, GlassTheme, icon_element};

/// Action item rendered inside a [`Popover`].
pub struct PopoverItem {
    pub id: ElementId,
    pub label: SharedString,
    pub icon: GlassIcon,
    pub selected: bool,
    pub destructive: bool,
    pub on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl PopoverItem {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        icon: GlassIcon,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon,
            selected: false,
            destructive: false,
            on_click: None,
        }
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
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

/// Elevated multi-layer Liquid Glass popover panel designed to layer directly over
/// other glass controls and refracting backgrounds.
#[derive(IntoElement)]
pub struct Popover {
    id: ElementId,
    title: SharedString,
    subtitle: Option<SharedString>,
    items: Vec<PopoverItem>,
    extra_content: Option<AnyElement>,
    theme: GlassTheme,
    on_close: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
}

impl Popover {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        theme: GlassTheme,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            items: Vec::new(),
            extra_content: None,
            theme,
            on_close: None,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn items(mut self, items: Vec<PopoverItem>) -> Self {
        self.items = items;
        self
    }

    pub fn extra_content(mut self, content: impl IntoElement) -> Self {
        self.extra_content = Some(content.into_any_element());
        self
    }

    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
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

impl RenderOnce for Popover {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut mat = self.theme.material.elevated();
        mat.corner_radius = mat.corner_radius.max(18.0);

        let mut header_left = div().flex().flex_col().gap(px(2.0)).child(
            div()
                .text_size(px(14.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(self.theme.palette.text_primary)
                .child(self.title),
        );
        if let Some(sub) = self.subtitle {
            header_left = header_left.child(
                div()
                    .text_size(px(11.5))
                    .text_color(self.theme.palette.text_secondary)
                    .child(sub),
            );
        }

        let mut close_btn = div()
            .id((self.id.clone(), "close"))
            .w(px(26.0))
            .h(px(26.0))
            .rounded(px(99.0))
            .flex()
            .items_center()
            .justify_center()
            .cursor(CursorStyle::PointingHand)
            .hover(|s| s.bg(self.theme.palette.divider))
            .child(icon_element(
                GlassIcon::Close,
                px(12.0),
                self.theme.palette.text_secondary,
            ));

        if let Some(on_close) = self.on_close.clone() {
            close_btn = close_btn.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                on_close(window, cx);
                cx.stop_propagation();
            });
        }

        let header = div()
            .w_full()
            .flex()
            .flex_row()
            .items_start()
            .justify_between()
            .pb(px(8.0))
            .child(header_left)
            .child(close_btn);

        let mut body = glass_surface(self.id.clone(), mat, self.theme.mode)
            .w(px(270.0))
            .p(px(14.0))
            .flex()
            .flex_col()
            .gap(px(4.0))
            .child(header)
            .child(div().w_full().h(px(1.0)).bg(self.theme.palette.divider));

        for item in self.items {
            let fg = if item.destructive {
                self.theme.palette.destructive
            } else if item.selected {
                self.theme.palette.accent
            } else {
                self.theme.palette.text_primary
            };

            let mut row = div()
                .id(item.id)
                .w_full()
                .px(px(10.0))
                .py(px(8.0))
                .rounded(px(12.0))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .cursor(CursorStyle::PointingHand)
                .hover(|s| s.bg(self.theme.palette.divider))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(10.0))
                        .child(icon_element(item.icon, px(15.0), fg))
                        .child(
                            div()
                                .text_size(px(13.0))
                                .font_weight(if item.selected {
                                    gpui::FontWeight::SEMIBOLD
                                } else {
                                    gpui::FontWeight::MEDIUM
                                })
                                .text_color(fg)
                                .child(item.label),
                        ),
                );

            if item.selected {
                row = row.child(icon_element(
                    GlassIcon::Check,
                    px(14.0),
                    self.theme.palette.accent,
                ));
            }
            if let Some(cb) = item.on_click {
                row = row.on_click(move |ev, window, cx| {
                    cb(ev, window, cx);
                });
            }
            body = body.child(row);
        }

        if let Some(extra) = self.extra_content {
            body = body
                .child(div().w_full().h(px(1.0)).my(px(4.0)).bg(self.theme.palette.divider))
                .child(extra);
        }

        let mut wrapper = div().id((self.id, "wrap")).child(body);
        if let Some(on_close) = self.on_close {
            wrapper = wrapper.on_mouse_down_out(move |_, window, cx| {
                on_close(window, cx);
            });
        }
        wrapper
    }
}
