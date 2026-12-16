use std::rc::Rc;

use gpui::{
    App, Bounds, Corners, CursorStyle, ElementId, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, MouseButton, ParentElement, RenderOnce, SharedString, StatefulInteractiveElement,
    Styled, Window, canvas, div, fill, point, px, size,
};
use gpui::prelude::FluentBuilder;
use liquid_glass_engine::{GlassMaterial, SpringState, paint_glass_surface};

use crate::theme::{SurfacePalette, focus_ring_overlay, resolve_ui_environment};
use crate::{GlassIcon, GlassTheme, default_cjk_font_family, icon_element};

/// Metadata for a single tab inside [`TabBar`].
#[derive(Clone, Debug)]
pub struct TabItem {
    pub label: SharedString,
    pub icon: GlassIcon,
    pub badge: Option<SharedString>,
    pub disabled: bool,
}

impl TabItem {
    pub fn new(label: impl Into<SharedString>, icon: GlassIcon) -> Self {
        Self {
            label: label.into(),
            icon,
            badge: None,
            disabled: false,
        }
    }

    pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

struct TabAnimState {
    spring: SpringState,
    last_selected: usize,
    focus_handle: FocusHandle,
}

/// Floating Liquid Glass capsule tab bar with animated active glass lens and badges.
#[derive(IntoElement)]
pub struct TabBar {
    id: ElementId,
    tabs: Vec<TabItem>,
    selected: usize,
    disabled: bool,
    theme: GlassTheme,
    on_select: Option<Rc<dyn Fn(usize, &mut Window, &mut App)>>,
}

impl TabBar {
    pub fn new(
        id: impl Into<ElementId>,
        tabs: Vec<TabItem>,
        selected: usize,
        theme: GlassTheme,
    ) -> Self {
        Self {
            id: id.into(),
            tabs,
            selected,
            disabled: false,
            theme,
            on_select: None,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_select(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    pub fn material(mut self, material: GlassMaterial) -> Self {
        self.theme.material = material;
        self
    }

    pub fn corner_smoothing(mut self, smoothing: f32) -> Self {
        self.theme.material.corner_smoothing = smoothing.clamp(0.0, 1.0);
        self
    }
}

impl RenderOnce for TabBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let count = self.tabs.len().max(1);
        let selected = self.selected.min(count - 1);

        let anim_entity = window.use_keyed_state(
            (self.id.clone(), "tab-anim"),
            cx,
            |_, cx| TabAnimState {
                spring: SpringState::new(selected as f32),
                last_selected: selected,
                focus_handle: cx.focus_handle().tab_stop(true),
            },
        );

        let (pos, stretch, focus_handle) = anim_entity.update(cx, |st, _| {
            if st.last_selected != selected {
                st.last_selected = selected;
                st.spring.set_target(selected as f32);
            }
            if st.spring.step(1.0 / 60.0, 290.0, 25.0) {
                window.request_animation_frame();
            }
            let stretch = (st.spring.velocity.abs() * 0.05).min(0.35);
            (
                st.spring.value.clamp(0.0, (count - 1) as f32),
                stretch,
                st.focus_handle.clone(),
            )
        });
        let env = resolve_ui_environment(window, cx);
        let is_focused = !self.disabled && focus_handle.is_focused(window) && env.uses_desktop_focus();
        let bar_h: f32 = if env.platform.is_ios() { 62.0 } else { 58.0 };

        let theme = self.theme;
        let disabled = self.disabled;
        let bg_canvas = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let outer_r = bounds.size.height * 0.5;
                let mut outer_mat = theme.material;
                if disabled {
                    outer_mat = outer_mat.disabled();
                }
                paint_glass_surface(
                    window,
                    bounds,
                    Corners::all(outer_r),
                    outer_mat,
                    None,
                    theme.mode,
                );

                // Animated active lens pill
                let pad = px(4.0);
                let inner_w = (bounds.size.width - pad * 2.0).max(px(1.0));
                let tab_w = inner_w / (count as f32);
                let pill_w = tab_w * (1.0 + stretch * 0.45);
                let center_x = bounds.origin.x + pad + tab_w * (pos + 0.5);
                let pill_x = (center_x - pill_w * 0.5).clamp(
                    bounds.origin.x + pad,
                    bounds.origin.x + bounds.size.width - pad - pill_w,
                );
                let pill_h = (bounds.size.height - pad * 2.0).max(px(1.0));
                let pill_bounds = Bounds::new(
                    point(pill_x, bounds.origin.y + pad),
                    size(pill_w, pill_h),
                );

                let mut pill_mat = theme.clear_material().without_outer_shadow();
                pill_mat.frost = 0.20;
                pill_mat.refraction = 1.28 + stretch * 0.45;
                pill_mat.dispersion = 0.42;
                pill_mat.thickness = 16.0;
                pill_mat.rim_intensity = 1.22;
                pill_mat.tint = theme.palette.accent.opacity(if theme.mode.is_dark() {
                    0.34
                } else {
                    0.22
                });
                pill_mat.tint_amount = if theme.mode.is_dark() { 0.24 } else { 0.18 };
                if disabled {
                    pill_mat = pill_mat.disabled();
                }

                let mut active_tint = theme.palette.accent.opacity(if theme.mode.is_dark() {
                    0.20
                } else {
                    0.12
                });
                if disabled {
                    active_tint.a *= 0.45;
                }
                window.paint_quad(fill(pill_bounds, active_tint).corner_radii(pill_h * 0.5));
                paint_glass_surface(
                    window,
                    pill_bounds,
                    Corners::all(pill_h * 0.5),
                    pill_mat,
                    None,
                    theme.mode,
                );
            },
        )
        .absolute()
        .inset_0();

        let mut bar = div()
            .id(self.id.clone())
            .relative()
            .h(px(bar_h))
            .w_full()
            .px(px(4.0))
            .font_family(default_cjk_font_family())
            .flex()
            .flex_row()
            .items_center()
            .child(bg_canvas);

        let enabled_indices: Vec<usize> = self
            .tabs
            .iter()
            .enumerate()
            .filter_map(|(i, t)| (!t.disabled).then_some(i))
            .collect();

        if self.disabled {
            bar = bar.cursor(CursorStyle::Arrow);
        } else {
            bar = bar.track_focus(&focus_handle);
            if let Some(cb) = self.on_select.clone() {
                bar = bar.on_key_down(move |ev: &KeyDownEvent, window, cx| {
                    if enabled_indices.is_empty() {
                        return;
                    }
                    let cur_pos = enabled_indices
                        .iter()
                        .position(|&i| i == selected)
                        .unwrap_or(0);
                    let next = match ev.keystroke.key.as_str() {
                        "left" => Some(enabled_indices[cur_pos.saturating_sub(1)]),
                        "right" => Some(enabled_indices[(cur_pos + 1).min(enabled_indices.len() - 1)]),
                        "home" => Some(enabled_indices[0]),
                        "end" => Some(*enabled_indices.last().unwrap()),
                        _ => None,
                    };
                    if let Some(idx) = next
                        && idx != selected
                    {
                        cb(idx, window, cx);
                        cx.stop_propagation();
                    }
                });
            }
        }

        let badge_fg = SurfacePalette::contrasting_foreground(self.theme.palette.destructive);
        let hover_bg = self.theme.palette.divider;
        let active_bg = self.theme.palette.track_inactive.opacity(0.65);

        for (idx, tab) in self.tabs.into_iter().enumerate() {
            let item_disabled = self.disabled || tab.disabled;
            let is_selected = idx == selected;
            let mut icon_color = if is_selected {
                self.theme.palette.accent
            } else {
                self.theme.palette.text_secondary
            };
            let mut text_color = if is_selected {
                self.theme.palette.text_primary
            } else {
                self.theme.palette.text_secondary
            };
            if item_disabled {
                icon_color.a *= 0.45;
                text_color.a *= 0.45;
            }
            let on_select = self.on_select.clone();

            let mut label_row = div()
                .relative()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(2.0))
                .child(icon_element(tab.icon, px(18.0), icon_color))
                .child(
                    div()
                        .text_size(px(12.0))
                        .font_weight(if is_selected {
                            gpui::FontWeight::SEMIBOLD
                        } else {
                            gpui::FontWeight::MEDIUM
                        })
                        .text_color(text_color)
                        .child(tab.label),
                );

            if let Some(badge) = tab.badge {
                let mut badge_bg = self.theme.palette.destructive;
                let mut b_fg = badge_fg;
                if item_disabled {
                    badge_bg.a *= 0.45;
                    b_fg.a *= 0.45;
                }
                label_row = label_row.child(
                    div()
                        .absolute()
                        .top(px(-2.0))
                        .right(px(-14.0))
                        .px(px(5.0))
                        .py(px(1.0))
                        .rounded(px(99.0))
                        .bg(badge_bg)
                        .text_size(px(10.5))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(b_fg)
                        .child(badge),
                );
            }

            let mut item = div()
                .id((self.id.clone(), SharedString::from(format!("tab-{idx}"))))
                .relative()
                .flex_1()
                .h(px(bar_h - 8.0))
                .rounded(px((bar_h - 8.0) * 0.5))
                .flex()
                .items_center()
                .justify_center()
                .child(label_row);

            if item_disabled {
                item = item.cursor(CursorStyle::Arrow);
            } else {
                item = item
                    .cursor(CursorStyle::PointingHand)
                    .when(!is_selected, |el| {
                        el.hover(move |s| s.bg(hover_bg))
                            .active(move |s| s.bg(active_bg))
                    });
                if let Some(cb) = on_select {
                    item = item.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        cb(idx, window, cx);
                    });
                }
            }

            bar = bar.child(item);
        }

        if is_focused {
            bar = bar.child(focus_ring_overlay(
                bar_h * 0.5,
                0.0,
                self.theme.palette.accent,
            ));
        }

        bar
    }
}
