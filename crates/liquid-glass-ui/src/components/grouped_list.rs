use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, ElementId, Entity, FocusHandle,
    InteractiveElement, IntoElement, KeyDownEvent, MouseButton, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window, div, px, rgba,
};
use liquid_glass_geometry::{CornerRadii, CornerSmoothing, InsetEdges, StyledGeometryExt};
use smallvec::SmallVec;

use super::inputs::{GroupedInlineInput, MultilineInput, SecureInput};
use super::text_input::TextInputState;
use crate::icons::{GlassIcon, icon_element};
use crate::theme::{
    SurfacePalette, default_cjk_font_family, focus_ring_overlay, resolve_ui_environment,
};

/// Inset grouped list container.
///
/// Rounds ONLY its outer perimeter with smooth continuous corners (`clip_corners`),
/// while inner rows stay rectangular and separated by clean inset hairline dividers —
/// with zero shadows, glass effects, or decorative outer borders.
#[derive(IntoElement)]
pub struct InsetGroupedList {
    id: ElementId,
    radii: CornerRadii,
    smoothing: f32,
    divider_inset_left: f32,
    background: Option<gpui::Hsla>,
    divider_color: Option<gpui::Hsla>,
    palette: SurfacePalette,
    rows: SmallVec<[AnyElement; 8]>,
}

impl InsetGroupedList {
    pub fn new(id: impl Into<ElementId>, palette: SurfacePalette) -> Self {
        Self {
            id: id.into(),
            radii: CornerRadii::all(20.0),
            smoothing: CornerSmoothing::APPLE_CONTINUOUS,
            divider_inset_left: 16.0,
            background: None,
            divider_color: None,
            palette,
            rows: SmallVec::new(),
        }
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radii = CornerRadii::all(radius.max(0.0));
        self
    }

    pub fn corners(mut self, radii: CornerRadii) -> Self {
        self.radii = radii;
        self
    }

    pub fn smoothing(mut self, smoothing: f32) -> Self {
        self.smoothing = CornerSmoothing::clamp(smoothing);
        self
    }

    pub fn divider_inset_left(mut self, inset_px: f32) -> Self {
        self.divider_inset_left = inset_px.max(0.0);
        self
    }

    pub fn background(mut self, color: gpui::Hsla) -> Self {
        self.background = Some(color);
        self
    }

    pub fn divider_color(mut self, color: gpui::Hsla) -> Self {
        self.divider_color = Some(color);
        self
    }

    pub fn row(mut self, row: impl IntoElement) -> Self {
        self.rows.push(row.into_any_element());
        self
    }

    pub fn rows(mut self, rows: impl IntoIterator<Item = AnyElement>) -> Self {
        self.rows.extend(rows);
        self
    }
}

impl ParentElement for InsetGroupedList {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.rows.extend(elements);
    }
}

impl RenderOnce for InsetGroupedList {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let count = self.rows.len();
        let bg = self.background.unwrap_or(self.palette.grouped_surface_bg);
        let div_col = self.divider_color.unwrap_or(self.palette.divider);
        let mut list = div()
            .id(self.id)
            .w_full()
            .flex()
            .flex_col()
            .bg(bg)
            .font_family(default_cjk_font_family())
            .continuous_corners(self.radii, self.smoothing)
            .overflow_hidden()
            .clip_corners();

        for (idx, row) in self.rows.into_iter().enumerate() {
            list = list.child(row);
            if idx + 1 < count {
                list = list.child(
                    div()
                        .w_full()
                        .h(px(1.0))
                        .pl(px(self.divider_inset_left))
                        .child(div().w_full().h(px(1.0)).bg(div_col)),
                );
            }
        }
        list
    }
}

/// Settings section pairing a subtle uppercase section header, an [`InsetGroupedList`] body,
/// and an optional explanatory footer caption.
#[derive(IntoElement)]
pub struct SettingsSection {
    id: ElementId,
    header: Option<SharedString>,
    footer: Option<SharedString>,
    radii: CornerRadii,
    smoothing: f32,
    divider_inset_left: f32,
    background: Option<gpui::Hsla>,
    divider_color: Option<gpui::Hsla>,
    palette: SurfacePalette,
    rows: SmallVec<[AnyElement; 8]>,
}

impl SettingsSection {
    pub fn new(id: impl Into<ElementId>, palette: SurfacePalette) -> Self {
        Self {
            id: id.into(),
            header: None,
            footer: None,
            radii: CornerRadii::all(20.0),
            smoothing: CornerSmoothing::APPLE_CONTINUOUS,
            divider_inset_left: 16.0,
            background: None,
            divider_color: None,
            palette,
            rows: SmallVec::new(),
        }
    }

    pub fn header(mut self, header: impl Into<SharedString>) -> Self {
        self.header = Some(header.into());
        self
    }

    pub fn footer(mut self, footer: impl Into<SharedString>) -> Self {
        self.footer = Some(footer.into());
        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radii = CornerRadii::all(radius.max(0.0));
        self
    }

    pub fn corners(mut self, radii: CornerRadii) -> Self {
        self.radii = radii;
        self
    }

    pub fn smoothing(mut self, smoothing: f32) -> Self {
        self.smoothing = CornerSmoothing::clamp(smoothing);
        self
    }

    pub fn divider_inset_left(mut self, inset_px: f32) -> Self {
        self.divider_inset_left = inset_px.max(0.0);
        self
    }

    pub fn background(mut self, color: gpui::Hsla) -> Self {
        self.background = Some(color);
        self
    }

    pub fn divider_color(mut self, color: gpui::Hsla) -> Self {
        self.divider_color = Some(color);
        self
    }

    pub fn row(mut self, row: impl IntoElement) -> Self {
        self.rows.push(row.into_any_element());
        self
    }
}

impl ParentElement for SettingsSection {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.rows.extend(elements);
    }
}

impl RenderOnce for SettingsSection {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut root = div().id(self.id.clone()).w_full().flex().flex_col().gap(px(6.0));

        if let Some(header) = self.header {
            root = root.child(
                div()
                    .px(px(16.0))
                    .text_size(px(12.5))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(self.palette.text_secondary)
                    .child(header),
            );
        }

        let mut list = InsetGroupedList::new((self.id, "grouped-list"), self.palette)
            .corners(self.radii)
            .smoothing(self.smoothing)
            .divider_inset_left(self.divider_inset_left)
            .rows(self.rows);
        if let Some(bg) = self.background {
            list = list.background(bg);
        }
        if let Some(dc) = self.divider_color {
            list = list.divider_color(dc);
        }
        root = root.child(list);

        if let Some(footer) = self.footer {
            root = root.child(
                div()
                    .px(px(16.0))
                    .pt(px(1.0))
                    .text_size(px(12.0))
                    .font_weight(gpui::FontWeight::NORMAL)
                    .text_color(self.palette.text_secondary)
                    .child(footer),
            );
        }

        root
    }
}

/// Trailing accessory options supported by [`SettingsRow`].
pub enum SettingsAccessory {
    None,
    Value(SharedString),
    Chevron,
    ValueChevron(SharedString),
    Toggle {
        checked: bool,
        on_toggle: Rc<dyn Fn(bool, &mut Window, &mut App)>,
    },
    Badge(SharedString),
    Custom(AnyElement),
}

struct RowInteraction {
    hovered: bool,
    pressed: bool,
    focus_handle: FocusHandle,
}

/// Interactive settings list row with optional concentric icon badge, title/subtitle typography,
/// selected/disabled states, and clean trailing accessory (value, chevron, pill toggle, badge, or custom control).
#[derive(IntoElement)]
pub struct SettingsRow {
    id: ElementId,
    title: SharedString,
    subtitle: Option<SharedString>,
    icon: Option<(GlassIcon, HslaColor)>,
    accessory: SettingsAccessory,
    selected: bool,
    disabled: bool,
    background: Option<gpui::Hsla>,
    hover_background: Option<gpui::Hsla>,
    text_color: Option<gpui::Hsla>,
    padding: InsetEdges,
    min_height: f32,
    palette: SurfacePalette,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

type HslaColor = gpui::Hsla;

impl SettingsRow {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        palette: SurfacePalette,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            icon: None,
            accessory: SettingsAccessory::None,
            selected: false,
            disabled: false,
            background: None,
            hover_background: None,
            text_color: None,
            padding: InsetEdges::xy(16.0, 7.5),
            min_height: 42.0,
            palette,
            on_click: None,
        }
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn background(mut self, color: gpui::Hsla) -> Self {
        self.background = Some(color);
        self
    }

    pub fn hover_background(mut self, color: gpui::Hsla) -> Self {
        self.hover_background = Some(color);
        self
    }

    pub fn text_color(mut self, color: gpui::Hsla) -> Self {
        self.text_color = Some(color);
        self
    }

    pub fn padding(mut self, padding: impl Into<InsetEdges>) -> Self {
        self.padding = padding.into();
        self
    }

    pub fn min_height(mut self, min_h: f32) -> Self {
        self.min_height = min_h.max(32.0);
        self
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn icon(mut self, icon: GlassIcon, badge_color: gpui::Hsla) -> Self {
        self.icon = Some((icon, badge_color));
        self
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.accessory = SettingsAccessory::Value(value.into());
        self
    }

    pub fn chevron(mut self) -> Self {
        self.accessory = SettingsAccessory::Chevron;
        self
    }

    pub fn value_chevron(mut self, value: impl Into<SharedString>) -> Self {
        self.accessory = SettingsAccessory::ValueChevron(value.into());
        self
    }

    pub fn badge(mut self, text: impl Into<SharedString>) -> Self {
        self.accessory = SettingsAccessory::Badge(text.into());
        self
    }

    pub fn toggle(
        mut self,
        checked: bool,
        on_toggle: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.accessory = SettingsAccessory::Toggle {
            checked,
            on_toggle: Rc::new(on_toggle),
        };
        self
    }

    pub fn accessory(mut self, accessory: SettingsAccessory) -> Self {
        self.accessory = accessory;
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

impl RenderOnce for SettingsRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let interaction =
            window.use_keyed_state((self.id.clone(), "row-interaction"), cx, |_, cx| {
                RowInteraction {
                    hovered: false,
                    pressed: false,
                    focus_handle: cx.focus_handle().tab_stop(true),
                }
            });
        let (hovered, pressed, focus_handle) = {
            let s = interaction.read(cx);
            (s.hovered, s.pressed, s.focus_handle.clone())
        };
        let env = resolve_ui_environment(window, cx);
        let clickable = !self.disabled && self.on_click.is_some();
        let row_focused = clickable && focus_handle.is_focused(window) && env.uses_desktop_focus();

        let base_bg = self.background.unwrap_or(self.palette.grouped_surface_bg);
        let hover_bg = self
            .hover_background
            .unwrap_or(self.palette.grouped_surface_hover);
        let mut pressed_bg = hover_bg;
        pressed_bg.l = if self.palette.mode.is_dark() {
            (pressed_bg.l + 0.04).min(0.95)
        } else {
            (pressed_bg.l - 0.04).max(0.05)
        };
        let row_bg = if self.disabled {
            base_bg
        } else if self.selected {
            self.palette.accent_tint
        } else if clickable && pressed {
            pressed_bg
        } else if clickable && hovered {
            hover_bg
        } else {
            base_bg
        };
        let title_col = if self.disabled {
            self.palette.text_tertiary
        } else {
            self.text_color.unwrap_or(self.palette.text_primary)
        };
        let subtitle_col = if self.disabled {
            self.palette.text_tertiary
        } else {
            self.palette.text_secondary
        };

        let mut leading_and_text = div().flex().flex_row().items_center().gap(px(12.0));
        if let Some((icon, badge_col)) = self.icon {
            let mut icon_bg = badge_col;
            if self.disabled {
                icon_bg.a *= 0.45;
            }
            let icon_fg = SurfacePalette::contrasting_foreground_over(icon_bg, base_bg);
            leading_and_text = leading_and_text.child(
                div()
                    .w(px(28.0))
                    .h(px(28.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(icon_bg)
                    .continuous_rounded(7.5, CornerSmoothing::SQUIRCLE)
                    .child(icon_element(icon, px(15.0), icon_fg)),
            );
        }

        let mut text_col = div().flex().flex_col().gap(px(2.0)).child(
            div()
                .text_size(px(15.0))
                .font_weight(gpui::FontWeight::NORMAL)
                .text_color(title_col)
                .child(self.title),
        );
        if let Some(sub) = self.subtitle {
            text_col = text_col.child(
                div()
                    .text_size(px(12.5))
                    .font_weight(gpui::FontWeight::NORMAL)
                    .text_color(subtitle_col)
                    .child(sub),
            );
        }
        leading_and_text = leading_and_text.child(text_col);

        let value_col = if self.disabled {
            self.palette.text_tertiary
        } else {
            self.palette.text_secondary
        };
        let chevron_col = if self.disabled {
            self.palette.text_tertiary
        } else {
            self.palette.text_secondary
        };

        let trailing = match self.accessory {
            SettingsAccessory::None => div().into_any_element(),
            SettingsAccessory::Value(val) => div()
                .text_size(px(15.0))
                .font_weight(gpui::FontWeight::NORMAL)
                .text_color(value_col)
                .child(val)
                .into_any_element(),
            SettingsAccessory::Chevron => {
                icon_element(GlassIcon::ChevronRight, px(13.0), chevron_col)
            }
            SettingsAccessory::ValueChevron(val) => div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .text_size(px(15.0))
                        .font_weight(gpui::FontWeight::NORMAL)
                        .text_color(value_col)
                        .child(val),
                )
                .child(icon_element(GlassIcon::ChevronRight, px(13.0), chevron_col))
                .into_any_element(),
            SettingsAccessory::Badge(text) => div()
                .px(px(8.0))
                .py(px(2.5))
                .rounded_full()
                .bg(self.palette.accent_tint)
                .text_size(px(11.5))
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(if self.disabled {
                    self.palette.text_tertiary
                } else {
                    self.palette.accent
                })
                .child(text)
                .into_any_element(),
            SettingsAccessory::Toggle { checked, on_toggle } => {
                let toggle_fh = window
                    .use_keyed_state((self.id.clone(), "row-toggle-focus"), cx, |_, cx| {
                        cx.focus_handle().tab_stop(true)
                    })
                    .read(cx)
                    .clone();
                let toggle_focused =
                    !self.disabled && toggle_fh.is_focused(window) && env.uses_desktop_focus();
                let toggle_hit_h = env.min_hit_target_px();

                // Clean 48x28 capsule switch with 24x24 crisp white knob (no glass/shadow clutter)
                let mut track_bg = if self.disabled {
                    self.palette.tertiary_fill
                } else if checked {
                    self.palette.green
                } else {
                    self.palette.tertiary_fill
                };
                let mut track_border = if checked && !self.disabled {
                    self.palette.green
                } else if self.disabled {
                    self.palette.text_tertiary.opacity(0.35)
                } else {
                    self.palette.text_secondary.opacity(0.65)
                };
                let mut knob_bg = gpui::Hsla::from(rgba(0xFFFFFFFF));
                if self.disabled {
                    track_bg.a *= 0.45;
                    track_border.a *= 0.45;
                    knob_bg.a *= 0.65;
                }
                let knob_left = if checked { px(21.0) } else { px(1.5) };
                let mut switch_pill = div()
                    .w(px(48.0))
                    .h(px(28.0))
                    .rounded_full()
                    .bg(track_bg)
                    .border(px(1.5))
                    .border_color(track_border)
                    .relative()
                    .child(
                        div()
                            .w(px(22.0))
                            .h(px(22.0))
                            .rounded_full()
                            .bg(knob_bg)
                            .absolute()
                            .top(px(1.5))
                            .left(knob_left),
                    );
                if toggle_focused {
                    switch_pill = switch_pill.child(focus_ring_overlay(
                        14.0,
                        0.0,
                        self.palette.accent,
                    ));
                }
                let mut switch = div()
                    .id((self.id.clone(), "row-toggle"))
                    .min_w(px(48.0))
                    .min_h(px(toggle_hit_h))
                    .flex()
                    .items_center()
                    .justify_end()
                    .cursor(if self.disabled {
                        CursorStyle::Arrow
                    } else {
                        CursorStyle::PointingHand
                    })
                    .child(switch_pill);
                if !self.disabled {
                    let key_toggle = on_toggle.clone();
                    switch = switch
                        .track_focus(&toggle_fh)
                        .on_key_down(move |ev: &KeyDownEvent, window, cx| {
                            if matches!(ev.keystroke.key.as_str(), "enter" | "space") {
                                key_toggle(!checked, window, cx);
                                cx.stop_propagation();
                            }
                        })
                        .on_mouse_down(MouseButton::Left, |_, _, cx| {
                            cx.stop_propagation();
                        })
                        .on_click(move |_, window, cx| {
                            (on_toggle)(!checked, window, cx);
                        });
                }
                switch.into_any_element()
            }
            SettingsAccessory::Custom(el) => el,
        };

        let min_row_h = self.min_height.max(env.min_hit_target_px());
        let mut row = div()
            .id(self.id)
            .relative()
            .w_full()
            .min_h(px(min_row_h))
            .pt(px(self.padding.top))
            .pr(px(self.padding.right))
            .pb(px(self.padding.bottom))
            .pl(px(self.padding.left))
            .bg(row_bg)
            .font_family(default_cjk_font_family())
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .child(leading_and_text)
            .child(trailing);

        if row_focused {
            row = row.border(px(2.0)).border_color(self.palette.accent);
        }

        if self.disabled {
            row = row.cursor(CursorStyle::Arrow);
        } else if let Some(on_click) = self.on_click {
            let hover_setter = interaction.clone();
            let down_setter = interaction.clone();
            let up_setter = interaction;
            let key_cb = on_click.clone();
            row = row
                .cursor(CursorStyle::PointingHand)
                .track_focus(&focus_handle)
                .on_key_down(move |ev: &KeyDownEvent, window, cx| {
                    if matches!(ev.keystroke.key.as_str(), "enter" | "space") {
                        key_cb(&ClickEvent::default(), window, cx);
                        cx.stop_propagation();
                    }
                })
                .on_hover(move |hovered, _, cx| {
                    hover_setter.update(cx, |s, _| s.hovered = *hovered);
                })
                .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                    down_setter.update(cx, |s, _| s.pressed = true);
                })
                .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                    up_setter.update(cx, |s, _| s.pressed = false);
                })
                .on_click(move |ev, window, cx| {
                    (on_click)(ev, window, cx);
                });
        }

        row
    }
}

/// Row layout mode for [`FormSection`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FormLayout {
    /// Wide/desktop inline label (`label_width`) paired horizontally with a borderless input.
    #[default]
    Horizontal,
    /// Mobile-native stacked layout with a subtle secondary label directly above the input.
    Stacked,
}

/// Structured grouped form section pairing a clean header, [`InsetGroupedList`] field rows,
/// and helper/validation text without decorative shadows or borders.
#[derive(IntoElement)]
pub struct FormSection {
    id: ElementId,
    title: Option<SharedString>,
    helper_text: Option<SharedString>,
    layout: FormLayout,
    label_width: f32,
    divider_inset_left: f32,
    radii: CornerRadii,
    smoothing: f32,
    background: Option<gpui::Hsla>,
    divider_color: Option<gpui::Hsla>,
    palette: SurfacePalette,
    rows: SmallVec<[AnyElement; 8]>,
}

impl FormSection {
    pub fn new(id: impl Into<ElementId>, palette: SurfacePalette) -> Self {
        Self {
            id: id.into(),
            title: None,
            helper_text: None,
            layout: FormLayout::Horizontal,
            label_width: 112.0,
            divider_inset_left: 16.0,
            radii: CornerRadii::all(20.0),
            smoothing: CornerSmoothing::APPLE_CONTINUOUS,
            background: None,
            divider_color: None,
            palette,
            rows: SmallVec::new(),
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn helper_text(mut self, text: impl Into<SharedString>) -> Self {
        self.helper_text = Some(text.into());
        self
    }

    pub fn layout(mut self, layout: FormLayout) -> Self {
        self.layout = layout;
        self
    }

    pub fn stacked(mut self, stacked: bool) -> Self {
        self.layout = if stacked {
            FormLayout::Stacked
        } else {
            FormLayout::Horizontal
        };
        self
    }

    pub fn label_width(mut self, width_px: f32) -> Self {
        self.label_width = width_px.max(64.0);
        self
    }

    pub fn divider_inset_left(mut self, inset_px: f32) -> Self {
        self.divider_inset_left = inset_px.max(0.0);
        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radii = CornerRadii::all(radius.max(0.0));
        self
    }

    pub fn corners(mut self, radii: CornerRadii) -> Self {
        self.radii = radii;
        self
    }

    pub fn smoothing(mut self, smoothing: f32) -> Self {
        self.smoothing = CornerSmoothing::clamp(smoothing);
        self
    }

    pub fn background(mut self, color: gpui::Hsla) -> Self {
        self.background = Some(color);
        self
    }

    pub fn divider_color(mut self, color: gpui::Hsla) -> Self {
        self.divider_color = Some(color);
        self
    }

    /// Appends a clean, borderless read-only key/value field row respecting [`FormLayout`].
    pub fn field_row(
        mut self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Self {
        let palette = self.palette;
        let row = match self.layout {
            FormLayout::Horizontal => div()
                .id(id.into())
                .w_full()
                .min_h(px(38.0))
                .px(px(16.0))
                .py(px(5.0))
                .font_family(default_cjk_font_family())
                .flex()
                .flex_row()
                .items_center()
                .gap(px(16.0))
                .child(
                    div()
                        .w(px(self.label_width))
                        .flex_shrink_0()
                        .text_size(px(15.0))
                        .font_weight(gpui::FontWeight::NORMAL)
                        .text_color(palette.text_primary)
                        .child(label.into()),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(px(15.0))
                        .font_weight(gpui::FontWeight::NORMAL)
                        .text_color(palette.text_secondary)
                        .child(value.into()),
                ),
            FormLayout::Stacked => div()
                .id(id.into())
                .w_full()
                .px(px(16.0))
                .py(px(10.0))
                .font_family(default_cjk_font_family())
                .flex()
                .flex_col()
                .gap(px(3.0))
                .child(
                    div()
                        .text_size(px(12.0))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(palette.text_secondary)
                        .child(label.into()),
                )
                .child(
                    div()
                        .w_full()
                        .text_size(px(15.0))
                        .font_weight(gpui::FontWeight::NORMAL)
                        .text_color(palette.text_secondary)
                        .child(value.into()),
                ),
        };
        self.rows.push(row.into_any_element());
        self
    }

    /// Appends a labeled interactive input row (e.g. borderless [`crate::TextInput`]) using
    /// either inline desktop alignment (`Horizontal`) or mobile stacked layout (`Stacked`).
    pub fn input_row(
        mut self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        input_element: impl IntoElement,
    ) -> Self {
        let palette = self.palette;
        let row = match self.layout {
            FormLayout::Horizontal => div()
                .id(id.into())
                .w_full()
                .min_h(px(38.0))
                .px(px(16.0))
                .py(px(5.0))
                .font_family(default_cjk_font_family())
                .flex()
                .flex_row()
                .items_center()
                .gap(px(16.0))
                .child(
                    div()
                        .w(px(self.label_width))
                        .flex_shrink_0()
                        .text_size(px(15.0))
                        .font_weight(gpui::FontWeight::NORMAL)
                        .text_color(palette.text_primary)
                        .child(label.into()),
                )
                .child(div().flex_1().min_w_0().child(input_element)),
            FormLayout::Stacked => div()
                .id(id.into())
                .w_full()
                .px(px(16.0))
                .py(px(9.0))
                .font_family(default_cjk_font_family())
                .flex()
                .flex_col()
                .gap(px(3.0))
                .child(
                    div()
                        .text_size(px(12.0))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(palette.text_secondary)
                        .child(label.into()),
                )
                .child(div().w_full().child(input_element)),
        };
        self.rows.push(row.into_any_element());
        self
    }

    /// Appends a borderless [`GroupedInlineInput`] row inside this grouped form section,
    /// inheriting the section's `layout` (`Horizontal` / `Stacked`), `label_width`, and `palette`.
    pub fn inline_input(
        mut self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: Entity<TextInputState>,
        placeholder: impl Into<SharedString>,
    ) -> Self {
        let field = GroupedInlineInput::new(id, label, state, self.palette)
            .layout(self.layout)
            .label_width(self.label_width)
            .placeholder(placeholder);
        self.rows.push(field.into_any_element());
        self
    }

    /// Appends a borderless [`SecureInput`] row inside this grouped form section.
    pub fn secure_input(
        mut self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: Entity<TextInputState>,
        placeholder: impl Into<SharedString>,
    ) -> Self {
        let field = SecureInput::grouped(id, label, state, self.palette)
            .layout(self.layout)
            .label_width(self.label_width)
            .placeholder(placeholder);
        self.rows.push(field.into_any_element());
        self
    }

    /// Appends a borderless [`MultilineInput`] row inside this grouped form section,
    /// respecting the section's `layout` (`Horizontal` / `Stacked`) and `label_width`.
    pub fn multiline_input(
        mut self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        state: Entity<TextInputState>,
        placeholder: impl Into<SharedString>,
    ) -> Self {
        let area = MultilineInput::new(id, state, self.palette)
            .layout(self.layout)
            .label_width(self.label_width)
            .label(label)
            .placeholder(placeholder);
        self.rows.push(area.into_any_element());
        self
    }

    /// Appends a full-width input or content row (ideal for standalone bio / notes text areas).
    pub fn full_width_row(
        mut self,
        id: impl Into<ElementId>,
        content: impl IntoElement,
    ) -> Self {
        let row = div()
            .id(id.into())
            .w_full()
            .px(px(16.0))
            .py(px(8.0))
            .font_family(default_cjk_font_family())
            .child(content);
        self.rows.push(row.into_any_element());
        self
    }

    /// Appends an arbitrary custom form row element.
    pub fn row(mut self, row: impl IntoElement) -> Self {
        self.rows.push(row.into_any_element());
        self
    }
}

impl ParentElement for FormSection {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.rows.extend(elements);
    }
}

impl RenderOnce for FormSection {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut section = SettingsSection::new(self.id, self.palette)
            .corners(self.radii)
            .smoothing(self.smoothing)
            .divider_inset_left(self.divider_inset_left);
        if let Some(bg) = self.background {
            section = section.background(bg);
        }
        if let Some(dc) = self.divider_color {
            section = section.divider_color(dc);
        }
        if let Some(t) = self.title {
            section = section.header(t);
        }
        if let Some(h) = self.helper_text {
            section = section.footer(h);
        }
        for row in self.rows {
            section = section.row(row);
        }
        section
    }
}
