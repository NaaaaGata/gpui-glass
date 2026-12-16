# Apple HIG Clean-Room Component Checklist (25 Components)

Use this checklist during Step 1 and Step 4 of `design-audit` to verify every public component in `crates/liquid-glass-ui/src/components/mod.rs` plus `liquid-glass-geometry` and `liquid-glass-engine`.

## A. Structural & Surface UI (17 Components — Always Available, No Liquid Glass)

| # | Component | Source | Required Design & HIG Invariants |
|---|---|---|---|
| 1 | `NavigationHeader` | `containers.rs` | `17px` Semibold title, optional `12px` subtitle, `default_cjk_font_family()`, subtle `1px` bottom divider (`palette.divider`), `centered_title(true)` on `< 640px`. |
| 2 | `ScrollContainer` | `containers.rs` | Responsive vertical scroll (`min_h_0`, `overflow_y_scroll`), centered `max_content_width`, `default_cjk_font_family()`. |
| 3 | `ContinuousCard` | `containers.rs` | Flat `grouped_surface_bg`, `r = 24px`, `CornerSmoothing::APPLE_CONTINUOUS` (`0.65`), `16px` Semibold title, `13px` subtitle, exposes `inner_concentric()`. |
| 4 | `ConcentricContainer` | `containers.rs` | Computes `r_inner = max(0, r_outer - padding)` (`max(adj_pad_x, adj_pad_y)`), propagates `ConcentricContext`. |
| 5 | `InsetGroupedList` | `grouped_list.rs` | `r = 20px`, `smoothing = 0.65`, `clip_corners()`, rectangular inner rows, `1px` dividers inset `16px` (or `56px` with leading icons), zero glass/shadows. |
| 6 | `SettingsSection` | `grouped_list.rs` | `12.5-13px` header + `InsetGroupedList` + `12px` footer caption, `default_cjk_font_family()`, clean tonal separation. |
| 7 | `SettingsRow` | `grouped_list.rs` | `min_height >= 42px`, `28x28` squircle (`7.5px`, `SQUIRCLE = 1.0`) icon badge, Default/Hover/Pressed/Selected/Disabled states, `disabled` suppresses `on_click` & uses `CursorStyle::Arrow`. |
| 8 | `FormSection` | `grouped_list.rs` | `r = 20px`, `smoothing = 0.65`, `FormLayout::Horizontal` (`>= 640px`) / `Stacked` (`< 640px`), NEVER hosts `Filled`/`Outlined` boxed inputs. |
| 9 | `GroupedInlineInput` | `inputs.rs` | Borderless inside `FormSection`, zero inner box/border/mobile underline, supports `InputFocusStyle::Adaptive` (`>= 3.0:1` desktop focus cue). |
| 10 | `StandaloneInput` | `inputs.rs` | Direct-on-canvas `Capsule` (`h/2`) or `ContinuousRounded`, clear surface contrast, error/disabled states, `disabled` blocks edits & shows `CursorStyle::Arrow`. |
| 11 | `SearchField` | `inputs.rs` | `Capsule` search pill with `GlassIcon::Search`, trailing clear (`GlassIcon::Close`) button when non-empty, `on_clear` suppressed when `disabled`. |
| 12 | `SecureInput` | `inputs.rs` | Masked (`•`) bullet display (`SecureInputStyle::Grouped` or `Standalone`), explicit reveal toggle button, accessible toggle labels. |
| 13 | `MultilineInput` | `inputs.rs` | Borderless multiline input inside `FormSection`, `TextInputState::multiline(true)`, clean line wrapping & vertical rhythm. |
| 14 | `TextInput` (+ `TextInputState`) | `text_input.rs` | `Borderless` preferred (`Filled`/`Outlined` legacy-only), `default_cjk_font_family()`, UTF-8 grapheme cursor/selection, `UTF16Selection`, IME `marked_text`, `gpui_glass::init(cx)` bindings. |
| 15 | `CapsuleButton` | `surface_controls.rs` | `GeometryShape::Capsule` (`r = h/2`), heights `32/38/48px`, `Filled/Tinted/Secondary/Plain`, WCAG `>= 4.5:1` label contrast, `disabled` blocks `on_click` & uses `Arrow` cursor. |
| 16 | `CircularButton` | `surface_controls.rs` | `GeometryShape::Circle` (`w == h`), diameters `32/36/44px`, crisp `icon_element`, `disabled` blocks `on_click` & uses `Arrow` cursor. |
| 17 | `Avatar` | `surface_controls.rs` | `Circle` or `Squircle` (`1.0`), auto-contrasts monogram (`>= 4.5:1`) on custom fills unless overridden, optional concentric ring + status dot. |

## B. Liquid Glass Controls (8 Components — `feature = "glass"` Only)

| # | Component | Source | Required Design & HIG Invariants |
|---|---|---|---|
| 18 | `GlassButton` | `button.rs` | Floating action only, `smoothing = 0.65`, `32/38/46px`, `Regular/Prominent/Clear/Destructive`, `disabled` suppresses `on_click` + uses `Arrow` cursor. |
| 19 | `GlassIconButton` | `icon_button.rs` | Circle or `squircle(true)` (`SQUIRCLE = 1.0` default), `disabled` suppresses `on_click`, clear active state beyond color alone. |
| 20 | `Toggle` | `toggle.rs` | Spring-animated glass thumb (`SpringState`), `>= 3.0:1` track/thumb distinction, `disabled` suppresses `on_change` + uses `Arrow` cursor. |
| 21 | `Slider` | `slider.rs` | Continuous drag + click-to-seek, refracting glass lens thumb, `disabled` suppresses `on_change` + uses `Arrow` cursor. |
| 22 | `SegmentedControl` | `segmented_control.rs` | Capsule track with spring-gliding active glass lens, readable segment labels (`>= 4.5:1`), `default_cjk_font_family()`. |
| 23 | `TabBar` | `tab_bar.rs` | Floating capsule navigation bar (`TabItem` icon + label + optional badge), animated active glass lens, clear active vs inactive contrast. |
| 24 | `Toolbar` | `toolbar.rs` | Floating capsule (`r = 23px` default), translucent divider, nested `ToolbarAction` controls MUST use `GlassMaterial::without_outer_shadow()`. |
| 25 | `Popover` | `popover.rs` | Elevated glass panel (`smoothing = 0.65`), concentric inner row radii (`r_outer - pad`), nested items shadow-free, destructive item contrast `>= 4.5:1`. |

## C. Foundation & Cross-Cutting Checks

- **Geometry Engine (`liquid-glass-geometry`):** `SQUIRCLE_REACH`, `CornerSmoothing` constants (`0.0`, `0.60`, `0.65`, `1.0`), `CornerRadii::clamped_to`, `ConcentricContext::inset`, `superellipse_shader` + `curvature_compare_shader`.
- **Glass Engine (`liquid-glass-engine`):** `GlassPreset::{Regular, Clear, Frosted, Prominent}` (`Clear.frost < Regular.frost < Frosted.frost`), `GlassPalette` WCAG contrast, `without_outer_shadow()`, `adapted_for_mode()`.
- **Host Isolation (`gpui-glass`, `examples/profile-editor`):** `cargo check -p gpui-glass --no-default-features --features ui,platform` and `examples/profile-editor` compile cleanly with zero `liquid-glass-engine` linkage.
