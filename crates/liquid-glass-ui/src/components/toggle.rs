use std::rc::Rc;

use gpui::{
    App, Bounds, Corners, CursorStyle, ElementId, InteractiveElement, IntoElement, MouseButton,
    ParentElement, RenderOnce, SharedString, Styled, Window, canvas, div, fill, point, px, size,
};
use liquid_glass_engine::{GlassMaterial, SpringState, paint_glass_surface};

use crate::GlassTheme;

struct ToggleAnimState {
    spring: SpringState,
    last_on: bool,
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
            |_, _| ToggleAnimState {
                spring: SpringState::new(initial),
                last_on: self.checked,
            },
        );

        let mut progress = anim_entity.update(cx, |st, _| {
            if st.last_on != self.checked {
                st.last_on = self.checked;
                st.spring.set_target(if self.checked { 1.0 } else { 0.0 });
            }
            if st.spring.step(1.0 / 60.0, 320.0, 26.0) {
                window.request_animation_frame();
            }
            st.spring.value.clamp(0.0, 1.0)
        });
        if (progress - initial).abs() < 0.002 {
            progress = initial;
        }

        let theme = self.theme;
        let disabled = self.disabled;
        let checked = self.checked;
        let velocity_stretch = (anim_entity.read(cx).spring.velocity.abs() * 0.025).min(0.32);

        let track_w = px(56.0);
        let track_h = px(30.0);

        let switch_canvas = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let mut track_mat = theme.material;
                if checked || progress > 0.05 {
                    let accent = theme.palette.accent.opacity(0.65 * progress + 0.15);
                    track_mat = track_mat.with_tint(accent, 0.35 * progress);
                }
                if disabled {
                    track_mat = track_mat.disabled();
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

                // Subtle active track glow fill
                if progress > 0.02 {
                    let fill_color = theme.palette.accent.opacity(0.42 * progress);
                    window.paint_quad(gpui::fill(bounds, fill_color).corner_radii(bounds.size.height * 0.5));
                }

                // Liquid Glass thumb that stretches along travel direction during spring motion
                let pad = px(3.0);
                let thumb_h = bounds.size.height - pad * 2.0;
                let base_thumb_w = thumb_h + px(6.0);
                let thumb_w = base_thumb_w * (1.0 + velocity_stretch);
                let travel = (bounds.size.width - pad * 2.0 - thumb_w).max(px(0.0));
                let thumb_x = bounds.origin.x + pad + travel * progress;
                let thumb_bounds = Bounds::new(
                    point(thumb_x, bounds.origin.y + pad),
                    size(thumb_w, thumb_h),
                );

                let mut thumb_mat = theme.clear_material();
                thumb_mat.frost = 0.18;
                thumb_mat.refraction = 1.35 + velocity_stretch * 0.6;
                thumb_mat.dispersion = 0.45;
                thumb_mat.rim_intensity = 1.25;
                thumb_mat.thickness = 12.0;
                thumb_mat.tint = gpui::hsla(0.0, 0.0, 1.0, 0.72);
                thumb_mat.tint_amount = if theme.mode.is_dark() { 0.22 } else { 0.42 };
                if disabled {
                    thumb_mat = thumb_mat.disabled();
                }

                // Subtle crisp core under thumb so it reads clearly at rest and stretches optically
                window.paint_quad(
                    fill(thumb_bounds, gpui::hsla(0.0, 0.0, 1.0, if theme.mode.is_dark() { 0.20 } else { 0.48 }))
                        .corner_radii(thumb_h * 0.5),
                );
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

        let mut row = div()
            .id(self.id)
            .flex()
            .flex_row()
            .items_center()
            .gap(px(10.0))
            .child(switch_canvas);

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

        if !self.disabled {
            row = row.cursor(CursorStyle::PointingHand);
            if let Some(on_change) = self.on_change {
                let next_val = !self.checked;
                row = row.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    on_change(next_val, window, cx);
                });
            }
        }

        row
    }
}
