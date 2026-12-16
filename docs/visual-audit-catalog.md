# `gpui-glass` Visual Audit Catalog (25 Components + Profile Editor)

All screenshots below are fresh Apple Silicon Metal GPU captures from the automated 16-view visual regression harness (`scripts/verify-design.sh`), paired with clean-room measurements from the duplicated Apple iOS & iPadOS 27 UI Kit ([`JPmZKT0qGbf6sMe57DaQqh`](https://www.figma.com/design/JPmZKT0qGbf6sMe57DaQqh)) and the synced `gpui-glass` Design System ([`64HIs2JdmDMdPCjaqYEqLh`](https://www.figma.com/design/64HIs2JdmDMdPCjaqYEqLh)).

No proprietary Apple assets, symbols, fonts, or shaders are included. Visual rendering and `InputModality` / `TargetPlatform` / `ViewportClass` ergonomics are decoupled via `UiEnvironment`.

---

## 1. Product Sample — Japanese Profile Editor (`examples/profile-editor`, Geometry-Only)

Rendered independently from the root workspace using `gpui-glass` with `default-features = false, features = ["ui", "platform"]` (zero `liquid-glass-engine` dependency, full Japanese IME support, deterministic `.occlude()` capture).

| Desktop · macOS Pointer (`1024×820`, Light) | Desktop · macOS Pointer (`1024×820`, Dark) |
| :---: | :---: |
| ![Profile Editor Light](screenshots/profile-editor-light.png) | ![Profile Editor Dark](screenshots/profile-editor-dark.png) |

| Mobile · iOS Touch (`430×860`, Light) | Mobile · iOS Touch (`430×860`, Dark) |
| :---: | :---: |
| ![Profile Editor Mobile Light](screenshots/profile-editor-mobile-light.png) | ![Profile Editor Mobile Dark](screenshots/profile-editor-mobile-dark.png) |

---

## 2. Structural & Continuous Geometry Components (17 Components)

> **Figma**: [`04 · Structural & Geometry Catalog`](https://www.figma.com/design/64HIs2JdmDMdPCjaqYEqLh) (`4:3`, `4:197`) · **Geometry Engine** (`crates/liquid-glass-geometry`): continuous corners (`smoothing = 0.65`), concentric corner derivation (`r_inner = max(0, r_outer - padding)`), and `UiEnvironment` separation (`TargetPlatform`, `InputModality`, `ViewportClass`).

| Structural & Geometry Catalog (Light) | Structural & Geometry Catalog (Dark) |
| :---: | :---: |
| ![Structural Catalog Light](screenshots/catalog-structural-light.png) | ![Structural Catalog Dark](screenshots/catalog-structural-dark.png) |

| Structural Mobile (`430×860`, Light) | Continuous Geometry Playground (Light / Dark) |
| :---: | :---: |
| ![Structural Mobile Light](screenshots/catalog-structural-mobile-light.png) | ![Geometry Light](screenshots/geometry-light.png)<br>![Geometry Dark](screenshots/geometry-dark.png) |

### Structural Component Audit Matrix (17/17)

| # | Component | Source Module | Apple UI Kit / HIG Reference | Conformance & Key Behaviour |
| --- | --- | --- | --- | --- |
| 1 | `NavigationHeader` | `containers.rs` | `JPmZKT0qGbf6sMe57DaQqh` `5561:41165` (`54px` compact), `5720:29596` | `TargetPlatform::IOs`/`IpadOS` & `Compact` center title + 3 slots; `MacOS` left-aligns title regardless of width. |
| 2 | `ScrollContainer` | `containers.rs` | No full container symbol (`NO_DIRECT_APPLE_EQUIVALENT`) | Vertical scroll viewport container for grouped screens. |
| 3 | `ContinuousCard` | `containers.rs` | Clean-room grouped surface (`NO_DIRECT_APPLE_EQUIVALENT`) | Continuous corners (`r=24px`, `s=0.65`), shadow-free tonal contrast. |
| 4 | `ConcentricContainer` | `containers.rs` | Clean-room layout helper (`12892:60611` radius guide) | Enforces `r_inner = max(0, r_outer - padding)` across nested frames. |
| 5 | `InsetGroupedList` | `grouped_list.rs` | `JPmZKT0qGbf6sMe57DaQqh` `5534:22454`, `5469:7925` | `20px` continuous outer clip on `grouped_canvas_bg` + `1px` inset hairline dividers. |
| 6 | `SettingsSection` | `grouped_list.rs` | `JPmZKT0qGbf6sMe57DaQqh` `517:38042`, `50:56535`, `35:55757` | Tonal section title + grouped card + WCAG AA footer caption. |
| 7 | `SettingsRow` | `grouped_list.rs` | `JPmZKT0qGbf6sMe57DaQqh` `550:50627` (`52px`), `550:50515` (`68px`), `550:49759` | Trailing chevron / value / toggle / badge; enforces `>= 44px` on `Touch`/`Hybrid`. |
| 8 | `FormSection` | `grouped_list.rs` | `JPmZKT0qGbf6sMe57DaQqh` `5534:22454` (`Grouped Table View`) | `Horizontal` on `Regular`/`Expanded`, `Stacked` on `Compact`; zero gray inner boxes or Material underlines; enforces `>= 44px` on `Touch`/`Hybrid`. |
| 9 | `CapsuleButton` | `surface_controls.rs` | `JPmZKT0qGbf6sMe57DaQqh` `40:58696` (`5:108603`, `5:108675`) | Full capsule pill (`S=28`, `M=34`, `L=50`); WCAG AA Light (`#0062D1` + `#FFFFFF`) / Dark (`#459FFF` + `#0B0B0D` on Filled, `#459FFF` on Tinted). |
| 10 | `CircularButton` | `surface_controls.rs` | `JPmZKT0qGbf6sMe57DaQqh` `40:59280`, `40:59328` | Strict `w == h` circle icon action using clean-room `PathBuilder` (`GlassIcon`). |
| 11 | `Avatar` | `surface_controls.rs` | Clean-room component (`NO_DIRECT_APPLE_EQUIVALENT`) | Circle or `s=1.0` squircle monogram with WCAG relative-luminance `contrasting_foreground`. |
| 12 | `TextInput` | `text_input.rs` | `JPmZKT0qGbf6sMe57DaQqh` `5433:15646`, `5433:15635` | Japanese/CJK IME (`mark`/`replace`/`commit`), `2px` vertical accent caret, `InputFocusStyle::Adaptive` driven by `UiEnvironment`. |

---

## 3. Input Variants & Contexts (5 Specialized Input Components, 13–17)

Rendered across `Standalone` canvas contexts, `SearchField` pills, and `Grouped` inset form rows on both Desktop and Mobile (`430×860`).

| Inputs Catalog (Desktop Light) | Inputs Catalog (Desktop Dark) | Inputs Catalog (Mobile `430×860`) |
| :---: | :---: | :---: |
| ![Inputs Light](screenshots/catalog-inputs-light.png) | ![Inputs Dark](screenshots/catalog-inputs-dark.png) | ![Inputs Mobile Light](screenshots/catalog-inputs-mobile-light.png) |

| # | Component | Source Module | Apple UI Kit / HIG Reference | Conformance & Key Behaviour |
| --- | --- | --- | --- | --- |
| 13 | `GroupedInlineInput` | `inputs.rs` | `JPmZKT0qGbf6sMe57DaQqh` `553:23061`, `5433:15646` | Strictly borderless inside `FormSection`; `min_hit_target_px()` (`>= 44px` Touch / `>= 28px` Pointer) enforced in both `Horizontal` and `Stacked`. |
| 14 | `StandaloneInput` | `inputs.rs` | `JPmZKT0qGbf6sMe57DaQqh` `553:23047` (canvas field) | Capsule or continuous rounded field placed explicitly on canvas outside `FormSection`. |
| 15 | `SearchField` | `inputs.rs` | `JPmZKT0qGbf6sMe57DaQqh` `5565:35428` (`44pt`), `5432:24399` | Capsule search pill with clean-room magnifying glass vector + conditional clear button (`44px` Touch / `28px` Pointer). |
| 16 | `SecureInput` | `inputs.rs` | `JPmZKT0qGbf6sMe57DaQqh` `553:23047` + trailing accessory | Grouped or standalone masked input; UTF-8/grapheme safe cursor editing + reveal button. |
| 17 | `MultilineInput` | `inputs.rs` | `JPmZKT0qGbf6sMe57DaQqh` `5534:22454` | Borderless multiline CJK input with word wrapping inside `FormSection`. |

---

## 4. Liquid Glass Controls (8 Components, 18–25)

> Rendered via Metal GPU multi-pass refraction, chromatic dispersion, and frosted elevation (`crates/liquid-glass-engine`, gated by `glass` feature). `GlassPalette::track_inactive` meets WCAG 2.1 SC 1.4.11 (`>= 3.0:1`: `3.32:1` Light / `3.89:1` Dark against estimated glass backing).

| Liquid Glass Catalog (Light) | Liquid Glass Catalog (Dark) |
| :---: | :---: |
| ![Liquid Glass Light](screenshots/catalog-glass-light.png) | ![Liquid Glass Dark](screenshots/catalog-glass-dark.png) |

| Floating Glass Popover Bench (Light) | Floating Glass Popover Bench (Dark) |
| :---: | :---: |
| ![Popover Light](screenshots/liquid-glass-popover-light.png) | ![Popover Dark](screenshots/liquid-glass-popover-dark.png) |

| # | Component | Source Module | Apple UI Kit / HIG Reference | Conformance & Key Behaviour |
| --- | --- | --- | --- | --- |
| 18 | `GlassButton` | `button.rs` | `JPmZKT0qGbf6sMe57DaQqh` `5429:7007`, `10479:19525` | `Regular`, `Prominent`, `Clear`, `Destructive`, `Disabled` floating actions; >= `44px` Touch hit target. |
| 19 | `GlassIconButton` | `icon_button.rs` | `JPmZKT0qGbf6sMe57DaQqh` `5426:2010`, `10479:19542` | Circle or squircle vector glyph button with non-color active ring indicator. |
| 20 | `Toggle` | `toggle.rs` | `JPmZKT0qGbf6sMe57DaQqh` `29:56814`, `27:68905` (`64×28`, `38×24` knob) | iOS 27 proportions (`64×28` / `38px` knob on Touch), WCAG >= `3.0:1` off-track contrast, muted disabled state, zero thumb outer shadow inside glass track. |
| 21 | `Slider` | `slider.rs` | `JPmZKT0qGbf6sMe57DaQqh` `7:53847`, `520:49524` (`6px` track, `38×24` pill knob) | Refracting pill lens thumb, WCAG SC 1.4.11 >= `3.0:1` inactive track, `44px` Touch / `28px` Pointer hit height, keyboard Left/Right adjustment. |
| 22 | `SegmentedControl` | `segmented_control.rs` | `JPmZKT0qGbf6sMe57DaQqh` `10460:170` (`32px` S, `2px` outer padding), `10460:177` | Spring gliding lens pill with zero outer drop shadows, keyboard navigation, disabled state. |
| 23 | `TabBar` | `tab_bar.rs` | `JPmZKT0qGbf6sMe57DaQqh` `3:72207` (iPhone), `2524:7957` (iPad) | Clean-room vector icons (`GlassIcon::User`, zero emoji fallback in Rust or Figma `10:36`/`10:39`), adaptive compact height via `UiEnvironment`. |
| 24 | `Toolbar` | `toolbar.rs` | `JPmZKT0qGbf6sMe57DaQqh` `5561:41165`, `5720:29596` | Floating capsule toolbar stripping outer shadows on nested buttons; `44pt` Touch actions. |
| 25 | `Popover` | `popover.rs` | `JPmZKT0qGbf6sMe57DaQqh` `61:65452` (`Popovers iPad Only`) | Frosted elevated lens preventing background text bleed-through, concentric inner row radius (`r_inner = r_outer - pad`), Escape & focus ring. |
