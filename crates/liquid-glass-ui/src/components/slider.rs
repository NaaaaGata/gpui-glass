use std::rc::Rc;

use gpui::{
    App, Bounds, Corners, CursorStyle, DispatchPhase, ElementId, HitboxBehavior,
    InteractiveElement, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    ParentElement, Pixels, RenderOnce, SharedString, Styled, Window, canvas, div, fill, point, px,
    size,
};
use liquid_glass_engine::{GlassMaterial, paint_glass_surface};

use crate::GlassTheme;

#[derive(Clone, Copy, Default)]
struct SliderDragState {
    dragging: bool,
    hovered: bool,
}

/// Interactive horizontal Liquid Glass slider with click-to-seek, continuous pointer drag,
/// and a refracting glass lens thumb that magnifies while dragged.
#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    label: Option<SharedString>,
    value_text: Option<SharedString>,
    value: f32,
    min: f32,
    max: f32,
    disabled: bool,
    theme: GlassTheme,
    on_change: Option<Rc<dyn Fn(f32, &mut Window, &mut App)>>,
}

impl Slider {
    pub fn new(id: impl Into<ElementId>, value: f32, min: f32, max: f32, theme: GlassTheme) -> Self {
        Self {
            id: id.into(),
            label: None,
            value_text: None,
            value,
            min,
            max,
            disabled: false,
            theme,
            on_change: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn value_text(mut self, text: impl Into<SharedString>) -> Self {
        self.value_text = Some(text.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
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

    fn normalized(&self) -> f32 {
        let span = (self.max - self.min).abs().max(1e-5);
        ((self.value - self.min) / span).clamp(0.0, 1.0)
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let drag_entity = window.use_keyed_state(
            (self.id.clone(), "slider-drag"),
            cx,
            |_, _| SliderDragState::default(),
        );
        let drag_state = *drag_entity.read(cx);
        let norm = self.normalized();
        let min = self.min;
        let max = self.max;
        let disabled = self.disabled;
        let theme = self.theme;
        let on_change = self.on_change.clone();

        let track_canvas = canvas(
            |bounds, window, _| {
                let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
                hitbox
            },
            move |bounds, hitbox, window, _cx| {
                let thumb_w = if drag_state.dragging { px(30.0) } else { px(26.0) };
                let thumb_h = if drag_state.dragging { px(20.0) } else { px(18.0) };
                let track_h = px(7.0);
                let track_y = bounds.origin.y + (bounds.size.height - track_h) * 0.5;
                let usable_w = (bounds.size.width - thumb_w).max(px(1.0));
                let thumb_x = bounds.origin.x + usable_w * norm;

                // Track background
                let track_bounds = Bounds::new(
                    point(bounds.origin.x, track_y),
                    size(bounds.size.width, track_h),
                );
                window.paint_quad(
                    fill(track_bounds, theme.palette.track_inactive).corner_radii(track_h * 0.5),
                );

                // Active filled track
                let active_w = (thumb_x + thumb_w * 0.5 - bounds.origin.x).clamp(track_h, bounds.size.width);
                let active_bounds = Bounds::new(
                    point(bounds.origin.x, track_y),
                    size(active_w, track_h),
                );
                let active_color = if disabled {
                    theme.palette.accent.opacity(0.35)
                } else {
                    theme.palette.accent
                };
                window.paint_quad(fill(active_bounds, active_color).corner_radii(track_h * 0.5));

                // Liquid Glass lens thumb
                let thumb_bounds = Bounds::new(
                    point(thumb_x, bounds.origin.y + (bounds.size.height - thumb_h) * 0.5),
                    size(thumb_w, thumb_h),
                );

                let mut thumb_mat = theme.clear_material();
                thumb_mat.frost = if drag_state.dragging { 0.12 } else { 0.24 };
                thumb_mat.refraction = if drag_state.dragging { 1.45 } else { 1.15 };
                thumb_mat.dispersion = if drag_state.dragging { 0.55 } else { 0.35 };
                thumb_mat.thickness = 12.0;
                thumb_mat.rim_intensity = if drag_state.dragging || drag_state.hovered {
                    1.35
                } else {
                    1.05
                };
                thumb_mat.tint = gpui::hsla(0.0, 0.0, 1.0, 0.7);
                thumb_mat.tint_amount = if theme.mode.is_dark() { 0.18 } else { 0.34 };
                if disabled {
                    thumb_mat = thumb_mat.disabled();
                }

                paint_glass_surface(
                    window,
                    thumb_bounds,
                    Corners::all(thumb_h * 0.5),
                    thumb_mat,
                    None,
                    theme.mode,
                );

                if !disabled {
                    let compute_value = move |pos_x: Pixels| {
                        let t = ((pos_x - bounds.origin.x - thumb_w * 0.5) / usable_w)
                            .clamp(0.0, 1.0);
                        min + (max - min) * t
                    };

                    let down_hitbox = hitbox.clone();
                    let down_state = drag_entity.clone();
                    let down_cb = on_change.clone();
                    window.on_mouse_event(move |ev: &MouseDownEvent, phase, window, cx| {
                        if phase == DispatchPhase::Bubble
                            && ev.button == MouseButton::Left
                            && down_hitbox.is_hovered(window)
                        {
                            down_state.update(cx, |s, cx| {
                                s.dragging = true;
                                cx.notify();
                            });
                            if let Some(cb) = &down_cb {
                                cb(compute_value(ev.position.x), window, cx);
                            }
                            cx.stop_propagation();
                        }
                    });

                    let move_state = drag_entity.clone();
                    let move_cb = on_change.clone();
                    window.on_mouse_event(move |ev: &MouseMoveEvent, phase, window, cx| {
                        if phase != DispatchPhase::Bubble {
                            return;
                        }
                        let st = *move_state.read(cx);
                        let now_hovered = hitbox.is_hovered(window);
                        if st.hovered != now_hovered {
                            move_state.update(cx, |s, cx| {
                                s.hovered = now_hovered;
                                cx.notify();
                            });
                        }
                        if st.dragging {
                            if let Some(cb) = &move_cb {
                                cb(compute_value(ev.position.x), window, cx);
                            }
                        }
                    });

                    let up_state = drag_entity.clone();
                    window.on_mouse_event(move |ev: &MouseUpEvent, phase, _window, cx| {
                        if phase == DispatchPhase::Bubble && ev.button == MouseButton::Left {
                            if up_state.read(cx).dragging {
                                up_state.update(cx, |s, cx| {
                                    s.dragging = false;
                                    cx.notify();
                                });
                            }
                        }
                    });
                }
            },
        )
        .w_full()
        .h(px(26.0))
        .cursor(if self.disabled {
            CursorStyle::Arrow
        } else {
            CursorStyle::PointingHand
        });

        let mut container = div().id(self.id).w_full().flex().flex_col().gap(px(4.0));
        if self.label.is_some() || self.value_text.is_some() {
            let mut header = div().w_full().flex().flex_row().justify_between().items_center();
            if let Some(label) = self.label {
                header = header.child(
                    div()
                        .text_size(px(12.0))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(self.theme.palette.text_secondary)
                        .child(label),
                );
            }
            if let Some(val_txt) = self.value_text {
                header = header.child(
                    div()
                        .text_size(px(11.5))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(self.theme.palette.text_primary)
                        .child(val_txt),
                );
            }
            container = container.child(header);
        }

        container.child(track_canvas)
    }
}
