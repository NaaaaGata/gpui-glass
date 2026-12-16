# AGENTS.md — AI Coding Agent Guide for `gpui-glass`

This repository provides a reusable Rust / GPUI component library (`gpui-glass`) designed to be imported by external desktop applications (including `meishi service`) via Cargo Git or path dependencies with **zero GPUI dependency conflicts** and **zero application business logic coupling**.

---

## 1. Golden Rules for AI Coding Agents

1. **Do NOT add a separate `gpui` or `gpui_platform` dependency in the host application.**
   Always depend ONLY on `gpui-glass` and import types via `use gpui_glass::prelude::*;` (or `use gpui_glass::gpui::*;`). Mixing a separate `gpui` git revision with `gpui-glass` causes type mismatches and duplicate symbol / build failures.
2. **Always call `gpui_glass::init(cx)` once at startup** inside `gpui_glass::application().run(|cx| { ... })` so Japanese IME `TextInput` shortcuts (`Backspace`, `Left`/`Right`, `Cmd+A/C/V/X`, `Enter`, etc.) are bound cleanly.
3. **Choose Geometry-Only vs Liquid Glass deliberately:**
   - **Geometry-Only Mode** (recommended for forms, profile editors, settings, grouped lists, cards):
     `default-features = false, features = ["ui", "platform"]`
     Does **not** link `liquid-glass-engine`, does **not** run backdrop blur/refraction shaders, and disables glass widgets at compile time.
   - **Full Mode (Geometry + Liquid Glass)** (floating toolbars, glass buttons, tab bars, popovers):
     Default features (`["geometry", "ui", "glass", "platform"]`).
4. **Keep UI components pure.** Pass state via GPUI `Entity` / primitive values (`bool`, `f32`, `SharedString`, `Entity<TextInputState>`) and callbacks (`on_click`, `on_change`, `on_select`). Never embed database models, HTTP clients, or domain entities inside UI component structs.
5. **Preserve clean visual hierarchy on grouped lists & forms.** `InsetGroupedList`, `SettingsSection`, `SettingsRow`, `FormSection`, `ContinuousCard`, `ConcentricContainer`, and borderless `TextInput` (`TextInputVariant::Borderless`) communicate hierarchy through smooth continuous outer corners (`20px`, `smoothing = 0.65`), subtle tonal separation (`SurfacePalette`), `16px`-inset 1px translucent dividers, and calm typography (`default_cjk_font_family()` = `"Hiragino Sans"` on macOS) — without nested card clutter, heavy input boxes, drop shadows, or Liquid Glass overlays. Use `FormLayout::Stacked` and `NavigationHeader::centered_title(true)` on mobile widths (`< 640px`).
6. **Follow GPUI element rules:**
   - Never use `("prefix", str_slice)` as `ElementId`; use `("prefix", usize_index)`, `(parent_id.clone(), "suffix")`, or `SharedString`.
   - Use `.font_family(default_cjk_font_family())` when rendering standalone Japanese `div()` text (built-in components already apply it automatically).

---

## 2. Cargo.toml Dependency Setup (External Apps)

### Option A: Continuous Geometry Only (No Liquid Glass)
```toml
[dependencies]
# Recommended: pin a release tag such as v0.1.0
gpui-glass = { git = "https://github.com/NaaaaGata/gpui-glass.git", tag = "v0.1.0", default-features = false, features = ["ui", "platform"] }
```

### Option B: Continuous Geometry + Liquid Glass
```toml
[dependencies]
gpui-glass = { git = "https://github.com/NaaaaGata/gpui-glass.git", tag = "v0.1.0" }
```

> Never add `gpui = ...` or `gpui_platform = ...` alongside `gpui-glass`. Access them via `gpui_glass::gpui` and `gpui_glass::gpui_platform` if needed outside `prelude`.

---

## 3. Minimal Application Skeleton

```rust
use gpui_glass::prelude::*;

struct MyView {
    mode: ThemeMode,
    name_input: Entity<TextInputState>,
}

impl MyView {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            mode: ThemeMode::Light,
            name_input: cx.new(|cx| TextInputState::with_value(cx, "山田 太郎")),
        }
    }
}

impl Render for MyView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = SurfacePalette::for_mode(self.mode);
        div()
            .size_full()
            .bg(palette.grouped_canvas_bg)
            .flex()
            .flex_col()
            .child(NavigationHeader::new("nav", "画面タイトル", palette))
            .child(
                ScrollContainer::new("scroll")
                    .max_content_width(760.0)
                    .child(
                        FormSection::new("form", palette)
                            .title("プロフィール")
                            .input_row(
                                "row-name",
                                "氏名",
                                TextInput::new("ti-name", self.name_input.clone(), palette)
                                    .placeholder("氏名を入力"),
                            ),
                    ),
            )
    }
}

fn main() {
    gpui_glass::application().run(|cx: &mut App| {
        gpui_glass::init(cx);
        let bounds = Bounds::centered(None, size(px(960.0), px(720.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(MyView::new),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
```

---

## 4. Per-Component Customization Matrix

Every component uses clean builders so callers can customize corner radii, padding, colors, sizes, and materials per instance:

### A. Continuous Geometry & Structural UI (Always Available)

| Component | Purpose | Key Customizations |
| :--- | :--- | :--- |
| `SurfacePalette` | Light/Dark tonal semantic colors | `SurfacePalette::for_mode(ThemeMode::Light \| Dark)`, `.with_accent(Hsla)`, `.with_canvas_bg(...)`, `.with_surface_bg(...)`, `.with_text_primary(...)`, `.with_divider(...)` |
| `NavigationHeader` | Top app bar with optional centered title & divider | `.subtitle(...)`, `.centered_title(bool)`, `.show_divider(bool)`, `.leading(...)`, `.trailing(...)`, `.padding(InsetEdges)`, `.height(f32)`, `.background(Hsla)`, `.border_color(Hsla)`, `.text_color(Hsla)` |
| `ScrollContainer` | Responsive scroll area + centered max width | `.scroll_handle(...)`, `.max_content_width(f32)`, `.padding(InsetEdges)`, `.gap(f32)`, `.background(Hsla)`, `.radius(f32)`, `.smoothing(f32)`, `.clip_children(bool)` |
| `ContinuousCard` | Flat continuous-corner container (`r = 24px`) | `.title(...)`, `.subtitle(...)`, `.radius(f32)`, `.corners(CornerRadii)`, `.smoothing(f32)`, `.concentric(&ctx)`, `.padding(InsetEdges)`, `.gap(f32)`, `.background(Hsla)`, `.hairline_border(Hsla)`, `.title_color(Hsla)`, `.subtitle_color(Hsla)` |
| `ConcentricContainer` | Derives `r_inner = max(0, r_outer - pad)` | `.corners(CornerRadii)`, `.smoothing(f32)`, `.padding_edges(InsetEdges)`, `.background(Hsla)`, `.hairline_border(w, Hsla)`, `.clip_children(bool)`, `.child_with_concentric(\|ctx\| ...)` |
| `InsetGroupedList` | Grouped rows clipped smoothly (`r = 20px`) | `.radius(f32)`, `.corners(CornerRadii)`, `.smoothing(f32)`, `.divider_inset_left(f32)`, `.background(Hsla)`, `.divider_color(Hsla)`, `.row(...)` |
| `SettingsSection` | Header + `InsetGroupedList` + footer caption | `.header(...)`, `.footer(...)`, `.radius(f32)`, `.corners(CornerRadii)`, `.smoothing(f32)`, `.divider_inset_left(f32)`, `.background(...)`, `.divider_color(...)`, `.row(...)` |
| `SettingsRow` | Configurable settings row + states/accessory | `.subtitle(...)`, `.icon(GlassIcon, Hsla)`, `.selected(bool)`, `.disabled(bool)`, `.value(...)`, `.chevron()`, `.value_chevron(...)`, `.badge(...)`, `.toggle(bool, cb)`, `.accessory(SettingsAccessory)`, `.background(...)`, `.hover_background(...)`, `.text_color(...)`, `.padding(...)`, `.min_height(f32)`, `.on_click(cb)` |
| `FormSection` | Grouped form with responsive row layouts | `.title(...)`, `.helper_text(...)`, `.layout(FormLayout::Horizontal \| Stacked)`, `.stacked(bool)`, `.label_width(f32)`, `.divider_inset_left(f32)`, `.radius(f32)`, `.corners(...)`, `.smoothing(f32)`, `.background(...)`, `.divider_color(...)`, `.field_row(id, label, val)`, `.input_row(id, label, el)`, `.full_width_row(id, el)`, `.row(el)` |
| `TextInput` | Japanese IME single/multi-line input (`Borderless` default) | State: `TextInputState::with_value(cx, "...")`, `.multiline(bool)`, `.on_change(cb)`, `.value()`, `.set_value(..., cx)`. View: `TextInput::borderless(...)` / `filled(...)` / `outlined(...)`, `.variant(TextInputVariant)`, `.disabled(bool)`, `.placeholder(...)`, `.radius(f32)`, `.corners(...)`, `.smoothing(f32)`, `.concentric(&ctx)`, `.padding(...)`, `.background(...)`, `.border_color(...)`, `.focus_ring_color(...)`, `.text_color(...)`, `.placeholder_color(...)`, `.height(f32)`, `.min_height(f32)`, `.font_size(f32)`, `.font_family(...)` |
| `CapsuleButton` | Pure capsule button (`r = h / 2`) | `.icon(...)`, `.variant(Filled\|Tinted\|Secondary\|Plain)`, `.size(Small\|Medium\|Large)`, `.disabled(bool)`, `.shape(GeometryShape)`, `.radius(f32)`, `.padding(...)`, `.height(f32)`, `.background(...)`, `.text_color(...)`, `.full_width(bool)`, `.on_click(cb)` |
| `CircularButton` | Exact circle icon button (`w == h`) | `.variant(...)`, `.size(...)`, `.disabled(bool)`, `.diameter(f32)`, `.shape(...)`, `.background(...)`, `.icon_color(...)`, `.on_click(cb)` |
| `Avatar` | Circle or Squircle clipped monogram/status | `.size_px(f32)`, `.shape(AvatarShape::Circle \| Squircle)`, `.radius(f32)`, `.smoothing(f32)`, `.fill(Hsla)`, `.text_color(Hsla)`, `.ring(Hsla)`, `.status(Online\|Away\|Offline)` |

### B. Geometry Primitives (`gpui_glass::geometry` / `prelude`)
Use directly with `.geometry_shape(shape)`, `.continuous_rounded(r, s)`, `.continuous_corners(radii, s)`, `.concentric_corners(&ctx)` or `GeometryBox`:
- `GeometryShape::continuous(r, smoothing)`
- `GeometryShape::continuous_corners(CornerRadii::new(tl, tr, br, bl), smoothing)`
- `GeometryShape::squircle(r)`
- `GeometryShape::superellipse(exponent)` (full-perimeter Lamé curve $|x/a|^n + |y/b|^n = 1$)
- `GeometryShape::capsule()` / `GeometryShape::circle()`
- `GeometryShape::concentric(fallback_r)`

### C. Liquid Glass Components (Requires `glass` Feature, Enabled by Default)
All 8 glass components (`GlassButton`, `GlassIconButton`, `Toggle`, `Slider`, `SegmentedControl`, `TabBar`, `Toolbar`, `Popover`) take `GlassTheme::from_preset(GlassPreset::Regular, ThemeMode::Light)` and expose per-instance overrides:
- `.material(GlassMaterial)`
- `.corner_radius(f32)` (on bounded/panel controls)
- `.corner_smoothing(f32)`

---

## 5. Common Patterns & Recipes

### Concentric Child Layout inside Cards
```rust
let card_radius = 22.0;
let card_pad = 14.0;
ContinuousCard::new("card", palette)
    .radius(card_radius)
    .padding(card_pad)
    .child(
        ConcentricContainer::new("inner", card_radius, card_pad)
            .background(palette.secondary_fill)
            .child_with_concentric(|ctx| {
                // `ctx` automatically has radii = card_radius - card_pad = 8.0
                div()
                    .p(px(12.0))
                    .bg(palette.grouped_surface_bg)
                    .concentric_corners(&ctx)
                    .child("同心円状の角丸コンテナ")
                    .into_any_element()
            }),
    )
```

### Responsive Borderless `FormSection` + Japanese IME Multiline `TextInput`
```rust
let bio = cx.new(|cx| TextInputState::with_value(cx, "自己紹介文").multiline(true));
let is_mobile = f32::from(window.viewport_size().width) < 640.0;

FormSection::new("bio-section", palette)
    .title("プロフィール詳細")
    .layout(if is_mobile { FormLayout::Stacked } else { FormLayout::Horizontal })
    .input_row(
        "name-row",
        "氏名",
        TextInput::new("name-input", name, palette).placeholder("氏名を入力"),
    )
    .full_width_row(
        "bio-row",
        TextInput::new("bio-input", bio, palette)
            .placeholder("改行を含む紹介文を入力...")
            .min_height(44.0),
    )
```

---

## 6. Reference Sample

See `examples/profile-editor/src/main.rs` for a complete standalone Japanese profile editor running in **Geometry-only** mode (`default-features = false, features = ["ui", "platform"]`).
