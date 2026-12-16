use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, ElementId, FocusHandle, InteractiveElement,
    IntoElement, KeyDownEvent, MouseButton, ParentElement, RenderOnce, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use liquid_glass_engine::{GlassMaterial, glass_surface};
use liquid_glass_geometry::StyledGeometryExt;

use crate::theme::{focus_ring_overlay, resolve_ui_environment};
use crate::{GlassIcon, GlassTheme, default_cjk_font_family, icon_element};

/// Action item rendered inside a [`Popover`].
pub struct PopoverItem {
    pub id: ElementId,
    pub label: SharedString,
    pub icon: GlassIcon,
    pub selected: bool,
    pub destructive: bool,
    pub disabled: bool,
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
            disabled: false,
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
}

struct PopoverFocusState {
    focus_handle: FocusHandle,
    focused_index: Option<usize>,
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
    custom_material: bool,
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
            custom_material: false,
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
        self.custom_material = true;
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
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus_state = window.use_keyed_state(
            (self.id.clone(), "popover-focus"),
            cx,
            |_, cx| PopoverFocusState {
                focus_handle: cx.focus_handle().tab_stop(true),
                focused_index: None,
            },
        );
        let (focus_handle, focused_index) = {
            let st = focus_state.read(cx);
            (st.focus_handle.clone(), st.focused_index)
        };
        let env = resolve_ui_environment(window, cx);
        let is_focused = focus_handle.is_focused(window) && env.uses_desktop_focus();

        let mut mat = if self.custom_material {
            self.theme.material.elevated()
        } else {
            self.theme.frosted_material().elevated()
        };
        let outer_r = mat.corner_radius.max(22.0);
        let pad = 12.0;
        let inner_r = (outer_r - pad).max(8.0);
        mat.corner_radius = outer_r;

        let mut header_left = div().flex().flex_col().gap(px(2.0)).child(
            div()
                .text_size(px(15.0))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(self.theme.palette.text_primary)
                .child(self.title),
        );
        if let Some(sub) = self.subtitle {
            header_left = header_left.child(
                div()
                    .text_size(px(12.0))
                    .text_color(self.theme.palette.text_secondary)
                    .child(sub),
            );
        }

        let hover_bg = self.theme.palette.divider;
        let active_bg = self.theme.palette.track_inactive.opacity(0.65);

        let close_fh = window
            .use_keyed_state((self.id.clone(), "close-focus"), cx, |_, cx| {
                cx.focus_handle().tab_stop(true)
            })
            .read(cx)
            .clone();
        let close_focused = close_fh.is_focused(window) && env.uses_desktop_focus();
        let close_sz = env.min_hit_target_px();

        let mut close_btn = div()
            .id((self.id.clone(), "close"))
            .relative()
            .w(px(close_sz))
            .h(px(close_sz))
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .cursor(CursorStyle::PointingHand)
            .track_focus(&close_fh)
            .hover(move |s| s.bg(hover_bg))
            .active(move |s| s.bg(active_bg))
            .child(icon_element(
                GlassIcon::Close,
                px(12.0),
                self.theme.palette.text_secondary,
            ));

        if close_focused {
            close_btn = close_btn.child(focus_ring_overlay(
                close_sz * 0.5,
                0.0,
                self.theme.palette.accent,
            ));
        }

        if let Some(on_close) = self.on_close.clone() {
            let key_close = on_close.clone();
            close_btn = close_btn
                .on_key_down(move |ev: &KeyDownEvent, window, cx| {
                    if matches!(ev.keystroke.key.as_str(), "enter" | "space") {
                        key_close(window, cx);
                        cx.stop_propagation();
                    }
                })
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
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
            .px(px(4.0))
            .pb(px(8.0))
            .child(header_left)
            .child(close_btn);

        let mut body = glass_surface(self.id.clone(), mat, self.theme.mode)
            .w(px(280.0))
            .p(px(pad))
            .font_family(default_cjk_font_family())
            .flex()
            .flex_col()
            .gap(px(3.0))
            .child(header)
            .child(div().w_full().h(px(1.0)).mb(px(3.0)).bg(self.theme.palette.divider));

        let selected_bg = self.theme.palette.accent.opacity(if self.theme.mode.is_dark() {
            0.20
        } else {
            0.13
        });

        let enabled_items: Vec<usize> = self
            .items
            .iter()
            .enumerate()
            .filter_map(|(i, item)| (!item.disabled).then_some(i))
            .collect();
        let item_callbacks: Vec<Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>> = self
            .items
            .iter()
            .map(|item| (!item.disabled).then(|| item.on_click.clone()).flatten())
            .collect();

        for (idx, item) in self.items.into_iter().enumerate() {
            let mut fg = if item.destructive {
                self.theme.palette.destructive
            } else if item.selected {
                self.theme.palette.accent
            } else {
                self.theme.palette.text_primary
            };
            if item.disabled {
                fg.a *= 0.42;
            }
            let item_focused = is_focused && focused_index == Some(idx);

            let mut row = div()
                .id(item.id)
                .relative()
                .w_full()
                .min_h(px(if env.requires_touch_target() { 44.0 } else { 34.0 }))
                .px(px(10.0))
                .py(px(8.0))
                .continuous_rounded(inner_r, mat.corner_smoothing)
                .overflow_hidden()
                .clip_corners()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(10.0))
                        .child(icon_element(item.icon, px(15.0), fg))
                        .child(
                            div()
                                .text_size(px(13.5))
                                .font_weight(if item.selected {
                                    gpui::FontWeight::SEMIBOLD
                                } else {
                                    gpui::FontWeight::MEDIUM
                                })
                                .text_color(fg)
                                .child(item.label),
                        ),
                );

            if item.selected && !item.disabled {
                row = row
                    .bg(selected_bg)
                    .child(icon_element(
                        GlassIcon::Check,
                        px(14.0),
                        self.theme.palette.accent,
                    ));
            }
            if item_focused {
                row = row.border(px(1.5)).border_color(self.theme.palette.accent);
            }
            if item.disabled {
                row = row.cursor(CursorStyle::Arrow);
            } else {
                row = row
                    .cursor(CursorStyle::PointingHand)
                    .hover(move |s| s.bg(hover_bg))
                    .active(move |s| s.bg(active_bg));
                if let Some(cb) = item.on_click {
                    row = row.on_click(move |ev, window, cx| {
                        cb(ev, window, cx);
                    });
                }
            }
            body = body.child(row);
        }

        if let Some(extra) = self.extra_content {
            body = body
                .child(div().w_full().h(px(1.0)).my(px(4.0)).bg(self.theme.palette.divider))
                .child(extra);
        }

        let on_close_key = self.on_close.clone();
        let focus_state_key = focus_state;
        let mut wrapper = div()
            .id((self.id, "wrap"))
            .relative()
            .font_family(default_cjk_font_family())
            .track_focus(&focus_handle)
            .on_key_down(move |ev: &KeyDownEvent, window, cx| {
                match ev.keystroke.key.as_str() {
                    "escape" => {
                        if let Some(cb) = &on_close_key {
                            cb(window, cx);
                            cx.stop_propagation();
                        }
                    }
                    "down" if !enabled_items.is_empty() => {
                        focus_state_key.update(cx, |st, cx| {
                            let next = match st.focused_index.and_then(|c| {
                                enabled_items.iter().position(|&i| i == c)
                            }) {
                                Some(pos) => enabled_items[(pos + 1) % enabled_items.len()],
                                None => enabled_items[0],
                            };
                            st.focused_index = Some(next);
                            cx.notify();
                        });
                        cx.stop_propagation();
                    }
                    "up" if !enabled_items.is_empty() => {
                        focus_state_key.update(cx, |st, cx| {
                            let next = match st.focused_index.and_then(|c| {
                                enabled_items.iter().position(|&i| i == c)
                            }) {
                                Some(0) | None => *enabled_items.last().unwrap(),
                                Some(pos) => enabled_items[pos - 1],
                            };
                            st.focused_index = Some(next);
                            cx.notify();
                        });
                        cx.stop_propagation();
                    }
                    "enter" | "space" => {
                        let cur = focus_state_key.read(cx).focused_index;
                        if let Some(idx) = cur
                            && let Some(Some(cb)) = item_callbacks.get(idx)
                        {
                            cb(&ClickEvent::default(), window, cx);
                            cx.stop_propagation();
                        }
                    }
                    _ => {}
                }
            })
            .child(body);

        if is_focused && focused_index.is_none() {
            wrapper = wrapper.child(focus_ring_overlay(
                outer_r,
                mat.corner_smoothing,
                self.theme.palette.accent,
            ));
        }

        if let Some(on_close) = self.on_close {
            wrapper = wrapper.on_mouse_down_out(move |_, window, cx| {
                on_close(window, cx);
            });
        }
        wrapper
    }
}
