use std::rc::Rc;

use gpui::prelude::FluentBuilder;
use gpui::{
    App, Bounds, Corners, CursorStyle, ElementId, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, MouseButton, ParentElement, RenderOnce, SharedString, StatefulInteractiveElement,
    Styled, Window, canvas, div, point, px, size,
};
use liquid_glass_engine::{GlassMaterial, SpringState, paint_glass_surface};
use liquid_glass_geometry::StyledGeometryExt;

use crate::theme::{focus_ring_overlay, resolve_ui_environment};
use crate::{GlassTheme, default_cjk_font_family};

struct SegmentedAnimState {
    spring: SpringState,
    last_selected: usize,
    focus_handle: FocusHandle,
}

/// Multi-segment Liquid Glass capsule with a spring-animated gliding & stretching active pill.
#[derive(IntoElement)]
pub struct SegmentedControl {
    id: ElementId,
    options: Vec<SharedString>,
    selected: usize,
    compact: bool,
    disabled: bool,
    theme: GlassTheme,
    on_change: Option<Rc<dyn Fn(usize, &mut Window, &mut App)>>,
}

impl SegmentedControl {
    pub fn new(
        id: impl Into<ElementId>,
        options: Vec<SharedString>,
        selected: usize,
        theme: GlassTheme,
    ) -> Self {
        Self {
            id: id.into(),
            options,
            selected,
            compact: false,
            disabled: false,
            theme,
            on_change: None,
        }
    }

    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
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

impl RenderOnce for SegmentedControl {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let count = self.options.len().max(1);
        let selected = self.selected.min(count - 1);

        let anim_entity = window.use_keyed_state(
            (self.id.clone(), "seg-anim"),
            cx,
            |_, cx| SegmentedAnimState {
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
            if st.spring.step(1.0 / 60.0, 310.0, 26.0) {
                window.request_animation_frame();
            }
            let stretch = (st.spring.velocity.abs() * 0.045).min(0.32);
            (
                st.spring.value.clamp(0.0, (count - 1) as f32),
                stretch,
                st.focus_handle.clone(),
            )
        });
        let env = resolve_ui_environment(window, cx);
        let is_focused = !self.disabled && focus_handle.is_focused(window) && env.uses_desktop_focus();

        let height_f: f32 = if env.requires_touch_target() {
            44.0
        } else if self.compact {
            32.0
        } else {
            38.0
        };
        let height = px(height_f);
        let outer_r: f32 = height_f * 0.5;
        let text_size = if self.compact { px(12.0) } else { px(13.0) };
        let theme = self.theme;
        let disabled = self.disabled;
        let bg_canvas = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let outer_radius = bounds.size.height * 0.5;
                let mut outer_mat = theme.material;
                outer_mat.tint_amount = (outer_mat.tint_amount * 0.85).max(0.08);
                if disabled {
                    outer_mat = outer_mat.disabled();
                }
                paint_glass_surface(
                    window,
                    bounds,
                    Corners::all(outer_radius),
                    outer_mat,
                    None,
                    theme.mode,
                );

                // Gliding active Liquid Glass pill
                let pad = px(3.0);
                let inner_w = (bounds.size.width - pad * 2.0).max(px(1.0));
                let seg_w = inner_w / (count as f32);
                let pill_w = seg_w * (1.0 + stretch * 0.4);
                let center_x = bounds.origin.x + pad + seg_w * (pos + 0.5);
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
                pill_mat.frost = 0.22;
                pill_mat.refraction = 1.18 + stretch * 0.5;
                pill_mat.dispersion = 0.36;
                pill_mat.thickness = 14.0;
                pill_mat.rim_intensity = 1.15;
                pill_mat.tint = if theme.mode.is_dark() {
                    gpui::hsla(0.60, 0.14, 0.30, 0.60)
                } else {
                    gpui::hsla(0.0, 0.0, 1.0, 0.78)
                };
                pill_mat.tint_amount = if theme.mode.is_dark() { 0.32 } else { 0.48 };
                if disabled {
                    pill_mat = pill_mat.disabled();
                }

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

        let mut row = div()
            .id(self.id.clone())
            .relative()
            .h(height)
            .w_full()
            .px(px(3.0))
            .font_family(default_cjk_font_family())
            .flex()
            .flex_row()
            .items_center()
            .child(bg_canvas);

        if self.disabled {
            row = row.cursor(CursorStyle::Arrow);
        } else {
            row = row.track_focus(&focus_handle);
            if let Some(cb) = self.on_change.clone() {
                row = row.on_key_down(move |ev: &KeyDownEvent, window, cx| {
                    let next = match ev.keystroke.key.as_str() {
                        "left" => Some(selected.saturating_sub(1)),
                        "right" => Some((selected + 1).min(count - 1)),
                        "home" => Some(0),
                        "end" => Some(count - 1),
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

        let hover_bg = self.theme.palette.divider;
        let active_bg = self.theme.palette.track_inactive.opacity(0.65);

        for (idx, option) in self.options.into_iter().enumerate() {
            let is_selected = idx == selected;
            let mut text_color = if is_selected {
                self.theme.palette.text_primary
            } else {
                self.theme.palette.text_secondary
            };
            if self.disabled {
                text_color.a *= 0.45;
            }
            let on_change = self.on_change.clone();

            let mut item = div()
                .id((self.id.clone(), SharedString::from(format!("seg-{idx}"))))
                .relative()
                .flex_1()
                .h(px(f32::from(height) - 6.0))
                .continuous_rounded((outer_r - 3.0).max(8.0), 0.0)
                .flex()
                .items_center()
                .justify_center()
                .text_size(text_size)
                .font_weight(if is_selected {
                    gpui::FontWeight::SEMIBOLD
                } else {
                    gpui::FontWeight::MEDIUM
                })
                .text_color(text_color)
                .child(option);

            if self.disabled {
                item = item.cursor(CursorStyle::Arrow);
            } else {
                item = item
                    .cursor(CursorStyle::PointingHand)
                    .when(!is_selected, |el| {
                        el.hover(move |s| s.bg(hover_bg))
                            .active(move |s| s.bg(active_bg))
                    });
                if let Some(cb) = on_change {
                    item = item.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        cb(idx, window, cx);
                    });
                }
            }
            row = row.child(item);
        }

        if is_focused {
            row = row.child(focus_ring_overlay(outer_r, 0.0, self.theme.palette.accent));
        }

        row
    }
}
