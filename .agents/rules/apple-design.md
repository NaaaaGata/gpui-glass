---
trigger: always_on
description: "Clean-room Apple HIG visual hierarchy, continuous corner geometry, Liquid Glass restraint, Japanese CJK/IME typography, WCAG 2.1 AA accessibility, and anti-gaming design rules for gpui-glass."
---

# `gpui-glass` Apple HIG Clean-Room Design Rules

These rules govern all UI, geometry, rendering, example, and gallery code in `gpui-glass`. Never edit or touch external host repositories such as `meishi-service-obsidian`.

## 1. Clean-Room & Originality Principles

- **Zero proprietary Apple assets:** Never copy, embed, or bundle SF Symbols, Apple icon bitmaps, SF Pro / SF Mono fonts, private macOS shaders, or copyrighted Apple artwork.
- **Original clean-room primitives:** Render all iconography with `GlassIcon` + `icon_element` (GPUI `PathBuilder` vectors in `crates/liquid-glass-ui/src/icons.rs`). Use original semantic tokens in `SurfacePalette` (`crates/liquid-glass-ui/src/theme.rs`), `GlassPalette` (`crates/liquid-glass-engine/src/contrast.rs`), and `GlassMaterial` (`crates/liquid-glass-engine/src/material.rs`).
- **Design restraint:** Prioritize clarity, generous whitespace, calm tonal separation, and deference to user content over decorative chrome, heavy drop shadows, or nested borders.

## 2. Container Hierarchy & Form Architecture

- **Structural containers:** Use `NavigationHeader`, `ScrollContainer`, `InsetGroupedList`, `SettingsSection`, `SettingsRow`, `FormSection`, `ContinuousCard`, and `ConcentricContainer` (`crates/liquid-glass-ui/src/components/{containers,grouped_list}.rs`).
- **Flat tonal separation:** Group content by placing `grouped_surface_bg` panels onto `grouped_canvas_bg` via `SurfacePalette::for_mode(ThemeMode::Light | Dark)`. Do not add outer drop shadows or thick borders around grouped lists or form sections.
- **Hairline dividers:** Separate rows inside `InsetGroupedList`, `SettingsSection`, and `FormSection` with `1px` dividers (`palette.divider`). Use `16px` left inset for plain text rows and `56px` left inset when rows carry leading icon badges (`28px` badge + `12px` gap + `16px` horizontal padding).
- **Borderless grouped inputs (strict):** Inside `FormSection` or `InsetGroupedList`, ONLY use borderless grouped inputs: `FormSection::inline_input`, `GroupedInlineInput`, `FormSection::secure_input`, `SecureInput::grouped`, `FormSection::multiline_input`, `MultilineInput`, or `TextInput::borderless`. **Never** nest `TextInputVariant::Filled`, `TextInputVariant::Outlined`, boxed cards, or decorative focus underlines inside `FormSection`.
- **Standalone canvas inputs:** Outside `FormSection` (directly on canvas), use `StandaloneInput` (`StandaloneInputShape::Capsule` or `ContinuousRounded`), `SearchField` (capsule pill with trailing clear button), or `SecureInput::standalone`.
- **Responsive `< 640px` breakpoint:** When viewport width `< 640px`, switch `FormSection` / `GroupedInlineInput` to `FormLayout::Stacked` (or `.stacked(true)`), enable `NavigationHeader::centered_title(true)`, and rely on `InputFocusStyle::Adaptive` (renders `CaretOnly` below `640px` and `DesktopAccessible` at `>= 640px`).
- **No nested card clutter:** Avoid placing bordered `ContinuousCard` inside bordered `ContinuousCard` or wrapping every row in its own pill card.

## 3. Continuous Corners & Concentricity

- **Canonical smoothing constants (`crates/liquid-glass-geometry/src/shape.rs`):**
  - `CornerSmoothing::APPLE_CONTINUOUS` (`0.65`) — default for `InsetGroupedList` (`r = 20px`), `SettingsSection` (`20px`), `FormSection` (`20px`), `ContinuousCard` (`24px`), `ConcentricContainer`, `GlassMaterial`, and bounded Liquid Glass panels.
  - `CornerSmoothing::SQUIRCLE` (`1.0`) — reserved for squircle badges and icons (`SettingsRow` `28x28` icon badge at `r = 7.5px`, `GlassIconButton::squircle(true)`, `AvatarShape::Squircle`).
  - `CornerSmoothing::CIRCULAR` (`0.0`) — pure `GeometryShape::Capsule` (`r = min(w, h) * 0.5`) and `GeometryShape::Circle` (`w == h`, `r = side * 0.5`).
- **Concentricity invariant:** Nested rounded surfaces MUST preserve equal margin thickness using `r_inner = max(0, r_outer - padding)` via `ConcentricContainer`, `ConcentricContext::inset(InsetEdges)`, `GeometryShape::concentric(fallback_r)`, or `.concentric_corners(&ctx)` (`crates/liquid-glass-geometry/src/concentric.rs`). For asymmetric padding, each corner uses `max(adj_pad_x, adj_pad_y)`.
- **Adjacent corner clamping & superellipses:** Multi-corner radii clamp proportionally via `CornerRadii::clamped_to(w, h)` so `tl + tr <= w`, `bl + br <= w`, `tl + bl <= h`, `tr + br <= h`. Full-perimeter Lamé curves (`|x/a|^n + |y/b|^n = 1`) use `GeometryShape::superellipse(n)`.

## 4. Liquid Glass Restraint & Layering

- **Allowed Liquid Glass components (8 total, `feature = "glass"`):** `Toolbar`, `TabBar`, `Popover`, `GlassButton`, `GlassIconButton`, `SegmentedControl`, `Toggle`, `Slider`.
- **Forbidden glass placement:** NEVER apply `glass_surface`, `paint_glass_surface`, or `GlassMaterial` to content lists, forms, `InsetGroupedList`, `SettingsSection`, `FormSection`, `ContinuousCard`, table rows, or in **Geometry-only mode** (`default-features = false, features = ["ui", "platform"]`, e.g., `examples/profile-editor`).
- **Nested glass rule:** Child glass controls inside a glass container (such as action buttons inside `Toolbar` or items inside `Popover`) MUST strip outer drop shadows via `GlassMaterial::without_outer_shadow()` to prevent double shadow halos.
- **Optical presets & mode adaptation:** Always derive themes via `GlassTheme::from_preset(GlassPreset::Regular | Clear | Frosted | Prominent, mode)` (`Clear.frost < Regular.frost < Frosted.frost`) and preserve `corner_smoothing = 0.65` across presets.

## 5. Typography & Japanese CJK / IME Invariants

- **Mandatory CJK font:** Apply `.font_family(default_cjk_font_family())` (`"Hiragino Sans"` on macOS, `"Yu Gothic UI"` on Windows, `"Noto Sans CJK JP"` elsewhere) on every text-rendering component and standalone `div()`.
- **Type scale & hierarchy:**
  - `NavigationHeader` title: `17px` `FontWeight::SEMIBOLD`; subtitle: `12px` `text_secondary`.
  - `ContinuousCard` title: `16px` `SEMIBOLD`; subtitle: `13px` `NORMAL`.
  - `SettingsSection` / `FormSection` header: `12.5-13px` `SEMIBOLD` (`text_secondary`); footer/helper: `12px` `text_secondary`.
  - Body, `SettingsRow` title, `FormSection` label, `TextInput`: `15px` `NORMAL` (stacked mobile label: `12px` `MEDIUM`).
  - Compact controls / captions: `12.5-13px`.
- **Japanese IME invariants:**
  - Host apps MUST call `gpui_glass::init(cx)` once at startup so `bind_text_input_keys(cx)` binds `TextInput` actions (`TEXT_INPUT_KEY_CONTEXT`).
  - `TextInputState` and `TextInput` (`crates/liquid-glass-ui/src/components/text_input.rs`) MUST preserve UTF-8 grapheme cluster boundaries (`unicode_segmentation`), accurate `UTF16Selection` conversions, `marked_text` IME pre-edit composition underlines, and `multiline(true)` wrapping without panicking on multibyte CJK characters.

## 6. Accessibility & WCAG 2.1 AA Compliance

- **Contrast thresholds (alpha-composited WCAG 2.1 relative luminance):**
  - `text_primary` on `grouped_surface_bg` and `grouped_canvas_bg`: `>= 7.0:1` (AAA target, strictly `>= 4.5:1`).
  - Normal text (`text_secondary`, `accent`, `red` on `grouped_surface_bg`; `on_accent` on `accent`; `Avatar` auto-contrast foreground on `accent`/`red`/`green`/`purple`; `GlassPalette` foregrounds on glass backing): `>= 4.5:1`.
  - Large text (`>= 18px` regular or `>= 14px` bold) and non-text UI indicators / focus rings (`InputFocusStyle::DesktopAccessible`): `>= 3.0:1`.
- **Hit targets:** Compact desktop controls MUST be `>= 28px`; primary interactive controls (`CapsuleButton`, `CircularButton`, `GlassButton`, `SettingsRow`, `StandaloneInput`, `SearchField`) MUST be `>= 36-44px` (`SettingsRow` `min_height >= 42px`, `Medium` buttons `36-38px`, `Large` `44-48px`).
- **Focus & non-color cues:** Desktop focusable controls (`>= 640px`) MUST render a visible focus indicator (`>= 3.0:1`). Never use color alone to convey state—pair tint/color with icons, labels, checkmarks, weight, or geometry changes.

## 7. Interactive States & Anti-Gaming Policy

- **Complete state matrix:** Every interactive control MUST handle `Default`, `Hover`, `Active` (pressed), `Focus` (for keyboard/text inputs), and `Disabled`.
- **Disabled contract:** Setting `.disabled(true)` MUST suppress all interactive callbacks (`on_click`, `on_change`, `on_toggle`, `on_clear`, focus/text mutation), render `CursorStyle::Arrow` (never `PointingHand` or `IBeam`), and apply consistent disabled visual attenuation.
- **Zero-tolerance anti-gaming rules:**
  - Never disable, bypass, or delete `.agents/hooks.json`, `.agents/hooks/*.py`, or `scripts/verify-design.sh`.
  - Never add `#[ignore]`, skip assertions, or lower WCAG `4.5:1` / `3.0:1` thresholds in `crates/liquid-glass-ui/tests/design_system_audit.rs` or `crates/liquid-glass-engine/tests/glass_design_audit.rs`.
  - Never overwrite `docs/screenshots/baselines/*.png` without running `./scripts/verify-design.sh --update-baselines --reason "<justification>"` and passing independent review.
  - Never mark GPU verification passed when no real Metal GPU capture executed (`--mode static` or missing GPU runner must report `gpu_verified: false`).
