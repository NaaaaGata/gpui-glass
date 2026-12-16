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
5. **Follow Apple-native form & grouped-list hierarchy (NEVER nest boxed inputs inside `FormSection`).**
   - `InsetGroupedList`, `SettingsSection`, `SettingsRow`, `FormSection`, `ContinuousCard`, `ConcentricContainer` communicate hierarchy through smooth continuous outer corners (`20px`, `smoothing = 0.65`), tonal surface contrast (`SurfacePalette`), `16px`-inset 1px hairline dividers, and clean typography (`default_cjk_font_family()` = `"Hiragino Sans"` on macOS).
   - **Inside `FormSection`:** ONLY use borderless grouped inputs (`FormSection::inline_input`, `GroupedInlineInput`, `FormSection::secure_input` / `SecureInput::grouped`, `FormSection::multiline_input` / `MultilineInput`). **Never** place gray `Filled` boxes, `Outlined` bordered boxes, or decorative mobile focus underlines inside a `FormSection`. (`TextInputVariant::Filled` / `Outlined` remain strictly for legacy backward compatibility.)
   - **Directly on the canvas (outside `FormSection`):** use `StandaloneInput` (Capsule `Name | Network Name` pattern or `ContinuousRounded`), `SearchField` (Capsule search pill with clear button), or `SecureInput::standalone`.
   - **Focus presentation (`InputFocusStyle::Adaptive`, default):** renders zero decorative underline on mobile widths (`< 640px`, `InputFocusStyle::CaretOnly`), while desktop (`>= 640px`, `InputFocusStyle::DesktopAccessible`) keeps a subtle accessible indicator (leading accent pill on borderless grouped rows; subtle 1.5px ring on standalone pills). Use `FormLayout::Stacked` and `NavigationHeader::centered_title(true)` on mobile widths (`< 640px`).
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
                            .inline_input("row-name", "氏名", self.name_input.clone(), "氏名を入力"),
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
| `FormSection` | Grouped form with responsive row layouts (never nest `Filled`/`Outlined` boxes inside) | `.title(...)`, `.helper_text(...)`, `.layout(FormLayout::Horizontal \| Stacked)`, `.stacked(bool)`, `.label_width(f32)`, `.divider_inset_left(f32)`, `.radius(f32)`, `.corners(...)`, `.smoothing(f32)`, `.background(...)`, `.divider_color(...)`, `.inline_input(id, label, state, ph)`, `.secure_input(id, label, state, ph)`, `.multiline_input(id, label, state, ph)`, `.field_row(id, label, val)`, `.input_row(id, label, el)`, `.full_width_row(id, el)`, `.row(el)` |
| `GroupedInlineInput` | Label + borderless input placed directly inside `FormSection` | `.placeholder(...)`, `.layout(Horizontal \| Stacked)`, `.label_width(f32)`, `.focus_style(InputFocusStyle)`, `.padding(...)`, `.font_size(f32)`, `.label_color(...)`, `.text_color(...)`, `.placeholder_color(...)`, `.focus_color(...)`, `.disabled(bool)` |
| `StandaloneInput` | Entire input row forms a floating `Capsule` or `ContinuousRounded` pill directly on canvas | `.label(...)`, `.label_width(f32)`, `.placeholder(...)`, `.shape(StandaloneInputShape::Capsule \| ContinuousRounded(r))`, `.corner_radius(f32)`, `.smoothing(f32)`, `.focus_style(InputFocusStyle)`, `.padding(...)`, `.background(...)`, `.border_color(...)`, `.focus_color(...)`, `.height(f32)`, `.font_size(f32)`, `.disabled(bool)`, `.trailing(el)` |
| `SearchField` | Dedicated Capsule search pill with icon & trailing clear (`×`) button | `.placeholder(...)`, `.focus_style(InputFocusStyle)`, `.corners(...)`, `.smoothing(f32)`, `.background(...)`, `.border_color(...)`, `.focus_color(...)`, `.height(f32)`, `.font_size(f32)`, `.disabled(bool)`, `.on_clear(cb)` |
| `SecureInput` | Masked (`•`) password field usable in `Grouped` or `Standalone` layout | Constructors: `SecureInput::grouped(id, label, state, palette)`, `SecureInput::standalone(id, state, palette)`. Builders: `.style(SecureInputStyle)`, `.label(...)`, `.without_label()`, `.label_width(f32)`, `.placeholder(...)`, `.layout(...)`, `.shape(...)`, `.focus_style(...)`, `.revealed(bool)`, `.reveal_labels(show, hide)`, `.on_toggle_reveal(cb)`, `.disabled(bool)` |
| `MultilineInput` | Borderless multi-line text area inside `FormSection` (`TextInputState::multiline(true)`) | `.label(...)`, `.placeholder(...)`, `.min_height(f32)`, `.padding(...)`, `.font_size(f32)`, `.focus_style(InputFocusStyle)`, `.focus_color(...)`, `.text_color(...)`, `.placeholder_color(...)`, `.disabled(bool)` |
| `TextInput` | Underlying Japanese IME single/multi-line input (`Borderless` default; `Filled`/`Outlined` legacy-only) | State: `TextInputState::with_value(cx, "...")`, `.multiline(bool)`, `.on_change(cb)`, `.value()`, `.set_value(..., cx)`, `.clear(window, cx)`. View: `TextInput::borderless(...)` (preferred), `.secure(bool)`, `.focus_style(InputFocusStyle::CaretOnly \| DesktopAccessible \| Adaptive)`, `.suppress_inline_focus_cue(bool)`, `.disabled(bool)`, `.placeholder(...)`, `.padding(...)`, `.text_color(...)`, `.placeholder_color(...)`, `.focus_ring_color(...)`, `.height(f32)`, `.min_height(f32)`, `.font_size(f32)`, `.font_family(...)`. Legacy compat: `TextInput::filled(...)`, `TextInput::outlined(...)` |
| `CapsuleButton` | Pure capsule button (`r = h / 2`) | `.icon(...)`, `.variant(Filled\|Tinted\|Secondary\|Plain)`, `.size(Small\|Medium\|Large)`, `.disabled(bool)`, `.shape(GeometryShape)`, `.radius(f32)`, `.padding(...)`, `.height(f32)`, `.background(...)`, `.text_color(...)`, `.full_width(bool)`, `.on_click(cb)` |
| `CircularButton` | Exact circle icon button (`w == h`) | `.variant(...)`, `.size(...)`, `.disabled(bool)`, `.diameter(f32)`, `.shape(...)`, `.background(...)`, `.icon_color(...)`, `.on_click(cb)` |
| `Avatar` | Circle or Squircle clipped monogram/status | `.size_px(f32)`, `.shape(AvatarShape::Circle \| Squircle)`, `.radius(f32)`, `.smoothing(f32)`, `.fill(Hsla)` (auto-contrasts monogram on solid fills unless `.text_color` set), `.text_color(Hsla)`, `.ring(Hsla)`, `.status(Online\|Away\|Offline)` |

### B. Geometry Primitives (`gpui_glass::geometry` / `prelude`)
Use directly with `.geometry_shape(shape)`, `.continuous_rounded(r, s)`, `.continuous_corners(radii, s)`, `.concentric_corners(&ctx)` or `GeometryBox`:
- `GeometryShape::continuous(r, smoothing)`
- `GeometryShape::continuous_corners(CornerRadii::new(tl, tr, br, bl), smoothing)`
- `GeometryShape::squircle(r)`
- `GeometryShape::superellipse(exponent)` (full-perimeter Lamé curve $|x/a|^n + |y/b|^n = 1$)
- `GeometryShape::capsule()` / `GeometryShape::circle()`
- `GeometryShape::concentric(fallback_r)`

### C. Liquid Glass Components (Requires `glass` Feature, Enabled by Default)
All 8 glass components (`GlassButton`, `GlassIconButton`, `Toggle`, `Slider`, `SegmentedControl`, `TabBar`, `Toolbar`, `Popover`) accept `GlassTheme::from_preset(GlassPreset::Regular, mode)`, inherit calibrated neutral/cobalt `GlassPalette` tokens, apply `default_cjk_font_family()`, unify default `corner_smoothing = 0.65` (`CornerSmoothing::APPLE_CONTINUOUS`), and expose per-instance overrides:
- `.material(GlassMaterial)` (including `GlassMaterial::without_outer_shadow()` for nested controls)
- `.corner_radius(f32)` (on bounded/panel controls; `Popover` derives concentric inner row radii `r_outer - pad`, `Toolbar` defaults to capsule `23px` with shadow-free child actions)
- `.corner_smoothing(f32)` (`GlassIconButton::squircle(true)` defaults to `CornerSmoothing::SQUIRCLE` when no smoothing override is set)
- `.disabled(bool)` (`GlassButton`, `GlassIconButton`, `Toggle`, `Slider`)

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

### Apple-Native Form (`SearchField` / `StandaloneInput` + Borderless `FormSection` Inputs)
```rust
let bio = cx.new(|cx| TextInputState::with_value(cx, "自己紹介文").multiline(true));
let is_mobile = f32::from(window.viewport_size().width) < 640.0;

div()
    .flex()
    .flex_col()
    .gap(px(16.0))
    .child(SearchField::new("search", search_state, palette).placeholder("ネットワークを検索"))
    .child(
        StandaloneInput::new("network-name", net_state, palette)
            .label("Name")
            .placeholder("Network Name"),
    )
    .child(
        FormSection::new("bio-section", palette)
            .title("アカウント情報")
            .layout(if is_mobile { FormLayout::Stacked } else { FormLayout::Horizontal })
            .inline_input("name-row", "氏名", name, "氏名を入力")
            .row(
                SecureInput::grouped("pw-row", "Password", password, palette)
                    .revealed(show_pw)
                    .on_toggle_reveal(|next, _, cx| { /* update view.show_pw = next */ }),
            )
            .multiline_input("bio-row", "自己紹介", bio, "改行を含む紹介文を入力..."),
    )
```

---

## 6. Reference Sample

See `examples/profile-editor/src/main.rs` for a complete standalone Japanese profile editor running in **Geometry-only** mode (`default-features = false, features = ["ui", "platform"]`).
