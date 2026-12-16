use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, px,
};
use liquid_glass_engine::{GlassMaterial, glass_surface};

use crate::theme::resolve_ui_environment;
use crate::{
    GlassButton, GlassButtonSize, GlassButtonVariant, GlassIcon, GlassIconButton, GlassTheme,
    default_cjk_font_family,
};

/// Individual action descriptor inside a [`Toolbar`].
pub struct ToolbarAction {
    pub id: ElementId,
    pub icon: GlassIcon,
    pub label: Option<SharedString>,
    pub active: bool,
    pub prominent: bool,
    pub disabled: bool,
    pub on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl ToolbarAction {
    pub fn icon(id: impl Into<ElementId>, icon: GlassIcon) -> Self {
        Self {
            id: id.into(),
            icon,
            label: None,
            active: false,
            prominent: false,
            disabled: false,
            on_click: None,
        }
    }

    pub fn labeled(
        id: impl Into<ElementId>,
        icon: GlassIcon,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            icon,
            label: Some(label.into()),
            active: false,
            prominent: false,
            disabled: false,
            on_click: None,
        }
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn prominent(mut self, prominent: bool) -> Self {
        self.prominent = prominent;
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

/// Floating grouped Liquid Glass toolbar with primary action cluster and translucent divider.
#[derive(IntoElement)]
pub struct Toolbar {
    id: ElementId,
    leading: Vec<ToolbarAction>,
    trailing: Vec<ToolbarAction>,
    corner_radius_override: Option<f32>,
    theme: GlassTheme,
}

impl Toolbar {
    pub fn new(id: impl Into<ElementId>, theme: GlassTheme) -> Self {
        Self {
            id: id.into(),
            leading: Vec::new(),
            trailing: Vec::new(),
            corner_radius_override: None,
            theme,
        }
    }

    pub fn leading(mut self, actions: Vec<ToolbarAction>) -> Self {
        self.leading = actions;
        self
    }

    pub fn trailing(mut self, actions: Vec<ToolbarAction>) -> Self {
        self.trailing = actions;
        self
    }

    pub fn material(mut self, material: GlassMaterial) -> Self {
        self.theme.material = material;
        self
    }

    pub fn corner_radius(mut self, radius: f32) -> Self {
        let r = radius.max(0.0);
        self.corner_radius_override = Some(r);
        self.theme.material.corner_radius = r;
        self
    }

    pub fn corner_smoothing(mut self, smoothing: f32) -> Self {
        self.theme.material.corner_smoothing = smoothing.clamp(0.0, 1.0);
        self
    }

    fn render_action(action: ToolbarAction, mut theme: GlassTheme) -> gpui::AnyElement {
        theme.material = theme.material.without_outer_shadow();
        if let Some(label) = action.label {
            let mut btn = GlassButton::new(action.id, label, theme)
                .icon(action.icon)
                .size(GlassButtonSize::Small)
                .disabled(action.disabled)
                .variant(if action.prominent || action.active {
                    GlassButtonVariant::Prominent
                } else {
                    GlassButtonVariant::Clear
                });
            if !action.disabled
                && let Some(cb) = action.on_click
            {
                btn = btn.on_click(move |ev, w, cx| cb(ev, w, cx));
            }
            btn.into_any_element()
        } else {
            let mut btn = GlassIconButton::new(action.id, action.icon, theme)
                .size(GlassButtonSize::Small)
                .disabled(action.disabled)
                .active(action.active || action.prominent);
            if !action.disabled
                && let Some(cb) = action.on_click
            {
                btn = btn.on_click(move |ev, w, cx| cb(ev, w, cx));
            }
            btn.into_any_element()
        }
    }
}

impl RenderOnce for Toolbar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let env = resolve_ui_environment(window, cx);
        let mut bar_mat = self.theme.material;
        bar_mat.corner_radius = self
            .corner_radius_override
            .unwrap_or(if env.requires_touch_target() {
                30.0
            } else {
                24.0
            });

        let mut leading_cluster = div().flex().flex_row().items_center().gap(px(6.0));
        for action in self.leading {
            leading_cluster = leading_cluster.child(Self::render_action(action, self.theme));
        }

        let mut container = glass_surface(self.id, bar_mat, self.theme.mode)
            .p(px(8.0))
            .font_family(default_cjk_font_family())
            .flex()
            .flex_row()
            .items_center()
            .gap(px(10.0))
            .child(leading_cluster);

        if !self.trailing.is_empty() {
            let divider = div().w(px(1.0)).h(px(22.0)).bg(self.theme.palette.divider);
            let mut trailing_cluster = div().flex().flex_row().items_center().gap(px(6.0));
            for action in self.trailing {
                trailing_cluster = trailing_cluster.child(Self::render_action(action, self.theme));
            }
            container = container.child(divider).child(trailing_cluster);
        }

        container
    }
}
