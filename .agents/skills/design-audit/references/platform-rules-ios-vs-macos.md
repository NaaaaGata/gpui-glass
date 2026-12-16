# Platform Rules: Decoupled `UiEnvironment` (`TargetPlatform` × `InputModality` × `ViewportClass`)

`gpui-glass` decouples operating-system conventions, input ergonomics, and responsive layout breakpoints through `UiEnvironment` (`crates/liquid-glass-geometry/src/environment.rs`), replacing legacy `640.0px` width-based OS inference (`SurfacePalette::is_desktop_viewport` is `#[deprecated]`).

## 1. Three Independent Axes

| Axis | Variants | Source of Truth |
|---|---|---|
| **`TargetPlatform`** | `MacOS`, `IOs`, `IpadOS` | `detect_target_platform()` or explicit `set_ui_environment(cx, env)` (`--platform macos\|ios\|ipados`). Never inferred from pixel width. |
| **`InputModality`** | `Pointer`, `Touch`, `Hybrid` | Derived from platform defaults or explicit `set_ui_environment(cx, env)` (`--modality pointer\|touch\|hybrid`). Never inferred from pixel width. |
| **`ViewportClass`** | `Compact` (`< 640px`), `Regular` (`640..1024px`), `Expanded` (`>= 1024px`) | Computed dynamically on every render from `window.viewport_size().width` via `viewport_from_width(f32)` inside `resolve_ui_environment(window, cx)`. |

### Key Decoupled Semantics (`UiEnvironment`)
- `env.requires_touch_target() -> bool`: `true` whenever `modality` is `Touch` or `Hybrid`, ensuring `>= 44x44px` hit targets even on a wide `1024px` `IpadOS + Touch + Regular` canvas.
- `env.min_hit_target_px() -> f32`: `44.0` when `requires_touch_target()` is `true`, `28.0` for `MacOS + Pointer` (compact controls; `36.0px` regular, `42.0px` `SettingsRow`).
- `env.uses_mobile_chrome() -> bool`: `true` for `TargetPlatform::IOs` or `ViewportClass::Compact` when not `MacOS + Pointer` (or layout-only `Compact` stacking). Specifically:
  - A narrow `430px` `MacOS + Pointer + Compact` window stacks form columns cleanly for width (`FormLayout::Stacked` / `Compact`) while **retaining macOS left-aligned `NavigationHeader` and keyboard focus rings**.
  - A wide `1024px` `IpadOS + Touch + Regular` window uses wider multi-column/horizontal layout (`Regular`) while **strictly enforcing `>= 44px` touch hit targets and touch ergonomics**.

## 2. Side-by-Side Platform & Modality Specification

| Dimension | `IOs` / `IpadOS` (`Touch` / `Hybrid` / `Compact` Chrome) | `MacOS` (`Pointer` + Keyboard) | `gpui-glass` Implementation |
|---|---|---|---|
| **Resolution API** | `resolve_ui_environment(window, cx)` (`platform != MacOS` or `Touch`/`Hybrid`) | `resolve_ui_environment(window, cx)` (`platform == MacOS`, `Pointer`) | `environment.rs`, `theme.rs` |
| **Hit Target Minimums** | Strictly `>= 44 x 44px` (`min_hit_target_px() == 44.0`) on every interactive control (`SettingsRow`, `CapsuleButton`, `CircularButton`, `GlassButton`, `TabBar`, `SearchField`, `StandaloneInput`, `FormSection` rows). | Compact controls `>= 28px` (`min_hit_target_px() == 28.0`); regular/primary controls `>= 36px` (`SettingsRow` `min_height >= 42px`), including `430px` `MacOS + Pointer + Compact`. | `surface_controls.rs`, `grouped_list.rs`, `inputs.rs`, `button.rs`, `tab_bar.rs` |
| **Form Layout** | `FormLayout::Stacked` on `ViewportClass::Compact` or `IOs`: `12px` `MEDIUM` label above `15px` borderless input value (`>= 44px` row; `52px` iOS grouped row spec). | `FormLayout::Horizontal` on `Regular`/`Expanded`: trailing/leading label column alongside `15px` borderless input (`>= 36–44px` row; `>= 44px` on `IpadOS + Touch`). | `FormSection`, `GroupedInlineInput`, `SecureInput::grouped`, `MultilineInput` |
| **Navigation Header** | `NavigationHeader::centered_title(true)` on `IOs` / mobile chrome: centered `17px` `SEMIBOLD` title + `1px` bottom divider. | Left-aligned `NavigationHeader` (`centered_title(false)`) on `MacOS` (including `430px` `MacOS + Pointer + Compact`) and `IpadOS` `Regular`/`Expanded`. | `NavigationHeader` (`containers.rs`) |
| **Input Focus Cue** | `InputFocusStyle::CaretOnly` (via `Adaptive`) on `Touch` / mobile chrome: vertical `2x22px` rounded accent bar + subtle row tint only; zero focus ring box or Material underline. | `InputFocusStyle::DesktopAccessible` (via `Adaptive`) on `Pointer`/`Hybrid` desktop keyboard contexts: visible `>= 3.0:1` keyboard focus ring without bottom-border underlines. | `InputFocusStyle::Adaptive` (`text_input.rs`) |
| **Verified iOS/iPadOS 27 Proportions (`JPmZKT0qGbf6sMe57DaQqh`)** | `TextFields` grouped `r = 26px`, row `52px`, pad `16px`, caret `2x22px`; `SearchField` `44/48px`; `Buttons` `28/34/50px` (`r = 1000`); `Toggles` `64x28px` track (`38x24px` knob, `2px` inset); `Sliders` `6px` track (`38x24px` knob); `SegmentedControl` `32/50px`; `TabBar` iPhone `88/95px`, iPad `44px`; `Popovers` `r = 38px`. | Same clean-room `CornerSmoothing::APPLE_CONTINUOUS` (`0.65`) / `SQUIRCLE` (`1.0`) / `CIRCULAR` (`0.0`) geometry; desktop toolbar/popover sizing (`>= 28/36px`). | `liquid-glass-geometry/src/{shape,concentric}.rs`, `liquid-glass-ui/src/components/*.rs` |

## 3. Anti-Contamination Enforcement Across All `UiEnvironment` Combinations

- **Never infer OS from window width:** Do not branch on `viewport_width < 640.0` to decide macOS vs iOS navigation alignment, focus style, or touch-target requirements. Use `resolve_ui_environment(window, cx)`.
- **Never apply Material Design focus underlines on any platform:** Figma node `1:173` (`border-[#0a7aff59] border-b-[1.5px]`) is an explicitly superseded Material drift. Use `2x22px` vertical accent bar / `CaretOnly` or `DesktopAccessible` (`>= 3.0:1`).
- **Never apply Web UI grey boxes inside grouped forms:** `FormSection` and `InsetGroupedList` must never host `TextInputVariant::Filled`, `TextInputVariant::Outlined`, or card-wrapped rows.
- **Never collapse `Touch`/`Hybrid` targets below `44px`:** A `28px` or `36px` control may pass on `MacOS + Pointer`, but MUST FAIL `accessibility_conformance` and `reference_conformance` if `requires_touch_target()` is `true` (e.g., `IOs + Touch + Compact` or `1024px` `IpadOS + Touch + Regular`).
- **Never leak Liquid Glass onto content rows:** `InsetGroupedList`, `SettingsSection`, `FormSection`, `ContinuousCard`, and `SettingsRow` use flat tonal `SurfacePalette` separation, never `GlassMaterial`.
