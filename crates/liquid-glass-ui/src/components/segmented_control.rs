use std::rc::Rc;

use gpui::{
    App, Bounds, Corners, CursorStyle, ElementId, InteractiveElement, IntoElement, MouseButton,
    ParentElement, RenderOnce, SharedString, Styled, Window, canvas, div, point, px, size,
};
use liquid_glass_engine::{GlassMaterial, SpringState, paint_glass_surface};

use crate::GlassTheme;

struct SegmentedAnimState {
    spring: SpringState,
    last_selected: usize,
}

/// Multi-segment Liquid Glass capsule with a spring-animated gliding & stretching active pill.
#[derive(IntoElement)]
pub struct SegmentedControl {
    id: ElementId,
    options: Vec<SharedString>,
    selected: usize,
    compact: bool,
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
            theme,
            on_change: None,
        }
    }

    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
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
            |_, _| SegmentedAnimState {
                spring: SpringState::new(selected as f32),
                last_selected: selected,
            },
        );

        let (pos, stretch) = anim_entity.update(cx, |st, _| {
            if st.last_selected != selected {
                st.last_selected = selected;
                st.spring.set_target(selected as f32);
            }
            if st.spring.step(1.0 / 60.0, 310.0, 26.0) {
                window.request_animation_frame();
            }
            let stretch = (st.spring.velocity.abs() * 0.045).min(0.32);
            (st.spring.value.clamp(0.0, (count - 1) as f32), stretch)
        });

        let height = if self.compact { px(32.0) } else { px(38.0) };
        let text_size = if self.compact { px(12.0) } else { px(13.0) };
        let theme = self.theme;
        let bg_canvas = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let outer_radius = bounds.size.height * 0.5;
                let mut outer_mat = theme.material;
                outer_mat.tint_amount = (outer_mat.tint_amount * 0.85).max(0.08);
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

                let mut pill_mat = theme.clear_material();
                pill_mat.frost = 0.22;
                pill_mat.refraction = 1.18 + stretch * 0.5;
                pill_mat.dispersion = 0.36;
                pill_mat.thickness = 14.0;
                pill_mat.rim_intensity = 1.15;
                pill_mat.tint = if theme.mode.is_dark() {
                    gpui::hsla(0.58, 0.22, 0.90, 0.45)
                } else {
                    gpui::hsla(0.0, 0.0, 1.0, 0.72)
                };
                pill_mat.tint_amount = if theme.mode.is_dark() { 0.22 } else { 0.38 };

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
            .flex()
            .flex_row()
            .items_center()
            .child(bg_canvas);

        for (idx, option) in self.options.into_iter().enumerate() {
            let is_selected = idx == selected;
            let text_color = if is_selected {
                self.theme.palette.text_primary
            } else {
                self.theme.palette.text_secondary
            };
            let on_change = self.on_change.clone();

            let mut item = div()
                .id((self.id.clone(), SharedString::from(format!("seg-{idx}"))))
                .relative()
                .flex_1()
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .cursor(CursorStyle::PointingHand)
                .text_size(text_size)
                .font_weight(if is_selected {
                    gpui::FontWeight::SEMIBOLD
                } else {
                    gpui::FontWeight::MEDIUM
                })
                .text_color(text_color)
                .child(option);

            if let Some(cb) = on_change {
                item = item.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    cb(idx, window, cx);
                });
            }
            row = row.child(item);
        }

        row
    }
}
