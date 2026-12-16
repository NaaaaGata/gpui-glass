use std::rc::Rc;

use gpui::{
    App, BorderStyle, Bounds, Corners, CursorStyle, Edges, ElementId, FocusHandle,
    InteractiveElement, IntoElement, KeyDownEvent, MouseButton, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window, canvas, div, fill, point, px, quad,
    size,
};
use liquid_glass_engine::{GlassMaterial, SpringState, paint_glass_surface};

use crate::theme::{focus_ring_overlay, resolve_ui_environment};
use crate::{GlassTheme, default_cjk_font_family};

struct ToggleAnimState {
    spring: SpringState,
    last_on: bool,
    hovered: bool,
    pressed: bool,
    focus_handle: FocusHandle,
}

/// Interactive Liquid Glass toggle switch with spring-animated refracting pill thumb.
#[derive(IntoElement)]
pub struct Toggle {
    id: ElementId,
    checked: bool,
    label: Option<SharedString>,
    disabled: bool,
    theme: GlassTheme,
    on_change: Option<Rc<dyn Fn(bool, &mut Window, &mut App)>>,
}

impl Toggle {
    pub fn new(id: impl Into<ElementId>, checked: bool, theme: GlassTheme) -> Self {
        Self {
            id: id.into(),
            checked,
            label: None,
            disabled: false,
            theme,
            on_change: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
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

impl RenderOnce for Toggle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let initial = if self.checked { 1.0 } else { 0.0 };
        let anim_entity = window.use_keyed_state(
            (self.id.clone(), "toggle-anim"),
            cx,
            |_, cx| ToggleAnimState {
                spring: SpringState::new(initial),
                last_on: self.checked,
                hovered: false,
                pressed: false,
                focus_handle: cx.focus_handle().tab_stop(true),
            },
        );

        let (mut progress, hovered, pressed, focus_handle) = anim_entity.update(cx, |st, _| {
            if st.last_on != self.checked {
                st.last_on = self.checked;
                st.spring.set_target(if self.checked { 1.0 } else { 0.0 });
            }
            if st.spring.step(1.0 / 60.0, 320.0, 26.0) {
                window.request_animation_frame();
            }
            (
                st.spring.value.clamp(0.0, 1.0),
                st.hovered,
                st.pressed,
                st.focus_handle.clone(),
            )
        });
        if (progress - initial).abs() < 0.002 {
            progress = initial;
        }
        let env = resolve_ui_environment(window, cx);
        let is_focused = !self.disabled && focus_handle.is_focused(window) && env.uses_desktop_focus();
        let is_touch = env.requires_touch_target();

        let theme = self.theme;
        let disabled = self.disabled;
        let checked = self.checked;
        let velocity_stretch = (anim_entity.read(cx).spring.velocity.abs() * 0.025).min(0.32);

        let track_w = if is_touch { px(64.0) } else { px(56.0) };
        let track_h = if is_touch { px(28.0) } else { px(30.0) };
        let hit_h = px(env.min_hit_target_px().max(30.0));

        let switch_canvas = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let mut track_mat = theme.material;
                if disabled {
                    if checked || progress > 0.05 {
                        let muted_green = theme.palette.success.opacity(0.42 * progress);
                        track_mat = track_mat.with_tint(muted_green, 0.36 * progress).disabled();
                    } else {
                        let neutral = gpui::hsla(
                            0.0,
                            0.0,
                            if theme.mode.is_dark() { 0.45 } else { 0.55 },
                            0.35,
                        );
                        track_mat = track_mat.with_tint(neutral, 0.38).disabled();
                    }
                } else {
                    if checked || progress > 0.05 {
                        let green = theme.palette.success.opacity(0.85 * progress + 0.14);
                        track_mat = track_mat.with_tint(green, 0.68 * progress);
                    }
                    if pressed {
                        track_mat = track_mat.pressed();
                    } else if hovered {
                        track_mat = track_mat.hovered();
                    }
                }

                // Glass track base
                paint_glass_surface(
                    window,
                    bounds,
                    Corners::all(bounds.size.height * 0.5),
                    track_mat,
                    None,
                    theme.mode,
                );

                // Clean semantic active track fill or crisp OFF track contrast boundary
                if progress > 0.02 {
                    let fill_color = if disabled {
                        theme.palette.success.opacity(0.32 * progress)
                    } else {
                        theme.palette.success.opacity(0.88 * progress)
                    };
                    window.paint_quad(
                        fill(bounds, fill_color).corner_radii(bounds.size.height * 0.5),
                    );
                }
                if !checked || progress < 0.5 {
                    let off_alpha = (1.0 - progress * 2.0).clamp(0.0, 1.0);
                    let mut border_col = theme.palette.text_secondary.opacity(0.62 * off_alpha);
                    if disabled {
                        border_col.a *= 0.45;
                    }
                    window.paint_quad(quad(
                        bounds,
                        Corners::all(bounds.size.height * 0.5),
                        theme.palette.track_inactive.opacity(0.45 * off_alpha),
                        Edges::all(px(1.5)),
                        border_col,
                        BorderStyle::Solid,
                    ));
                }

                // Liquid Glass thumb that stretches along travel direction during spring motion
                let pad = if is_touch { px(2.0) } else { px(3.0) };
                let thumb_h = bounds.size.height - pad * 2.0;
                let base_thumb_w = if is_touch { px(38.0) } else { thumb_h + px(6.0) };
                let thumb_w = base_thumb_w * (1.0 + velocity_stretch);
                let travel = (bounds.size.width - pad * 2.0 - thumb_w).max(px(0.0));
                let thumb_x = bounds.origin.x + pad + travel * progress;
                let thumb_bounds = Bounds::new(
                    point(thumb_x, bounds.origin.y + pad),
                    size(thumb_w, thumb_h),
                );

                let mut thumb_mat = theme.clear_material().without_outer_shadow();
                thumb_mat.frost = 0.18;
                thumb_mat.refraction = 1.35 + velocity_stretch * 0.6;
                thumb_mat.dispersion = 0.45;
                thumb_mat.rim_intensity = 1.25;
                thumb_mat.thickness = 12.0;
                thumb_mat.tint = gpui::hsla(0.0, 0.0, 1.0, 0.88);
                thumb_mat.tint_amount = if theme.mode.is_dark() { 0.46 } else { 0.64 };
                if disabled {
                    thumb_mat = thumb_mat.disabled();
                } else if pressed {
                    thumb_mat = thumb_mat.pressed();
                } else if hovered {
                    thumb_mat = thumb_mat.hovered();
                }

                // Crisp core under thumb so it reads clearly at rest and stretches optically
                let mut core_col = gpui::hsla(
                    0.0,
                    0.0,
                    1.0,
                    if theme.mode.is_dark() { 0.65 } else { 0.85 },
                );
                if disabled {
                    core_col.a *= 0.45;
                }
                window.paint_quad(fill(thumb_bounds, core_col).corner_radii(thumb_h * 0.5));
                paint_glass_surface(
                    window,
                    thumb_bounds,
                    Corners::all(thumb_h * 0.5),
                    thumb_mat,
                    None,
                    theme.mode,
                );
            },
        )
        .w(track_w)
        .h(track_h);

        let mut switch_pill = div().relative().w(track_w).h(track_h).child(switch_canvas);
        if is_focused {
            switch_pill = switch_pill.child(focus_ring_overlay(15.0, 0.0, self.theme.palette.accent));
        }

        let mut row = div()
            .id(self.id)
            .min_h(hit_h)
            .font_family(default_cjk_font_family())
            .flex()
            .flex_row()
            .items_center()
            .gap(px(10.0))
            .child(switch_pill);

        if let Some(label) = self.label {
            let fg = if self.disabled {
                self.theme.palette.text_primary.opacity(0.45)
            } else {
                self.theme.palette.text_primary
            };
            row = row.child(
                div()
                    .text_size(px(13.5))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(fg)
                    .child(label),
            );
        }

        if self.disabled {
            row = row.cursor(CursorStyle::Arrow);
        } else {
            row = row
                .cursor(CursorStyle::PointingHand)
                .track_focus(&focus_handle);

            let hover_st = anim_entity.clone();
            row = row.on_hover(move |hovered, _, cx| {
                hover_st.update(cx, |s, cx| {
                    s.hovered = *hovered;
                    if !*hovered {
                        s.pressed = false;
                    }
                    cx.notify();
                });
            });

            let down_st = anim_entity.clone();
            let on_change_click = self.on_change.clone();
            let next_val = !self.checked;
            row = row.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                down_st.update(cx, |s, cx| {
                    s.pressed = true;
                    cx.notify();
                });
                if let Some(cb) = &on_change_click {
                    cb(next_val, window, cx);
                }
            });

            let up_st = anim_entity;
            row = row.on_mouse_up(MouseButton::Left, move |_, _, cx| {
                up_st.update(cx, |s, cx| {
                    s.pressed = false;
                    cx.notify();
                });
            });

            if let Some(on_change_key) = self.on_change {
                row = row.on_key_down(move |ev: &KeyDownEvent, window, cx| {
                    if matches!(ev.keystroke.key.as_str(), "enter" | "space") {
                        on_change_key(next_val, window, cx);
                        cx.stop_propagation();
                    }
                });
            }
        }

        row
    }
}
