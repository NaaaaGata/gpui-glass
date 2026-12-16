use std::ops::Range;
use std::rc::Rc;

use gpui::{
    App, AvailableSpace, Bounds, ClipboardItem, Context, CursorStyle, Element, ElementId,
    ElementInputHandler, Entity, EntityInputHandler, FocusHandle, Focusable, GlobalElementId,
    Hsla, InspectorElementId, InteractiveElement, IntoElement, KeyBinding, LayoutId, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, PaintQuad, ParentElement, Pixels, Point,
    RenderOnce, SharedString, Style, Styled, TextAlign, TextRun, UTF16Selection, UnderlineStyle,
    Window, WrappedLine, actions, div, fill, font, point, px, relative, size,
};
use liquid_glass_geometry::{
    ConcentricContext, CornerRadii, CornerSmoothing, InsetEdges, StyledGeometryExt, UiEnvironment,
    ViewportClass, viewport_from_width,
};
use unicode_segmentation::UnicodeSegmentation;

use crate::theme::{SurfacePalette, default_cjk_font_family, resolve_ui_environment};

actions!(
    gpui_glass_text_input,
    [
        Backspace,
        Delete,
        Left,
        Right,
        Up,
        Down,
        SelectLeft,
        SelectRight,
        SelectAll,
        Home,
        End,
        Enter,
        Paste,
        Cut,
        Copy,
    ]
);

/// Key context string attached to [`TextInput`] elements.
pub const TEXT_INPUT_KEY_CONTEXT: &str = "GpuiGlassTextInput";

/// Registers keyboard bindings for [`TextInput`] editing, selection, clipboard, and IME.
///
/// Called automatically by `gpui_glass::init(cx)`.
pub fn bind_text_input_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("backspace", Backspace, Some(TEXT_INPUT_KEY_CONTEXT)),
        KeyBinding::new("delete", Delete, Some(TEXT_INPUT_KEY_CONTEXT)),
        KeyBinding::new("left", Left, Some(TEXT_INPUT_KEY_CONTEXT)),
        KeyBinding::new("right", Right, Some(TEXT_INPUT_KEY_CONTEXT)),
        KeyBinding::new("up", Up, Some(TEXT_INPUT_KEY_CONTEXT)),
        KeyBinding::new("down", Down, Some(TEXT_INPUT_KEY_CONTEXT)),
        KeyBinding::new("shift-left", SelectLeft, Some(TEXT_INPUT_KEY_CONTEXT)),
        KeyBinding::new("shift-right", SelectRight, Some(TEXT_INPUT_KEY_CONTEXT)),
        KeyBinding::new("home", Home, Some(TEXT_INPUT_KEY_CONTEXT)),
        KeyBinding::new("end", End, Some(TEXT_INPUT_KEY_CONTEXT)),
        KeyBinding::new("enter", Enter, Some(TEXT_INPUT_KEY_CONTEXT)),
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-a", SelectAll, Some(TEXT_INPUT_KEY_CONTEXT)),
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-v", Paste, Some(TEXT_INPUT_KEY_CONTEXT)),
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-c", Copy, Some(TEXT_INPUT_KEY_CONTEXT)),
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-x", Cut, Some(TEXT_INPUT_KEY_CONTEXT)),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-a", SelectAll, Some(TEXT_INPUT_KEY_CONTEXT)),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-v", Paste, Some(TEXT_INPUT_KEY_CONTEXT)),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-c", Copy, Some(TEXT_INPUT_KEY_CONTEXT)),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-x", Cut, Some(TEXT_INPUT_KEY_CONTEXT)),
    ]);
}

#[derive(Clone)]
struct ShapedParagraph {
    line: WrappedLine,
    byte_range: Range<usize>,
    top_offset: Pixels,
    height: Pixels,
}

const BULLET_UTF8_LEN: usize = '•'.len_utf8();

fn mask_text_for_display(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * BULLET_UTF8_LEN);
    for g in text.graphemes(true) {
        if g == "\n" || g == "\r\n" {
            out.push('\n');
        } else {
            out.push('•');
        }
    }
    out
}

fn content_byte_to_display_byte(text: &str, content_byte: usize, masked: bool) -> usize {
    let clamped = content_byte.min(text.len());
    if !masked {
        return clamped;
    }
    let mut disp = 0usize;
    for (idx, g) in text.grapheme_indices(true) {
        if clamped <= idx {
            break;
        }
        let step = if g == "\n" || g == "\r\n" {
            1
        } else {
            BULLET_UTF8_LEN
        };
        if clamped >= idx + g.len() {
            disp += step;
        } else {
            disp += step;
            break;
        }
    }
    disp
}

fn display_byte_to_content_byte(text: &str, disp_byte: usize, masked: bool) -> usize {
    if !masked {
        let mut idx = disp_byte.min(text.len());
        while idx > 0 && !text.is_char_boundary(idx) {
            idx -= 1;
        }
        return idx;
    }
    let mut disp = 0usize;
    for (idx, g) in text.grapheme_indices(true) {
        if disp >= disp_byte {
            return idx;
        }
        let step = if g == "\n" || g == "\r\n" {
            1
        } else {
            BULLET_UTF8_LEN
        };
        let next_disp = disp + step;
        if disp_byte < next_disp {
            return if disp_byte - disp <= next_disp - disp_byte {
                idx
            } else {
                idx + g.len()
            };
        }
        disp = next_disp;
    }
    text.len()
}

/// Stateful controller for [`TextInput`], supporting full Japanese/CJK IME composition,
/// multi-line or single-line text, UTF-16 native platform bridges, and grapheme-safe
/// cursor/selection editing without holding any application business logic.
pub struct TextInputState {
    focus_handle: FocusHandle,
    content: SharedString,
    multiline: bool,
    selected_range: Range<usize>,
    selection_reversed: bool,
    marked_range: Option<Range<usize>>,
    last_paragraphs: Vec<ShapedParagraph>,
    last_bounds: Option<Bounds<Pixels>>,
    last_line_height: Pixels,
    last_masked: bool,
    is_selecting: bool,
    on_change: Option<Rc<dyn Fn(&str, &mut Window, &mut App)>>,
}

impl Focusable for TextInputState {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl TextInputState {
    /// Creates an empty single-line input state.
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self::with_value(cx, "")
    }

    /// Creates an input state initialized with `value`.
    pub fn with_value(cx: &mut Context<Self>, value: impl Into<SharedString>) -> Self {
        let content: SharedString = value.into();
        let len = content.len();
        Self {
            focus_handle: cx.focus_handle(),
            content,
            multiline: false,
            selected_range: len..len,
            selection_reversed: false,
            marked_range: None,
            last_paragraphs: Vec::new(),
            last_bounds: None,
            last_line_height: px(20.0),
            last_masked: false,
            is_selecting: false,
            on_change: None,
        }
    }

    /// Enables or disables multiline wrapping and newline insertion via `Enter`.
    pub fn multiline(mut self, multiline: bool) -> Self {
        self.multiline = multiline;
        self
    }

    /// Registers a callback invoked whenever committed text changes.
    pub fn on_change(
        mut self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Returns the current text content.
    #[inline]
    pub fn value(&self) -> &str {
        &self.content
    }

    /// Programmatically replaces the text content and moves the caret to the end.
    pub fn set_value(&mut self, value: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.content = value.into();
        let end = self.content.len();
        self.selected_range = end..end;
        self.selection_reversed = false;
        self.marked_range = None;
        cx.notify();
    }

    /// Clears the text content, notifies IME/change listeners, and keeps focus ready.
    pub fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.content.is_empty() && self.marked_range.is_none() {
            return;
        }
        self.content = "".into();
        self.selected_range = 0..0;
        self.selection_reversed = false;
        self.marked_range = None;
        window.notify_text_input_changed(&self.focus_handle);
        if let Some(cb) = &self.on_change {
            cb("", window, cx);
        }
        cx.notify();
    }

    pub fn is_multiline(&self) -> bool {
        self.multiline
    }

    fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    fn move_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        let clamped = self.clamp_char_boundary(offset);
        self.selected_range = clamped..clamped;
        self.selection_reversed = false;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn select_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        let offset = self.clamp_char_boundary(offset);
        if self.selection_reversed {
            self.selected_range.start = offset;
        } else {
            self.selected_range.end = offset;
        }
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn clamp_char_boundary(&self, offset: usize) -> usize {
        let mut clamped = offset.min(self.content.len());
        while clamped > 0 && !self.content.is_char_boundary(clamped) {
            clamped -= 1;
        }
        clamped
    }

    fn previous_boundary(&self, offset: usize) -> usize {
        let offset = self.clamp_char_boundary(offset);
        self.content
            .grapheme_indices(true)
            .rev()
            .find_map(|(idx, _)| (idx < offset).then_some(idx))
            .unwrap_or(0)
    }

    fn next_boundary(&self, offset: usize) -> usize {
        let offset = self.clamp_char_boundary(offset);
        self.content
            .grapheme_indices(true)
            .find_map(|(idx, _)| (idx > offset).then_some(idx))
            .unwrap_or(self.content.len())
    }

    pub fn offset_from_utf16(&self, utf16_offset: usize) -> usize {
        let mut utf8_offset = 0;
        let mut utf16_count = 0;
        for ch in self.content.chars() {
            if utf16_count >= utf16_offset {
                break;
            }
            utf16_count += ch.len_utf16();
            utf8_offset += ch.len_utf8();
        }
        utf8_offset
    }

    pub fn offset_to_utf16(&self, utf8_offset: usize) -> usize {
        let clamped = self.clamp_char_boundary(utf8_offset);
        self.content[..clamped].encode_utf16().count()
    }

    fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }

    fn range_from_utf16(&self, range_utf16: &Range<usize>) -> Range<usize> {
        self.offset_from_utf16(range_utf16.start)..self.offset_from_utf16(range_utf16.end)
    }

    fn index_for_mouse_position(&self, pos: Point<Pixels>) -> usize {
        let Some(bounds) = self.last_bounds else {
            return self.content.len();
        };
        if self.content.is_empty() || self.last_paragraphs.is_empty() {
            return 0;
        }
        if pos.y < bounds.top() {
            return 0;
        }
        let local_x = (pos.x - bounds.left()).max(Pixels::ZERO);
        let local_y = pos.y - bounds.top();
        let line_h = self.last_line_height;

        for para in &self.last_paragraphs {
            if local_y <= para.top_offset + para.height {
                let rel = point(local_x, (local_y - para.top_offset).max(Pixels::ZERO));
                let local_idx = para
                    .line
                    .closest_index_for_position(rel, line_h)
                    .unwrap_or_else(|e| e);
                return display_byte_to_content_byte(
                    &self.content,
                    para.byte_range.start + local_idx,
                    self.last_masked,
                );
            }
        }
        self.content.len()
    }

    fn position_for_byte_index(&self, byte_index: usize) -> Option<Point<Pixels>> {
        let clamped = self.clamp_char_boundary(byte_index);
        let idx = content_byte_to_display_byte(&self.content, clamped, self.last_masked);
        for para in &self.last_paragraphs {
            if idx >= para.byte_range.start && idx <= para.byte_range.end {
                let local_idx = idx - para.byte_range.start;
                if let Some(p) = para.line.position_for_index(local_idx, self.last_line_height) {
                    return Some(point(p.x, para.top_offset + p.y));
                }
            }
        }
        self.last_paragraphs.last().map(|p| {
            let bottom_y = p.top_offset + (p.height - self.last_line_height).max(Pixels::ZERO);
            point(Pixels::ZERO, bottom_y)
        })
    }

    fn backspace(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            let prev = self.previous_boundary(self.cursor_offset());
            if prev == self.cursor_offset() {
                window.play_system_bell();
                return;
            }
            self.select_to(prev, window, cx);
        }
        self.replace_text_in_range(None, "", window, cx);
    }

    fn delete(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            let next = self.next_boundary(self.cursor_offset());
            if next == self.cursor_offset() {
                window.play_system_bell();
                return;
            }
            self.select_to(next, window, cx);
        }
        self.replace_text_in_range(None, "", window, cx);
    }

    fn left(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.previous_boundary(self.cursor_offset()), window, cx);
        } else {
            self.move_to(self.selected_range.start, window, cx);
        }
    }

    fn right(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.next_boundary(self.cursor_offset()), window, cx);
        } else {
            self.move_to(self.selected_range.end, window, cx);
        }
    }

    fn move_vertical(&mut self, delta_lines: f32, window: &mut Window, cx: &mut Context<Self>) {
        if !self.multiline {
            if delta_lines < 0.0 {
                self.home(window, cx);
            } else {
                self.end(window, cx);
            }
            return;
        }
        let Some(bounds) = self.last_bounds else {
            return;
        };
        let cursor = self.cursor_offset();
        let Some(cur_pos) = self.position_for_byte_index(cursor) else {
            return;
        };
        let lh = self.last_line_height.max(px(16.0));
        let target_y = cur_pos.y + lh * (0.5 + delta_lines);
        if target_y < Pixels::ZERO {
            self.move_to(0, window, cx);
            return;
        }
        let target_pt = point(bounds.left() + cur_pos.x, bounds.top() + target_y);
        let next_idx = self.index_for_mouse_position(target_pt);
        self.move_to(next_idx, window, cx);
    }

    fn up(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.move_vertical(-1.0, window, cx);
    }

    fn down(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.move_vertical(1.0, window, cx);
    }

    fn select_left(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.previous_boundary(self.cursor_offset()), window, cx);
    }

    fn select_right(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.next_boundary(self.cursor_offset()), window, cx);
    }

    fn select_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(0, window, cx);
        self.select_to(self.content.len(), window, cx);
    }

    fn home(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(0, window, cx);
    }

    fn end(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.content.len(), window, cx);
    }

    fn enter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.multiline && self.marked_range.is_none() {
            self.replace_text_in_range(None, "\n", window, cx);
        }
    }

    fn copy(&self, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
        }
    }

    fn cut(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() {
            self.copy(cx);
            self.replace_text_in_range(None, "", window, cx);
        }
    }

    fn paste(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            let normalized = if self.multiline {
                text
            } else {
                text.replace(['\r', '\n'], " ")
            };
            self.replace_text_in_range(None, &normalized, window, cx);
        }
    }

    fn on_mouse_down(&mut self, ev: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus_handle, cx);
        window.request_virtual_keyboard();
        self.is_selecting = true;
        let idx = self.index_for_mouse_position(ev.position);
        if ev.modifiers.shift {
            self.select_to(idx, window, cx);
        } else {
            self.move_to(idx, window, cx);
        }
    }

    fn on_mouse_move(&mut self, ev: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_selecting {
            let idx = self.index_for_mouse_position(ev.position);
            self.select_to(idx, window, cx);
        }
    }

    fn on_mouse_up(&mut self, _ev: &MouseUpEvent, _window: &mut Window, _cx: &mut Context<Self>) {
        self.is_selecting = false;
    }

    fn notify_change(&self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(cb) = self.on_change.clone() {
            let text = self.content.clone();
            cb(&text, window, cx);
        }
    }
}

impl EntityInputHandler for TextInputState {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        adjusted_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.range_from_utf16(&range_utf16);
        adjusted_range.replace(self.range_to_utf16(&range));
        Some(self.content[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range_to_utf16(&self.selected_range),
            reversed: self.selection_reversed,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.marked_range
            .as_ref()
            .map(|r| self.range_to_utf16(r))
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.marked_range = None;
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|r| self.range_from_utf16(r))
            .or_else(|| self.marked_range.clone())
            .unwrap_or_else(|| self.selected_range.clone());

        let sanitized = if self.multiline {
            new_text.to_owned()
        } else {
            new_text.replace(['\r', '\n'], " ")
        };

        let mut next = String::with_capacity(
            self.content.len() - (range.end - range.start) + sanitized.len(),
        );
        next.push_str(&self.content[..range.start]);
        next.push_str(&sanitized);
        next.push_str(&self.content[range.end..]);

        self.content = next.into();
        let caret = range.start + sanitized.len();
        self.selected_range = caret..caret;
        self.selection_reversed = false;
        self.marked_range = None;

        window.notify_text_input_changed(&self.focus_handle);
        self.notify_change(window, cx);
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|r| self.range_from_utf16(r))
            .or_else(|| self.marked_range.clone())
            .unwrap_or_else(|| self.selected_range.clone());

        let mut next = String::with_capacity(
            self.content.len() - (range.end - range.start) + new_text.len(),
        );
        next.push_str(&self.content[..range.start]);
        next.push_str(new_text);
        next.push_str(&self.content[range.end..]);

        self.content = next.into();
        self.marked_range = if new_text.is_empty() {
            None
        } else {
            Some(range.start..range.start + new_text.len())
        };

        let insertion_utf16 = self.offset_to_utf16(range.start);
        let inserted_len_utf16 = new_text.encode_utf16().count();
        self.selected_range = new_selected_range_utf16
            .map(|sel| {
                self.range_from_utf16(
                    &(insertion_utf16 + sel.start.min(inserted_len_utf16)
                        ..insertion_utf16 + sel.end.min(inserted_len_utf16)),
                )
            })
            .unwrap_or_else(|| {
                let end = range.start + new_text.len();
                end..end
            });
        self.selection_reversed = false;

        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let range = self.range_from_utf16(&range_utf16);
        let start = self.position_for_byte_index(range.start)?;
        let end = self.position_for_byte_index(range.end)?;
        let lh = self.last_line_height;
        Some(Bounds::from_corners(
            point(bounds.left() + start.x, bounds.top() + start.y),
            point(bounds.left() + end.x.max(start.x + px(1.0)), bounds.top() + end.y + lh),
        ))
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        let idx = self.index_for_mouse_position(point);
        Some(self.offset_to_utf16(idx))
    }

    fn set_selected_text_range(
        &mut self,
        range_utf16: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selected_range = self.range_from_utf16(&range_utf16);
        self.selection_reversed = false;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn text_length_utf16(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.content.encode_utf16().count())
    }
}

/// Visual presentation style for [`TextInput`].
///
/// Defaults to [`TextInputVariant::Borderless`] so fields integrate cleanly inside
/// grouped list rows without heavy boxes or thick borders.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextInputVariant {
    #[default]
    Borderless,
    Filled,
    Outlined,
}

/// Keyboard/viewport focus presentation policy for borderless and standalone inputs.
///
/// Mobile interfaces omit decorative underlines on focus (`CaretOnly`), whereas desktop
/// interfaces can display a subtle accessible indicator (`DesktopAccessible`) without
/// restoring legacy mobile underline bars.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputFocusStyle {
    /// Caret-only focus (Apple mobile / compact-width convention: zero underline, zero box).
    CaretOnly,
    /// Desktop keyboard-accessible focus cue while keeping borderless inputs clean.
    DesktopAccessible,
    /// Resolves `CaretOnly` vs `DesktopAccessible` from [`UiEnvironment::uses_desktop_focus`].
    #[default]
    Adaptive,
}

impl InputFocusStyle {
    /// Legacy fallback that infers compact vs desktop focus from `window` width.
    #[deprecated(note = "Use resolves_desktop_focus_in_env(resolve_ui_environment(window, cx))")]
    pub fn resolves_desktop_focus(self, window: &Window) -> bool {
        match self {
            Self::CaretOnly => false,
            Self::DesktopAccessible => true,
            Self::Adaptive => {
                viewport_from_width(f32::from(window.viewport_size().width))
                    != ViewportClass::Compact
            }
        }
    }

    /// Resolves whether a desktop accessible focus indicator should be shown for `env`.
    pub fn resolves_desktop_focus_in_env(self, env: UiEnvironment) -> bool {
        match self {
            Self::CaretOnly => false,
            Self::DesktopAccessible => true,
            Self::Adaptive => env.uses_desktop_focus(),
        }
    }
}

/// Customizable Japanese/IME-ready text input component built on Continuous Geometry.
///
/// Works seamlessly in both Geometry-only mode and Liquid Glass builds, with full
/// per-instance overrides for variant, corner radius, smoothing, padding, colors, size,
/// disabled state, and typography.
#[derive(IntoElement)]
pub struct TextInput {
    id: ElementId,
    state: Entity<TextInputState>,
    placeholder: SharedString,
    variant: TextInputVariant,
    focus_style: InputFocusStyle,
    secure: bool,
    suppress_inline_focus_cue: bool,
    disabled: bool,
    radii: CornerRadii,
    smoothing: f32,
    padding_override: Option<InsetEdges>,
    background: Option<Hsla>,
    border_color: Option<Hsla>,
    focus_ring_color: Option<Hsla>,
    text_color: Option<Hsla>,
    placeholder_color: Option<Hsla>,
    height: Option<f32>,
    min_height: Option<f32>,
    font_size: f32,
    font_family: SharedString,
    error: Option<SharedString>,
    palette: SurfacePalette,
}

impl TextInput {
    /// Creates a new [`TextInput`] backed by `state` and themed with `palette`.
    /// Uses [`TextInputVariant::Borderless`] by default for clean grouped-row integration.
    pub fn new(
        id: impl Into<ElementId>,
        state: Entity<TextInputState>,
        palette: SurfacePalette,
    ) -> Self {
        Self {
            id: id.into(),
            state,
            placeholder: "".into(),
            variant: TextInputVariant::Borderless,
            focus_style: InputFocusStyle::Adaptive,
            secure: false,
            suppress_inline_focus_cue: false,
            disabled: false,
            radii: CornerRadii::all(12.0),
            smoothing: CornerSmoothing::APPLE_CONTINUOUS,
            padding_override: None,
            background: None,
            border_color: None,
            focus_ring_color: None,
            text_color: None,
            placeholder_color: None,
            height: None,
            min_height: None,
            font_size: 15.0,
            font_family: default_cjk_font_family().into(),
            error: None,
            palette,
        }
    }

    /// Creates a borderless [`TextInput`] tailored for grouped list rows.
    pub fn borderless(
        id: impl Into<ElementId>,
        state: Entity<TextInputState>,
        palette: SurfacePalette,
    ) -> Self {
        Self::new(id, state, palette).variant(TextInputVariant::Borderless)
    }

    /// Creates a tonal filled [`TextInput`] for standalone search bars or standalone forms.
    pub fn filled(
        id: impl Into<ElementId>,
        state: Entity<TextInputState>,
        palette: SurfacePalette,
    ) -> Self {
        Self::new(id, state, palette).variant(TextInputVariant::Filled)
    }

    /// Creates a hairline-outlined [`TextInput`].
    pub fn outlined(
        id: impl Into<ElementId>,
        state: Entity<TextInputState>,
        palette: SurfacePalette,
    ) -> Self {
        Self::new(id, state, palette).variant(TextInputVariant::Outlined)
    }

    pub fn variant(mut self, variant: TextInputVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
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

    /// Applies corner radii and smoothing derived from an enclosing [`ConcentricContext`].
    pub fn concentric(mut self, ctx: &ConcentricContext) -> Self {
        self.radii = ctx.radii;
        self.smoothing = ctx.smoothing;
        self
    }

    pub fn padding(mut self, padding: impl Into<InsetEdges>) -> Self {
        self.padding_override = Some(padding.into());
        self
    }

    pub fn background(mut self, color: Hsla) -> Self {
        self.background = Some(color);
        self
    }

    pub fn border_color(mut self, color: Hsla) -> Self {
        self.border_color = Some(color);
        self
    }

    pub fn focus_ring_color(mut self, color: Hsla) -> Self {
        self.focus_ring_color = Some(color);
        self
    }

    pub fn text_color(mut self, color: Hsla) -> Self {
        self.text_color = Some(color);
        self
    }

    pub fn placeholder_color(mut self, color: Hsla) -> Self {
        self.placeholder_color = Some(color);
        self
    }

    pub fn height(mut self, height_px: f32) -> Self {
        self.height = Some(height_px.max(28.0));
        self
    }

    pub fn min_height(mut self, height_px: f32) -> Self {
        self.min_height = Some(height_px.max(28.0));
        self
    }

    pub fn font_size(mut self, size_px: f32) -> Self {
        self.font_size = size_px.max(10.0);
        self
    }

    pub fn font_family(mut self, family: impl Into<SharedString>) -> Self {
        self.font_family = family.into();
        self
    }

    pub fn error(mut self, error: Option<SharedString>) -> Self {
        self.error = error;
        self
    }

    pub fn error_message(mut self, message: impl Into<SharedString>) -> Self {
        self.error = Some(message.into());
        self
    }

    /// Masks rendered text with `•` bullets while preserving cursor/selection and editing semantics.
    pub fn secure(mut self, secure: bool) -> Self {
        self.secure = secure;
        self
    }

    /// Configures focus cue policy across mobile (`CaretOnly`) and desktop (`DesktopAccessible`).
    pub fn focus_style(mut self, style: InputFocusStyle) -> Self {
        self.focus_style = style;
        self
    }

    /// Suppresses the inline borderless focus cue bar when an outer container (such as
    /// [`StandaloneInput`](crate::components::StandaloneInput) or
    /// [`SearchField`](crate::components::SearchField)) already renders desktop focus styling.
    pub fn suppress_inline_focus_cue(mut self, suppress: bool) -> Self {
        self.suppress_inline_focus_cue = suppress;
        self
    }
}

struct TextCanvasPrepaint {
    paragraphs: Vec<ShapedParagraph>,
    cursor: Option<PaintQuad>,
    selections: Vec<PaintQuad>,
    line_height: Pixels,
}

struct TextInputCanvasElement {
    state: Entity<TextInputState>,
    placeholder: SharedString,
    text_color: Hsla,
    placeholder_color: Hsla,
    cursor_color: Hsla,
    selection_color: Hsla,
    font_size: Pixels,
    font_family: SharedString,
    line_height: Pixels,
    multiline: bool,
    secure: bool,
    disabled: bool,
}

impl Element for TextInputCanvasElement {
    type RequestLayoutState = ();
    type PrepaintState = TextCanvasPrepaint;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.size.width = relative(1.0).into();
        if !self.multiline {
            style.size.height = self.line_height.into();
            return (window.request_layout(style, [], cx), ());
        }

        let content = self.state.read(cx).content.clone();
        let display_text: SharedString = if content.is_empty() {
            self.placeholder.clone()
        } else if self.secure {
            mask_text_for_display(&content).into()
        } else {
            content
        };
        let font_family = self.font_family.clone();
        let font_size = self.font_size;
        let line_height = self.line_height;
        let layout_id = window.request_measured_layout(style, move |known, avail, window, _| {
            let width_px = match (known.width, avail.width) {
                (Some(w), _) => w.max(px(40.0)),
                (None, AvailableSpace::Definite(w)) => w.max(px(40.0)),
                _ => px(320.0),
            };
            let base_font = font(font_family.clone());
            let mut total_h = Pixels::ZERO;
            for para_str in display_text.split('\n') {
                if para_str.is_empty() {
                    total_h += line_height;
                } else {
                    let run = [TextRun {
                        len: para_str.len(),
                        font: base_font.clone(),
                        color: Hsla::black(),
                        background_color: None,
                        underline: None,
                        strikethrough: None,
                    }];
                    let shaped = window
                        .text_system()
                        .shape_text(
                            SharedString::from(para_str.to_owned()),
                            font_size,
                            &run,
                            Some(width_px),
                            None,
                        )
                        .ok()
                        .and_then(|mut lines| lines.drain(..).next())
                        .unwrap_or_default();
                    total_h += shaped.size(line_height).height.max(line_height);
                }
            }
            size(width_px, total_h.max(line_height * 2.0))
        });
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let state = self.state.read(cx);
        let content = state.content.clone();
        let masked = self.secure;
        let selected_range = content_byte_to_display_byte(&content, state.selected_range.start, masked)
            ..content_byte_to_display_byte(&content, state.selected_range.end, masked);
        let marked_range = state.marked_range.as_ref().map(|r| {
            content_byte_to_display_byte(&content, r.start, masked)
                ..content_byte_to_display_byte(&content, r.end, masked)
        });
        let cursor_idx = content_byte_to_display_byte(&content, state.cursor_offset(), masked);
        let line_height = self.line_height;

        let is_empty = content.is_empty();
        let display_text: SharedString = if is_empty {
            self.placeholder.clone()
        } else if masked {
            mask_text_for_display(&content).into()
        } else {
            content.clone()
        };
        let active_color = if is_empty {
            self.placeholder_color
        } else {
            self.text_color
        };

        let base_font = font(self.font_family.clone());
        let base_run = TextRun {
            len: 0,
            font: base_font,
            color: active_color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };

        let wrap_width = if self.multiline {
            Some(bounds.size.width.max(px(40.0)))
        } else {
            None
        };

        let mut paragraphs = Vec::new();
        let mut byte_cursor = 0usize;
        let mut y_offset = Pixels::ZERO;

        for para_str in display_text.split('\n') {
            let para_start = byte_cursor;
            let para_end = para_start + para_str.len();
            byte_cursor = para_end + 1; // +1 skips '\n'

            let para_runs: Vec<TextRun> = if let Some(marked) = (!is_empty).then_some(marked_range.as_ref()).flatten() {
                let m_start = marked.start.max(para_start).min(para_end);
                let m_end = marked.end.max(para_start).min(para_end);
                if m_start < m_end {
                    let mut v = Vec::with_capacity(3);
                    if m_start > para_start {
                        v.push(TextRun {
                            len: m_start - para_start,
                            ..base_run.clone()
                        });
                    }
                    v.push(TextRun {
                        len: m_end - m_start,
                        underline: Some(UnderlineStyle {
                            color: Some(active_color),
                            thickness: px(1.4),
                            wavy: false,
                        }),
                        ..base_run.clone()
                    });
                    if para_end > m_end {
                        v.push(TextRun {
                            len: para_end - m_end,
                            ..base_run.clone()
                        });
                    }
                    v
                } else {
                    vec![TextRun {
                        len: para_str.len().max(1),
                        ..base_run.clone()
                    }]
                }
            } else {
                vec![TextRun {
                    len: para_str.len().max(1),
                    ..base_run.clone()
                }]
            };

            let shaped = window
                .text_system()
                .shape_text(
                    SharedString::from(para_str.to_owned()),
                    self.font_size,
                    &para_runs,
                    wrap_width,
                    None,
                )
                .ok()
                .and_then(|mut lines| lines.drain(..).next())
                .unwrap_or_default();

            let h = if para_str.is_empty() {
                line_height
            } else {
                shaped.size(line_height).height.max(line_height)
            };

            paragraphs.push(ShapedParagraph {
                line: shaped,
                byte_range: para_start..para_end,
                top_offset: y_offset,
                height: h,
            });
            y_offset += h;
        }

        let pos_for = |idx: usize| -> Point<Pixels> {
            if is_empty {
                return point(Pixels::ZERO, Pixels::ZERO);
            }
            for para in &paragraphs {
                if idx >= para.byte_range.start && idx <= para.byte_range.end {
                    let local = idx - para.byte_range.start;
                    if let Some(p) = para.line.position_for_index(local, line_height) {
                        return point(p.x, para.top_offset + p.y);
                    }
                }
            }
            point(Pixels::ZERO, Pixels::ZERO)
        };

        let mut selections = Vec::new();
        let cursor = if selected_range.is_empty() || is_empty {
            let cp = pos_for(cursor_idx);
            Some(fill(
                Bounds::new(
                    point(bounds.left() + cp.x, bounds.top() + cp.y),
                    size(px(1.8), line_height),
                ),
                self.cursor_color,
            ))
        } else {
            for para in &paragraphs {
                let s = selected_range.start.max(para.byte_range.start);
                let e = selected_range.end.min(para.byte_range.end);
                if s < e {
                    let p0 = para
                        .line
                        .position_for_index(s - para.byte_range.start, line_height)
                        .unwrap_or_default();
                    let p1 = para
                        .line
                        .position_for_index(e - para.byte_range.start, line_height)
                        .unwrap_or_default();
                    if (f32::from(p0.y) - f32::from(p1.y)).abs() < 0.5 {
                        selections.push(fill(
                            Bounds::from_corners(
                                point(bounds.left() + p0.x, bounds.top() + para.top_offset + p0.y),
                                point(
                                    bounds.left() + p1.x,
                                    bounds.top() + para.top_offset + p1.y + line_height,
                                ),
                            ),
                            self.selection_color,
                        ));
                    } else {
                        // Start line remainder + full end segment highlight
                        selections.push(fill(
                            Bounds::from_corners(
                                point(bounds.left() + p0.x, bounds.top() + para.top_offset + p0.y),
                                point(bounds.right(), bounds.top() + para.top_offset + p0.y + line_height),
                            ),
                            self.selection_color,
                        ));
                        selections.push(fill(
                            Bounds::from_corners(
                                point(bounds.left(), bounds.top() + para.top_offset + p1.y),
                                point(
                                    bounds.left() + p1.x,
                                    bounds.top() + para.top_offset + p1.y + line_height,
                                ),
                            ),
                            self.selection_color,
                        ));
                    }
                }
            }
            None
        };

        TextCanvasPrepaint {
            paragraphs,
            cursor,
            selections,
            line_height,
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus_handle = self.state.read(cx).focus_handle.clone();
        if !self.disabled {
            window.handle_input(
                &focus_handle,
                ElementInputHandler::new(bounds, self.state.clone()),
                cx,
            );
        }

        for sel in prepaint.selections.drain(..) {
            window.paint_quad(sel);
        }

        let is_empty = self.state.read(cx).content.is_empty();
        for para in &prepaint.paragraphs {
            if is_empty || !para.line.text.is_empty() {
                let _ = para.line.paint(
                    point(bounds.left(), bounds.top() + para.top_offset),
                    prepaint.line_height,
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                );
            }
        }

        if !self.disabled
            && focus_handle.is_focused(window)
            && let Some(cursor) = prepaint.cursor.take()
        {
            window.paint_quad(cursor);
        }

        let stored = std::mem::take(&mut prepaint.paragraphs);
        let lh = prepaint.line_height;
        let masked = self.secure;
        self.state.update(cx, |s, _| {
            s.last_paragraphs = stored;
            s.last_bounds = Some(bounds);
            s.last_line_height = lh;
            s.last_masked = masked;
        });
    }
}

impl RenderOnce for TextInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let env = resolve_ui_environment(window, cx);
        let state_read = self.state.read(cx);
        let focus_handle = state_read.focus_handle.clone();
        let multiline = state_read.multiline;
        let is_focused = !self.disabled && focus_handle.is_focused(window);

        let padding = self.padding_override.unwrap_or(match self.variant {
            TextInputVariant::Borderless => InsetEdges::new(2.0, 0.0, 2.0, 0.0),
            TextInputVariant::Filled | TextInputVariant::Outlined => InsetEdges::xy(12.0, 9.0),
        });
        let use_desktop_focus = self.focus_style.resolves_desktop_focus_in_env(env);
        let has_error = !self.disabled && self.error.is_some();
        let focus_col = if has_error {
            self.palette.red
        } else {
            self.focus_ring_color.unwrap_or(self.palette.accent)
        };
        let text_col = if self.disabled {
            self.palette.text_tertiary
        } else {
            self.text_color.unwrap_or(self.palette.text_primary)
        };
        let placeholder_col = self.placeholder_color.unwrap_or(self.palette.text_tertiary);
        let cursor_col = focus_col;
        let selection_col = self.palette.accent_tint;
        let line_height = px((self.font_size * 1.45).round());

        let mut container = div()
            .id(self.id)
            .w_full()
            .pt(px(padding.top))
            .pr(px(padding.right))
            .pb(px(padding.bottom))
            .pl(px(padding.left))
            .flex()
            .items_center()
            .cursor(if self.disabled {
                CursorStyle::Arrow
            } else {
                CursorStyle::IBeam
            });

        match self.variant {
            TextInputVariant::Borderless => {
                if let Some(bg) = self.background {
                    container = container.bg(bg);
                }
                if is_focused && use_desktop_focus && !self.suppress_inline_focus_cue {
                    let cue_h = (self.font_size + 4.0).clamp(16.0, 22.0);
                    let cue_left = if padding.left >= 8.0 { -6.0 } else { -5.0 };
                    let cue = div()
                        .absolute()
                        .left(px(cue_left))
                        .top(px((f32::from(line_height) - cue_h) * 0.5 + padding.top))
                        .w(px(2.0))
                        .h(px(cue_h))
                        .continuous_rounded(1.0, 0.0)
                        .bg(focus_col);
                    container = container.relative().child(cue);
                }
            }
            TextInputVariant::Filled => {
                let bg = self.background.unwrap_or(self.palette.secondary_fill);
                container = container
                    .bg(bg)
                    .continuous_corners(self.radii, self.smoothing)
                    .overflow_hidden()
                    .clip_corners();
                if has_error {
                    container = container.border(px(1.5)).border_color(self.palette.red);
                } else if is_focused && use_desktop_focus {
                    container = container.border(px(1.5)).border_color(focus_col);
                } else if let Some(bc) = self.border_color {
                    container = container.border(px(1.0)).border_color(bc);
                }
            }
            TextInputVariant::Outlined => {
                let bg = self.background.unwrap_or(self.palette.grouped_surface_bg);
                let (border_w, border_col) = if has_error {
                    (1.5, self.palette.red)
                } else if is_focused && use_desktop_focus {
                    (1.5, focus_col)
                } else {
                    (
                        1.0,
                        self.border_color.unwrap_or(self.palette.hairline_border),
                    )
                };
                container = container
                    .bg(bg)
                    .border(px(border_w))
                    .border_color(border_col)
                    .continuous_corners(self.radii, self.smoothing)
                    .overflow_hidden()
                    .clip_corners();
            }
        }

        if !self.disabled {
            let state_bs = self.state.clone();
            let state_del = self.state.clone();
            let state_l = self.state.clone();
            let state_r = self.state.clone();
            let state_u = self.state.clone();
            let state_d = self.state.clone();
            let state_sl = self.state.clone();
            let state_sr = self.state.clone();
            let state_sa = self.state.clone();
            let state_h = self.state.clone();
            let state_e = self.state.clone();
            let state_ent = self.state.clone();
            let state_p = self.state.clone();
            let state_x = self.state.clone();
            let state_c = self.state.clone();
            let state_md = self.state.clone();
            let state_mm = self.state.clone();
            let state_mu = self.state.clone();

            container = container
                .key_context(TEXT_INPUT_KEY_CONTEXT)
                .track_focus(&focus_handle)
                .on_action(move |_: &Backspace, w, cx| {
                    state_bs.update(cx, |s, cx| s.backspace(w, cx))
                })
                .on_action(move |_: &Delete, w, cx| state_del.update(cx, |s, cx| s.delete(w, cx)))
                .on_action(move |_: &Left, w, cx| state_l.update(cx, |s, cx| s.left(w, cx)))
                .on_action(move |_: &Right, w, cx| state_r.update(cx, |s, cx| s.right(w, cx)))
                .on_action(move |_: &Up, w, cx| state_u.update(cx, |s, cx| s.up(w, cx)))
                .on_action(move |_: &Down, w, cx| state_d.update(cx, |s, cx| s.down(w, cx)))
                .on_action(move |_: &SelectLeft, w, cx| {
                    state_sl.update(cx, |s, cx| s.select_left(w, cx))
                })
                .on_action(move |_: &SelectRight, w, cx| {
                    state_sr.update(cx, |s, cx| s.select_right(w, cx))
                })
                .on_action(move |_: &SelectAll, w, cx| {
                    state_sa.update(cx, |s, cx| s.select_all(w, cx))
                })
                .on_action(move |_: &Home, w, cx| state_h.update(cx, |s, cx| s.home(w, cx)))
                .on_action(move |_: &End, w, cx| state_e.update(cx, |s, cx| s.end(w, cx)))
                .on_action(move |_: &Enter, w, cx| state_ent.update(cx, |s, cx| s.enter(w, cx)))
                .on_action(move |_: &Paste, w, cx| state_p.update(cx, |s, cx| s.paste(w, cx)))
                .on_action(move |_: &Cut, w, cx| state_x.update(cx, |s, cx| s.cut(w, cx)))
                .on_action(move |_: &Copy, _, cx| state_c.update(cx, |s, cx| s.copy(cx)))
                .on_mouse_down(MouseButton::Left, move |ev, w, cx| {
                    state_md.update(cx, |s, cx| s.on_mouse_down(ev, w, cx));
                })
                .on_mouse_move(move |ev, w, cx| {
                    state_mm.update(cx, |s, cx| s.on_mouse_move(ev, w, cx));
                })
                .on_mouse_up(MouseButton::Left, move |ev, w, cx| {
                    state_mu.update(cx, |s, cx| s.on_mouse_up(ev, w, cx));
                });
        }

        let min_hit = env.min_hit_target_px();
        if let Some(h) = self.height {
            let eff_h = match self.variant {
                TextInputVariant::Borderless => h,
                TextInputVariant::Filled | TextInputVariant::Outlined => h.max(min_hit),
            };
            container = container.h(px(eff_h));
        } else {
            let default_min_h = match self.variant {
                TextInputVariant::Borderless => {
                    if multiline {
                        44.0
                    } else {
                        24.0
                    }
                }
                TextInputVariant::Filled | TextInputVariant::Outlined => {
                    if multiline {
                        84.0
                    } else if env.requires_touch_target() {
                        44.0
                    } else {
                        40.0
                    }
                }
            };
            let min_h = match self.variant {
                TextInputVariant::Borderless => self.min_height.unwrap_or(default_min_h),
                TextInputVariant::Filled | TextInputVariant::Outlined => {
                    self.min_height.unwrap_or(default_min_h).max(min_hit)
                }
            };
            container = container.min_h(px(min_h));
        }

        let field = container.child(TextInputCanvasElement {
            state: self.state,
            placeholder: self.placeholder,
            text_color: text_col,
            placeholder_color: placeholder_col,
            cursor_color: cursor_col,
            selection_color: selection_col,
            font_size: px(self.font_size),
            font_family: self.font_family,
            line_height,
            multiline,
            secure: self.secure,
            disabled: self.disabled,
        });

        if !self.disabled
            && let Some(err) = self.error
            && !err.is_empty()
        {
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(field)
                .child(
                    div()
                        .px(px(4.0))
                        .text_size(px(12.0))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .font_family(default_cjk_font_family())
                        .text_color(self.palette.red)
                        .child(format!("⚠ {err}")),
                )
                .into_any_element()
        } else {
            field.into_any_element()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::AppContext;

    #[test]
    fn utf16_and_grapheme_boundaries_handle_japanese_and_emoji() {
        let s = "山田 太郎 🌸";
        // Verify UTF-16 length matches UTF-16 code units across multi-byte CJK + surrogate emoji
        let mut utf8 = 0;
        let mut utf16 = 0;
        for ch in s.chars() {
            utf8 += ch.len_utf8();
            utf16 += ch.len_utf16();
        }
        assert_eq!(utf8, s.len());
        // 4 kanji (4 * 1) + 2 spaces (2 * 1) + 1 emoji (2 UTF-16 units) = 8
        assert_eq!(utf16, 8);
        let graphemes: Vec<&str> = s.graphemes(true).collect();
        assert_eq!(graphemes, ["山", "田", " ", "太", "郎", " ", "🌸"]);
    }

    struct TestInputHost {
        state: Entity<TextInputState>,
        palette: SurfacePalette,
    }

    impl gpui::Render for TestInputHost {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .w(px(360.0))
                .p(px(12.0))
                .child(TextInput::new("test-ime-input", self.state.clone(), self.palette))
        }
    }

    #[gpui::test]
    fn japanese_ime_compose_convert_and_commit(cx: &mut gpui::TestAppContext) {
        let committed = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let committed_cb = committed.clone();

        let (view, cx) = cx.add_window_view(|_, cx| {
            let state = cx.new(|cx| {
                TextInputState::new(cx).on_change(move |text, _, _| {
                    committed_cb.borrow_mut().push(text.to_owned());
                })
            });
            TestInputHost {
                state,
                palette: SurfacePalette::default(),
            }
        });
        cx.run_until_parked();

        let input_state = view.read_with(cx, |host, _| host.state.clone());

        // 1. Live Hiragana preedit ("にほんご") via macOS IME marked text
        input_state.update_in(cx, |st, window, cx| {
            st.replace_and_mark_text_in_range(None, "にほんご", Some(4..4), window, cx);
            assert_eq!(st.value(), "にほんご");
            assert_eq!(st.marked_text_range(window, cx), Some(0..4));
            assert_eq!(st.text_length_utf16(window, cx), Some(4));
            assert!(
                committed.borrow().is_empty(),
                "uncommitted IME preedit must not prematurely fire on_change"
            );
        });
        cx.run_until_parked();

        // 2. Kana-kanji candidate conversion ("にほんご" -> "日本語") & bounds lookup
        input_state.update_in(cx, |st, window, cx| {
            st.replace_and_mark_text_in_range(None, "日本語", Some(3..3), window, cx);
            assert_eq!(st.value(), "日本語");
            assert_eq!(st.marked_text_range(window, cx), Some(0..3));
            assert_eq!(st.text_length_utf16(window, cx), Some(3));
        });
        cx.run_until_parked();

        input_state.update_in(cx, |st, window, cx| {
            let bounds = st.last_bounds.expect("input element painted with bounds");
            let rect = st
                .bounds_for_range(0..3, bounds, window, cx)
                .expect("IME candidate window bounds available for Japanese preedit");
            assert!(f32::from(rect.size.width) > 0.0);
        });

        // 3. IME commit ("日本語") clears marked_range and fires on_change
        input_state.update_in(cx, |st, window, cx| {
            st.replace_text_in_range(None, "日本語", window, cx);
            assert_eq!(st.value(), "日本語");
            assert_eq!(st.marked_text_range(window, cx), None);
            assert_eq!(
                st.selected_text_range(false, window, cx).map(|s| s.range),
                Some(3..3)
            );
        });
        assert_eq!(committed.borrow().as_slice(), &["日本語"]);
    }

    #[gpui::test]
    fn japanese_mid_string_ime_edit_backspace_and_multiline(cx: &mut gpui::TestAppContext) {
        let (view, cx) = cx.add_window_view(|_, cx| {
            let state = cx.new(|cx| TextInputState::with_value(cx, "山田 太郎").multiline(true));
            TestInputHost {
                state,
                palette: SurfacePalette::default(),
            }
        });
        cx.run_until_parked();

        let input_state = view.read_with(cx, |host, _| host.state.clone());

        // Move caret between space and "太郎" (UTF-16 offset 3), compose "とうきょう" -> "東京" -> commit
        input_state.update_in(cx, |st, window, cx| {
            st.set_selected_text_range(3..3, window, cx);
            st.replace_and_mark_text_in_range(None, "とうきょう", Some(5..5), window, cx);
            assert_eq!(st.value(), "山田 とうきょう太郎");
            st.replace_and_mark_text_in_range(None, "東京", Some(2..2), window, cx);
            assert_eq!(st.value(), "山田 東京太郎");
            st.replace_text_in_range(None, "東京", window, cx);
            assert_eq!(st.value(), "山田 東京太郎");
            assert_eq!(st.marked_text_range(window, cx), None);

            // Grapheme-safe Backspace deletes "京" without splitting multi-byte UTF-8
            st.backspace(window, cx);
            assert_eq!(st.value(), "山田 東太郎");

            // Enter inserts newline in multiline mode + Japanese 2nd line
            st.end(window, cx);
            st.enter(window, cx);
            st.replace_text_in_range(None, "二行目🌸", window, cx);
            assert_eq!(st.value(), "山田 東太郎\n二行目🌸");
            // 6 UTF-16 units + 1 '\n' + 3 kanji + 2 UTF-16 units for 🌸 = 12
            assert_eq!(st.text_length_utf16(window, cx), Some(12));
        });
    }

    #[test]
    fn secure_mask_maps_content_and_display_bytes_across_utf8_and_emoji() {
        let s = "aあ🌸b";
        let masked = mask_text_for_display(s);
        assert_eq!(masked, "••••");
        // Byte offsets in content: 'a'=0..1, 'あ'=1..4, '🌸'=4..8, 'b'=8..9
        assert_eq!(content_byte_to_display_byte(s, 0, true), 0);
        assert_eq!(content_byte_to_display_byte(s, 1, true), 3);
        assert_eq!(content_byte_to_display_byte(s, 4, true), 6);
        assert_eq!(content_byte_to_display_byte(s, 8, true), 9);
        assert_eq!(content_byte_to_display_byte(s, 9, true), 12);

        assert_eq!(display_byte_to_content_byte(s, 0, true), 0);
        assert_eq!(display_byte_to_content_byte(s, 3, true), 1);
        assert_eq!(display_byte_to_content_byte(s, 6, true), 4);
        assert_eq!(display_byte_to_content_byte(s, 9, true), 8);
        assert_eq!(display_byte_to_content_byte(s, 12, true), 9);
    }

    #[gpui::test]
    fn secure_input_preserves_cursor_backspace_selection_and_paste(cx: &mut gpui::TestAppContext) {
        struct SecureHost {
            state: Entity<TextInputState>,
        }
        impl gpui::Render for SecureHost {
            fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
                div().w(px(320.0)).child(
                    TextInput::borderless("sec", self.state.clone(), SurfacePalette::default())
                        .secure(true)
                        .placeholder("Password"),
                )
            }
        }

        let (view, cx) = cx.add_window_view(|_, cx| SecureHost {
            state: cx.new(|cx| TextInputState::with_value(cx, "pass12")),
        });
        cx.run_until_parked();

        let st = view.read_with(cx, |h, _| h.state.clone());
        st.update_in(cx, |s, window, cx| {
            assert!(s.last_masked);
            assert!(s.last_bounds.is_some());
            assert_eq!(s.value(), "pass12");
            // Cursor & backspace operate cleanly on unmasked value while display is masked
            s.backspace(window, cx);
            assert_eq!(s.value(), "pass1");
            s.select_all(window, cx);
            s.replace_text_in_range(None, "secret🌸", window, cx);
            assert_eq!(s.value(), "secret🌸");
        });
    }
}
