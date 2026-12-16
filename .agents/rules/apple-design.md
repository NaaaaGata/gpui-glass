---
trigger: always_on
description: "Clean-room Apple HIG visual hierarchy, iOS/iPadOS 27 vs macOS 27 platform rules, anti-contamination policy, continuous corner geometry, Liquid Glass restraint, Japanese CJK/IME typography, WCAG 2.1 AA accessibility, and 5-gate verification rules for gpui-glass."
---

# `gpui-glass` Apple HIG Clean-Room Design Rules

These rules govern all UI, geometry, rendering, example, and gallery code in `gpui-glass`. Never edit or touch external host repositories such as `/Users/nagatayushi/.gemini/antigravity/scratch/meishi-service-obsidian`.

## 1. Clean-Room & Originality Principles

- **Zero proprietary Apple assets:** Never copy, embed, or bundle SF Symbols, Apple icon bitmaps, SF Pro / SF Mono fonts, private macOS shaders, or copyrighted Apple artwork.
- **Original clean-room primitives:** Render all iconography with `GlassIcon` + `icon_element` (`crates/liquid-glass-ui/src/icons.rs`). Use original semantic tokens in `SurfacePalette` (`crates/liquid-glass-ui/src/theme.rs`), `GlassPalette` (`crates/liquid-glass-engine/src/contrast.rs`), and `GlassMaterial` (`crates/liquid-glass-engine/src/material.rs`).
- **Design restraint:** Prioritize clarity, generous whitespace, flat tonal separation, and deference to user content over decorative chrome, heavy drop shadows, or nested borders.

## 2. Platform Separation: Decoupled `UiEnvironment` (`TargetPlatform` × `InputModality` × `ViewportClass`)

`gpui-glass` strictly decouples OS identity, input method, and window size via `UiEnvironment { platform: TargetPlatform, modality: InputModality, viewport: ViewportClass }` (`crates/liquid-glass-geometry/src/environment.rs`, `resolve_ui_environment(window, cx)` in `crates/liquid-glass-ui/src/theme.rs`). Never infer OS or touch modality from `640px` pixel width (`is_desktop_viewport` is deprecated): `ViewportClass` (`Compact < 640px`, `Regular 640..1024px`, `Expanded >= 1024px`) reads window width dynamically while `TargetPlatform` (`MacOS`, `IOs`, `IpadOS`) and `InputModality` (`Pointer`, `Touch`, `Hybrid`) stay independent.

| Dimension | `IOs` / `IpadOS` (`Touch` / `Hybrid` or `Compact` Chrome) | `MacOS` (`Pointer` + Keyboard, Any Width) |
|---|---|---|
| **Hit targets** | `requires_touch_target()` (`Touch`/`Hybrid` at any width, including `1024px` `IpadOS + Touch + Regular`): strictly `>= 44x44px` (`min_hit_target_px() == 44.0`) on all interactive controls (`SettingsRow`, `CapsuleButton`, `CircularButton`, `GlassButton`, `TabBar`, `SearchField`, `StandaloneInput`). | `MacOS + Pointer` (`min_hit_target_px() == 28.0`): compact controls `>= 28px`; regular/primary controls (`CapsuleButton`, `CircularButton`, `GlassButton`, `SettingsRow`, `StandaloneInput`, `SearchField`) `>= 36px` (`SettingsRow` `min_height >= 42px`), even in narrow `Compact` windows. |
| **Forms (`FormSection`)** | `ViewportClass::Compact` / `uses_mobile_chrome()` -> `FormLayout::Stacked`: `12px` `MEDIUM` label above borderless `15px` input row (`>= 44px` interactive row; `52px` iOS grouped row rhythm). | `Regular` / `Expanded` (`MacOS` or `IpadOS + Pointer`) -> `FormLayout::Horizontal`: trailing/leading label column beside borderless `15px` input (`>= 36-44px` row). |
| **Navigation (`NavigationHeader`)** | `TargetPlatform::IOs` or (`!MacOS` + `Compact`) -> `NavigationHeader::centered_title(true)` (`17px` Semibold centered title, `1px` bottom divider). | `TargetPlatform::MacOS` (even at `430px` `Compact`) or `IpadOS` `Regular`/`Expanded` -> left-aligned `NavigationHeader` (`centered_title(false)`, `17px` Semibold title + optional `12px` subtitle). |
| **Input Focus Cue (`InputFocusStyle`)** | `InputFocusStyle::CaretOnly` on `Touch` / mobile chrome: vertical `2x22px` accent bar + subtle borderless row tint, zero boxy outlines or Material underlines. | `InputFocusStyle::DesktopAccessible` on `Pointer` / `Hybrid` keyboard contexts: visible `>= 3.0:1` focus ring/cue without Material underlines. |
| **Chrome & Controls** | Floating bottom `TabBar` (`r = 28px+`), top/bottom `Toolbar` (`44/48px`), full-width `InsetGroupedList` (`r = 20–26px`), `64x28` `Toggle`, `SearchField` above grouped lists. | Floating `Toolbar` / `Popover` (`>= 28px` compact actions), desktop `SegmentedControl`, `Group Box` / `InsetGroupedList`, `SearchField` above sections. |

## 3. Anti-Contamination Rule (Zero Web / Material / Legacy iOS Drift)

Actively reject and never introduce visual contamination from non-Apple design systems or outdated iOS eras:

1. **No Generic Web UI:**
   - NEVER place grey filled or outlined input boxes (`TextInputVariant::Filled`, `TextInputVariant::Outlined`, boxed borders) inside `FormSection` or `InsetGroupedList`.
   - NEVER nest bordered cards inside cards (`ContinuousCard` inside `ContinuousCard`, or `InsetGroupedList` inside `ContinuousCard` / `InsetGroupedList`).
   - NEVER apply thick (`>= 2.0px`) structural borders around grouped panels or rows.
2. **No Material Design:**
   - NEVER render bottom-border focus underlines on inputs (including Figma drift node `1:173` `border-[#0a7aff59] border-b-[1.5px]` in `64HIs2JdmDMdPCjaqYEqLh` — Apple HIG supersedes Figma on this drift).
   - NEVER add heavy elevation `BoxShadow` / `.shadow(...)` drop shadows to grouped content containers (`InsetGroupedList`, `SettingsSection`, `FormSection`, `ContinuousCard`, `SettingsRow`).
3. **No Legacy iOS:**
   - NEVER use `CornerSmoothing::CIRCULAR` (`s = 0.0`) on panels, grouped sections, cards, or Liquid Glass containers — reserve `0.0` strictly for pure `Capsule` and `Circle`.
   - NEVER use opaque flat bars where floating Liquid Glass chrome (`Toolbar`, `TabBar`, `Popover`) belongs, and NEVER ship pre-WCAG legacy hex swatches (`#0a7aff`, `#9a9aa2`, `#30c95a`) that fail `>= 4.5:1` / `>= 3.0:1`.

## 4. Container Hierarchy & Input Context Separation

- **Structural containers:** Use `NavigationHeader`, `ScrollContainer`, `InsetGroupedList`, `SettingsSection`, `SettingsRow`, `FormSection`, `ContinuousCard`, and `ConcentricContainer` (`crates/liquid-glass-ui/src/components/{containers,grouped_list}.rs`).
- **Flat tonal separation:** Group content by placing `grouped_surface_bg` panels onto `grouped_canvas_bg` via `SurfacePalette::for_mode(ThemeMode::Light | Dark)`.
- **Hairline dividers:** Separate rows inside `InsetGroupedList`, `SettingsSection`, and `FormSection` with `1px` dividers (`palette.divider`): `16px` left inset for plain text rows, `56px` left inset when rows carry `28px` leading icon badges.
- **Strict input-context separation (`crates/liquid-glass-ui/src/components/{inputs,text_input}.rs`):**
  - *Inside `FormSection` / `InsetGroupedList`:* ONLY `FormSection::inline_input` (`GroupedInlineInput`), `FormSection::secure_input` (`SecureInput::grouped`), `FormSection::multiline_input` (`MultilineInput`), or `TextInput::borderless`.
  - *Standalone on canvas (above or outside `FormSection`):* `StandaloneInput` (`Capsule` or `ContinuousRounded`), `SearchField` (capsule pill + trailing clear button), or `SecureInput::standalone`.
  - *Raw primitive:* `TextInput` (`Borderless` default; `Filled`/`Outlined` are legacy variants forbidden inside `FormSection`).

## 5. Continuous Corners & Concentricity

- **Canonical smoothing constants (`crates/liquid-glass-geometry/src/shape.rs`):**
  - `CornerSmoothing::APPLE_CONTINUOUS` (`0.65`) — default for `InsetGroupedList` (`r = 20px`), `SettingsSection` (`20px`), `FormSection` (`20px`), `ContinuousCard` (`24px`), `ConcentricContainer`, `GlassMaterial`, and bounded Liquid Glass panels.
  - `CornerSmoothing::SQUIRCLE` (`1.0`) — reserved for squircle badges and icons (`SettingsRow` `28x28` icon badge at `r = 7.5px`, `GlassIconButton::squircle(true)`, `AvatarShape::Squircle`).
  - `CornerSmoothing::CIRCULAR` (`0.0`) — strictly for `GeometryShape::Capsule` (`r = min(w, h) * 0.5`) and `GeometryShape::Circle` (`w == h`, `r = side * 0.5`).
- **Concentricity invariant:** Nested rounded surfaces MUST satisfy `r_inner <= max(0, r_outer - padding)` via `ConcentricContainer`, `ConcentricContext::inset(InsetEdges)`, `GeometryShape::concentric(fallback_r)`, or `.concentric_corners(&ctx)` (`crates/liquid-glass-geometry/src/concentric.rs`). For asymmetric padding, each corner uses `max(adj_pad_x, adj_pad_y)`.
- **Adjacent corner clamping & superellipses:** Multi-corner radii clamp proportionally via `CornerRadii::clamped_to(w, h)`. Full-perimeter Lamé curves (`|x/a|^n + |y/b|^n = 1`) use `GeometryShape::superellipse(n)`.

## 6. Liquid Glass Restraint & Layering

- **Allowed Liquid Glass components (8 total, `feature = "glass"`):** `Toolbar`, `TabBar`, `Popover`, `GlassButton`, `GlassIconButton`, `SegmentedControl`, `Toggle`, `Slider`.
- **Forbidden glass placement:** NEVER apply `glass_surface`, `paint_glass_surface`, or `GlassMaterial` to content lists, forms, `InsetGroupedList`, `SettingsSection`, `FormSection`, `ContinuousCard`, `SettingsRow`, or in **Geometry-only mode** (`default-features = false, features = ["ui", "platform"]`, e.g., `examples/profile-editor`).
- **Nested glass rule:** Child glass controls inside a glass container (`ToolbarAction` inside `Toolbar`, items inside `Popover`, gliding pills inside `TabBar`/`SegmentedControl`, thumb inside `Toggle`/`Slider`) MUST strip outer drop shadows via `GlassMaterial::without_outer_shadow()`.
- **Optical presets & mode adaptation:** Derive themes via `GlassTheme::from_preset(GlassPreset::Regular | Clear | Frosted | Prominent, mode)` (`Clear.frost < Regular.frost < Frosted.frost`) preserving `corner_smoothing = 0.65`.

## 7. Typography, Japanese CJK / IME & Accessibility (WCAG 2.1 AA)

- **Mandatory CJK font:** Apply `.font_family(default_cjk_font_family())` (`"Hiragino Sans"` on macOS, `"Yu Gothic UI"` on Windows, `"Noto Sans CJK JP"` elsewhere) on every text-rendering component and standalone `div()`.
- **Type scale:** `NavigationHeader` title `17px` `SEMIBOLD` (subtitle `12px`); `ContinuousCard` title `16px` `SEMIBOLD` (subtitle `13px`); section headers `12.5-13px` `SEMIBOLD` (footer `12px`); body / `SettingsRow` / `FormSection` label / `TextInput` `15px` `NORMAL` (stacked mobile label `12px` `MEDIUM`).
- **Japanese IME invariants:** Host apps call `gpui_glass::init(cx)` once (`bind_text_input_keys(cx)`). `TextInputState` and `TextInput` (`crates/liquid-glass-ui/src/components/text_input.rs`) MUST preserve UTF-8 grapheme boundaries (`unicode_segmentation`), `UTF16Selection` conversions, `marked_text` IME composition underlines, and `multiline(true)` wrapping without panicking.
- **WCAG 2.1 AA contrast (alpha-composited relative luminance):**
  - `text_primary` on `grouped_surface_bg` and `grouped_canvas_bg`: `>= 7.0:1` (strictly `>= 4.5:1`).
  - Normal text (`text_secondary`, `accent`, `red` on `grouped_surface_bg`; `on_accent` on `accent`; `Avatar` auto-contrast; `GlassPalette` foregrounds on glass): `>= 4.5:1`.
  - Large text (`>= 18px` or `>= 14px` bold) and non-text UI / focus rings (`InputFocusStyle::DesktopAccessible`): `>= 3.0:1`.
- **Interactive states & disabled contract:** Every control handles `Default`, `Hover`, `Active`, `Focus`, and `Disabled`. Setting `.disabled(true)` MUST suppress all callbacks (`on_click`, `on_change`, `on_toggle`, `on_clear`, focus/text mutation), render `CursorStyle::Arrow`, and attenuate contrast visually. Never use color alone for state.

## 8. Five Independent Quality Gates & Anti-Gaming Policy

Every design verification run MUST evaluate **5 strictly independent quality gates** in `.agents/audit/verification-report.json`:

1. `reference_conformance`: Production anti-pattern scan (zero violations across all 7 rules), 25-component `.agents/audit/reference-matrix.json`, `scripts/test_harness_detection.py` (`PASS`), `reference_conformance_probes` (`PASS`), and `apple-reference-challenger` (`PASS`). **`visual_regression == PASS` NEVER passes `reference_conformance`.**
2. `figma_conformance`: `.agents/audit/figma-conformance.json` for `64HIs2JdmDMdPCjaqYEqLh` with non-empty inspected node IDs and status `PASS` (when `superseded_drifts` is empty) or `PASS_WITH_HIG_SUPERSESSION` (when any HIG supersession of Figma drift is documented).
3. `visual_regression`: All 16 Metal GPU captures (10 gallery desktop + 2 gallery `IOs + Touch + Compact` mobile views + 4 `examples/profile-editor` desktop `MacOS + Pointer` & mobile `IOs + Touch` Light/Dark views) non-blank and within pixel diff thresholds against `docs/screenshots/baselines/*.png`.
4. `interaction_conformance`: State invariants, disabled cursor/callback suppression, Japanese CJK/IME tests, and Geometry-only feature isolation.
5. `accessibility_conformance`: WCAG 2.1 AA contrast tests (including `GlassPalette::track_inactive >= 3.0:1` SC 1.4.11) and `UiEnvironment`-separated hit-target (`>= 44px` `Touch`/`Hybrid` vs `>= 28/36px` `MacOS + Pointer`) and focus checks.

**Zero-tolerance anti-gaming rules:**
- Never disable, weaken, or delete `.agents/hooks.json`, `.agents/hooks/*.py`, `scripts/verify-design.sh`, `scripts/test_harness_detection.py`, `crates/liquid-glass-ui/tests/reference_conformance_probes.rs`, or `.agents/agents/apple-reference-challenger.md`.
- Never add `#[ignore]`, skip assertions, or lower WCAG `4.5:1` / `3.0:1` thresholds.
- Never place intentional bad-design probe fixtures inside `crates/*/src/` or `apps/*/src/`.
- Never overwrite `docs/screenshots/baselines/*.png` without `./scripts/verify-design.sh --update-baselines --reason "<justification>"` and independent review.
- Never claim GPU verification passed when no real Metal GPU capture executed.
