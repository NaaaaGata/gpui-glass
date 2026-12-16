use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, ElementId, InteractiveElement, IntoElement,
    MouseButton, ParentElement, RenderOnce, SharedString, StatefulInteractiveElement, Styled,
    Window, div, px,
};
use liquid_glass_geometry::{CornerRadii, CornerSmoothing, InsetEdges, StyledGeometryExt};
use smallvec::SmallVec;

use crate::icons::{GlassIcon, icon_element};
use crate::theme::{SurfacePalette, default_cjk_font_family};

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
            radii: CornerRadii::all(18.0),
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
            radii: CornerRadii::all(18.0),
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
                    .text_size(px(11.5))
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
                    .pt(px(2.0))
                    .text_size(px(11.5))
                    .text_color(self.palette.text_tertiary)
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

/// Interactive settings list row with optional concentric icon badge, title/subtitle typography,
/// and clean trailing accessory (value, chevron, pill toggle, badge, or custom control).
#[derive(IntoElement)]
pub struct SettingsRow {
    id: ElementId,
    title: SharedString,
    subtitle: Option<SharedString>,
    icon: Option<(GlassIcon, HslaColor)>,
    accessory: SettingsAccessory,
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
            background: None,
            hover_background: None,
            text_color: None,
            padding: InsetEdges::xy(16.0, 9.0),
            min_height: 46.0,
            palette,
            on_click: None,
        }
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
        let hovered_state =
            window.use_keyed_state((self.id.clone(), "row-hover"), cx, |_, _| false);
        let is_hovered = *hovered_state.read(cx);
        let clickable = self.on_click.is_some();

        let base_bg = self.background.unwrap_or(self.palette.grouped_surface_bg);
        let hover_bg = self
            .hover_background
            .unwrap_or(self.palette.grouped_surface_hover);
        let row_bg = if clickable && is_hovered {
            hover_bg
        } else {
            base_bg
        };
        let title_col = self.text_color.unwrap_or(self.palette.text_primary);

        let mut leading_and_text = div().flex().flex_row().items_center().gap(px(12.0));
        if let Some((icon, badge_col)) = self.icon {
            leading_and_text = leading_and_text.child(
                div()
                    .w(px(28.0))
                    .h(px(28.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(badge_col)
                    .continuous_rounded(7.5, CornerSmoothing::SQUIRCLE)
                    .child(icon_element(icon, px(15.0), self.palette.on_accent)),
            );
        }

        let mut text_col = div().flex().flex_col().gap(px(1.5)).child(
            div()
                .text_size(px(14.0))
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(title_col)
                .child(self.title),
        );
        if let Some(sub) = self.subtitle {
            text_col = text_col.child(
                div()
                    .text_size(px(11.5))
                    .text_color(self.palette.text_secondary)
                    .child(sub),
            );
        }
        leading_and_text = leading_and_text.child(text_col);

        let trailing = match self.accessory {
            SettingsAccessory::None => div().into_any_element(),
            SettingsAccessory::Value(val) => div()
                .text_size(px(13.5))
                .text_color(self.palette.text_secondary)
                .child(val)
                .into_any_element(),
            SettingsAccessory::Chevron => icon_element(
                GlassIcon::ChevronRight,
                px(13.0),
                self.palette.text_tertiary,
            ),
            SettingsAccessory::ValueChevron(val) => div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .text_size(px(13.5))
                        .text_color(self.palette.text_secondary)
                        .child(val),
                )
                .child(icon_element(
                    GlassIcon::ChevronRight,
                    px(13.0),
                    self.palette.text_tertiary,
                ))
                .into_any_element(),
            SettingsAccessory::Badge(text) => div()
                .px(px(8.0))
                .py(px(2.5))
                .rounded_full()
                .bg(self.palette.accent_tint)
                .text_size(px(11.5))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(self.palette.accent)
                .child(text)
                .into_any_element(),
            SettingsAccessory::Toggle { checked, on_toggle } => {
                // Clean capsule switch (no glass/shadow clutter)
                let track_bg = if checked {
                    self.palette.green
                } else {
                    self.palette.tertiary_fill
                };
                let knob_left = if checked { px(21.0) } else { px(3.0) };
                div()
                    .id((self.id.clone(), "row-toggle"))
                    .w(px(44.0))
                    .h(px(26.0))
                    .rounded_full()
                    .bg(track_bg)
                    .relative()
                    .cursor(CursorStyle::PointingHand)
                    .child(
                        div()
                            .w(px(20.0))
                            .h(px(20.0))
                            .rounded_full()
                            .bg(self.palette.on_accent)
                            .absolute()
                            .top(px(3.0))
                            .left(knob_left),
                    )
                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .on_click(move |_, window, cx| {
                        (on_toggle)(!checked, window, cx);
                    })
                    .into_any_element()
            }
            SettingsAccessory::Custom(el) => el,
        };

        let mut row = div()
            .id(self.id)
            .w_full()
            .min_h(px(self.min_height))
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

        if let Some(on_click) = self.on_click {
            row = row
                .cursor(CursorStyle::PointingHand)
                .on_hover(move |hovered, _, cx| {
                    hovered_state.update(cx, |h, _| *h = *hovered);
                })
                .on_click(move |ev, window, cx| {
                    (on_click)(ev, window, cx);
                });
        }

        row
    }
}

/// Structured grouped form section pairing a clean header, [`InsetGroupedList`] field rows,
/// and helper/validation text without decorative shadows or borders.
#[derive(IntoElement)]
pub struct FormSection {
    id: ElementId,
    title: Option<SharedString>,
    helper_text: Option<SharedString>,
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
            radii: CornerRadii::all(18.0),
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

    /// Appends a labeled key/value field row with a concentric inner field box.
    pub fn field_row(
        mut self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Self {
        let palette = self.palette;
        let inner_radius = (self.radii.max_radius() - 10.0).max(6.0);
        let row = div()
            .id(id.into())
            .w_full()
            .min_h(px(46.0))
            .px(px(16.0))
            .py(px(8.0))
            .font_family(default_cjk_font_family())
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .child(
                div()
                    .w(px(126.0))
                    .flex_shrink_0()
                    .text_size(px(13.5))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(palette.text_primary)
                    .child(label.into()),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .px(px(12.0))
                    .py(px(6.0))
                    .bg(palette.secondary_fill)
                    .continuous_rounded(inner_radius, self.smoothing)
                    .text_size(px(13.0))
                    .text_color(palette.text_secondary)
                    .child(value.into()),
            );
        self.rows.push(row.into_any_element());
        self
    }

    /// Appends a labeled interactive input row (e.g. [`crate::TextInput`]) that wraps cleanly
    /// between wide horizontal and narrow vertical layouts.
    pub fn input_row(
        mut self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        input_element: impl IntoElement,
    ) -> Self {
        let palette = self.palette;
        let row = div()
            .id(id.into())
            .w_full()
            .px(px(16.0))
            .py(px(10.0))
            .font_family(default_cjk_font_family())
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(px(10.0))
            .child(
                div()
                    .w(px(116.0))
                    .flex_shrink_0()
                    .text_size(px(13.5))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(palette.text_primary)
                    .child(label.into()),
            )
            .child(div().flex_1().min_w(px(200.0)).child(input_element));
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
            .divider_inset_left(16.0);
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
