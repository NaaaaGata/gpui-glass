use std::rc::Rc;

use gpui::{
    App, Bounds, Corners, CursorStyle, ElementId, InteractiveElement, IntoElement, MouseButton,
    ParentElement, RenderOnce, SharedString, Styled, Window, canvas, div, fill, point, px, size,
};
use liquid_glass_engine::{GlassMaterial, SpringState, paint_glass_surface};

use crate::{GlassIcon, GlassTheme, icon_element};

/// Metadata for a single tab inside [`TabBar`].
#[derive(Clone, Debug)]
pub struct TabItem {
    pub label: SharedString,
    pub icon: GlassIcon,
    pub badge: Option<SharedString>,
}

impl TabItem {
    pub fn new(label: impl Into<SharedString>, icon: GlassIcon) -> Self {
        Self {
            label: label.into(),
            icon,
            badge: None,
        }
    }

    pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.badge = Some(badge.into());
        self
    }
}

struct TabAnimState {
    spring: SpringState,
    last_selected: usize,
}

/// Floating Liquid Glass capsule tab bar with animated active glass lens and badges.
#[derive(IntoElement)]
pub struct TabBar {
    id: ElementId,
    tabs: Vec<TabItem>,
    selected: usize,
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
            theme,
            on_select: None,
        }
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
            |_, _| TabAnimState {
                spring: SpringState::new(selected as f32),
                last_selected: selected,
            },
        );

        let (pos, stretch) = anim_entity.update(cx, |st, _| {
            if st.last_selected != selected {
                st.last_selected = selected;
                st.spring.set_target(selected as f32);
            }
            if st.spring.step(1.0 / 60.0, 290.0, 25.0) {
                window.request_animation_frame();
            }
            let stretch = (st.spring.velocity.abs() * 0.05).min(0.35);
            (st.spring.value.clamp(0.0, (count - 1) as f32), stretch)
        });

        let theme = self.theme;
        let bg_canvas = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let outer_r = bounds.size.height * 0.5;
                paint_glass_surface(
                    window,
                    bounds,
                    Corners::all(outer_r),
                    theme.material,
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

                let mut pill_mat = theme.clear_material();
                pill_mat.frost = 0.20;
                pill_mat.refraction = 1.28 + stretch * 0.45;
                pill_mat.dispersion = 0.42;
                pill_mat.thickness = 16.0;
                pill_mat.rim_intensity = 1.22;
                pill_mat.tint = theme.palette.accent.opacity(0.42);
                pill_mat.tint_amount = 0.16;

                window.paint_quad(
                    fill(pill_bounds, theme.palette.accent.opacity(0.14)).corner_radii(pill_h * 0.5),
                );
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
            .h(px(58.0))
            .w_full()
            .px(px(4.0))
            .flex()
            .flex_row()
            .items_center()
            .child(bg_canvas);

        for (idx, tab) in self.tabs.into_iter().enumerate() {
            let is_selected = idx == selected;
            let color = if is_selected {
                self.theme.palette.accent
            } else {
                self.theme.palette.text_secondary
            };
            let on_select = self.on_select.clone();

            let mut label_row = div()
                .relative()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(3.0))
                .child(icon_element(tab.icon, px(18.0), color))
                .child(
                    div()
                        .text_size(px(11.0))
                        .font_weight(if is_selected {
                            gpui::FontWeight::SEMIBOLD
                        } else {
                            gpui::FontWeight::MEDIUM
                        })
                        .text_color(if is_selected {
                            self.theme.palette.text_primary
                        } else {
                            self.theme.palette.text_secondary
                        })
                        .child(tab.label),
                );

            if let Some(badge) = tab.badge {
                label_row = label_row.child(
                    div()
                        .absolute()
                        .top(px(-2.0))
                        .right(px(-14.0))
                        .px(px(5.0))
                        .py(px(1.0))
                        .rounded(px(99.0))
                        .bg(self.theme.palette.destructive)
                        .text_size(px(9.5))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(self.theme.palette.text_on_prominent)
                        .child(badge),
                );
            }

            let mut item = div()
                .id((self.id.clone(), SharedString::from(format!("tab-{idx}"))))
                .relative()
                .flex_1()
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .cursor(CursorStyle::PointingHand)
                .child(label_row);

            if let Some(cb) = on_select {
                item = item.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    cb(idx, window, cx);
                });
            }

            bar = bar.child(item);
        }

        bar
    }
}
