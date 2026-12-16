# GPUI Liquid Glass & Continuous Geometry System (`gpui-glass`)

Native macOS (Apple Silicon / Metal) Continuous Geometry Engine, interactive UI component library, and optional Liquid Glass optical rendering engine built in Rust on top of a pinned Apache-2.0 GPUI fork.

Designed for direct reuse in external applications (such as `meishi service`) via a single conflict-free Cargo Git dependency (`gpui-glass`).

---

## Product Sample — Japanese Profile Editor (`examples/profile-editor`)

Standalone **Geometry-only** external app (`default-features = false, features = ["ui", "platform"]`, zero `liquid-glass-engine` dependency) using decoupled `UiEnvironment` (`TargetPlatform`, `InputModality`, `ViewportClass`), Apple-native grouped inline forms (`FormSection::inline_input` + `MultilineInput` without gray boxes or Material underlines), WCAG 2.1 AA Light/Dark palettes, and Japanese IME input.

| Desktop · macOS Pointer (Light) | Desktop · macOS Pointer (Dark) |
| :---: | :---: |
| ![Profile Editor Desktop Light](docs/screenshots/profile-editor-light.png) | ![Profile Editor Desktop Dark](docs/screenshots/profile-editor-dark.png) |

| Mobile · iOS Touch `430×860` (Light) | Mobile · iOS Touch `430×860` (Dark) |
| :---: | :---: |
| ![Profile Editor Mobile Light](docs/screenshots/profile-editor-mobile-light.png) | ![Profile Editor Mobile Dark](docs/screenshots/profile-editor-mobile-dark.png) |

---

## Official Component Gallery (Metal GPU Renders)

> Full 25-component audit matrix & mobile captures: [`docs/visual-audit-catalog.md`](docs/visual-audit-catalog.md) · Design System in Figma: [gpui-glass Design System](https://www.figma.com/design/64HIs2JdmDMdPCjaqYEqLh)

| Structural & Geometry Catalog (Light) | Structural & Geometry Catalog (Dark) |
| :---: | :---: |
| ![Structural & Geometry Catalog Light](docs/screenshots/catalog-structural-light.png) | ![Structural & Geometry Catalog Dark](docs/screenshots/catalog-structural-dark.png) |

| Inputs Catalog · Contextual Variants (Light) | Inputs Catalog · Contextual Variants (Dark) |
| :---: | :---: |
| ![Inputs Catalog Light](docs/screenshots/catalog-inputs-light.png) | ![Inputs Catalog Dark](docs/screenshots/catalog-inputs-dark.png) |

| Liquid Glass Catalog (Light) | Liquid Glass Catalog (Dark) |
| :---: | :---: |
| ![Liquid Glass Catalog Light](docs/screenshots/catalog-glass-light.png) | ![Liquid Glass Catalog Dark](docs/screenshots/catalog-glass-dark.png) |

| Continuous Geometry Playground (Light) | Continuous Geometry Playground (Dark) |
| :---: | :---: |
| ![Continuous Geometry Playground Light](docs/screenshots/geometry-light.png) | ![Continuous Geometry Playground Dark](docs/screenshots/geometry-dark.png) |

---

## Quick Start for External Projects (Cargo Git Dependency)

### Option A: Continuous Geometry Only (Zero Liquid Glass Effects)
Recommended for forms, profile editors, settings, grouped lists, and crisp tonal UIs (does not pull `liquid-glass-engine` or run backdrop refraction/blur shaders):

```toml
[dependencies]
gpui-glass = { git = "https://github.com/NaaaaGata/gpui-glass.git", branch = "main", default-features = false, features = ["ui", "platform"] }
```

### Option B: Full Mode (Continuous Geometry + Liquid Glass)
Includes all 8 optical Liquid Glass controls (`GlassButton`, `Toggle`, `Slider`, `SegmentedControl`, `TabBar`, `Toolbar`, `Popover`, `GlassIconButton`) + custom Metal framebuffer refraction/dispersion shader:

```toml
[dependencies]
gpui-glass = { git = "https://github.com/NaaaaGata/gpui-glass.git", branch = "main" }
```

> **No GPUI version conflicts:** Do **not** add `gpui` or `gpui_platform` separately in your project's `Cargo.toml`. Import everything from `gpui_glass::prelude::*` (or `gpui_glass::gpui` / `gpui_glass::application()`).

### Minimal Application Entry Point
```rust
use gpui_glass::prelude::*;

fn main() {
    gpui_glass::application().run(|cx: &mut App| {
        gpui_glass::init(cx); // Binds Japanese IME TextInput shortcuts
        // Optionally configure TargetPlatform / InputModality explicitly:
        // set_ui_environment(cx, UiEnvironment::new(TargetPlatform::MacOS, InputModality::Pointer, ViewportClass::Regular));
        let bounds = Bounds::centered(None, size(px(960.0), px(760.0)), cx);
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

For full component customization APIs, Japanese IME usage, and AI coding agent instructions, see [`AGENTS.md`](AGENTS.md).

---

## Architecture & Feature Matrix

```
crates/gpui-glass/           # Unified public facade crate (gpui_glass::prelude, init, application)
                             # Features: default = ["geometry", "ui", "glass", "platform"]
crates/liquid-glass-geometry/# Pure Geometry Engine & UiEnvironment (zero Liquid Glass dependency):
                             #   - ContinuousRoundedRect, Squircle, Superellipse (WGSL Lamé SDF),
                             #     Capsule, Circle, ConcentricRoundedRect
                             #   - TargetPlatform, InputModality, ViewportClass, UiEnvironment
crates/liquid-glass-engine/  # Optional optical Liquid Glass engine (enabled by `glass` feature)
crates/liquid-glass-ui/      # Reusable 25-component library (17 structural core + 8 `glass` controls)
apps/gallery/                # Interactive bench (Liquid Glass, Geometry Playground, Full Catalogs)
examples/profile-editor/     # Standalone external sample app (Japanese Profile Editor, Geometry-only)
vendor/gpui/                 # Pinned sonorahq/gpui @ 469cee3ae1 (Apache-2.0)
.agents/ & scripts/          # Design Engineering Agent Harness & Reference Conformance Gate
```

---

## External Sample App (`examples/profile-editor`)

```bash
# Desktop macOS Pointer (Light / Dark)
cargo run --release --manifest-path examples/profile-editor/Cargo.toml
cargo run --release --manifest-path examples/profile-editor/Cargo.toml -- --dark

# Narrow / Mobile iOS Touch preview
cargo run --release --manifest-path examples/profile-editor/Cargo.toml -- \
  --platform ios --modality touch --width 430 --height 860
```

---

## Gallery, Design Audit & Tests

```bash
# Workspace & Geometry-only tests (including Japanese IME, WCAG contrast, and reference probes)
cargo test --workspace
cargo test -p liquid-glass-ui --no-default-features

# Automated 16-view Metal GPU Design Verification Harness
./scripts/verify-design.sh --mode full

# Launch interactive gallery views
cargo run --release -p liquid-glass-gallery
cargo run --release -p liquid-glass-gallery -- --tab geometry
cargo run --release -p liquid-glass-gallery -- --tab components
cargo run --release -p liquid-glass-gallery -- --tab catalog-structural
cargo run --release -p liquid-glass-gallery -- --tab catalog-inputs
cargo run --release -p liquid-glass-gallery -- --tab catalog-glass
```

## License & Attribution

- Licensed under **Apache-2.0** (`LICENSE`, `NOTICE`).
- `vendor/gpui` is vendored from `https://github.com/sonorahq/gpui` at exact commit `469cee3ae1d5b6156f77a36ec01c3a60b94b6997`, reusing its Apache-2.0 `Styled::corner_smoothing`, `Styled::squircle`, Metal `superellipse_sdf` (`SQUIRCLE_REACH = 0.528665`), and `LayerFilter::clip_corners`.
- All optical shaders, WGSL superellipse / curvature shaders, material presets, parameters, geometric vector icons (`PathBuilder`), IME `TextInput`, and UI components are original clean-room implementations. No proprietary Apple UI Kit assets, icons, fonts, or token values are included.
