# GPUI Liquid Glass & Continuous Geometry System (`gpui-glass`)

Native macOS (Apple Silicon / Metal) Continuous Geometry Engine, interactive UI component library, and optional Liquid Glass optical rendering engine built in Rust on top of a pinned Apache-2.0 GPUI fork.

Designed for direct reuse in external applications (such as `meishi service`) via a single conflict-free Cargo Git dependency (`gpui-glass`).

---

## Screenshots (Profile Editor Sample & Geometry Playground)

| Profile Editor · Desktop Light | Profile Editor · Desktop Dark |
| :---: | :---: |
| ![Profile Editor Desktop Light](docs/screenshots/profile-editor-light.png) | ![Profile Editor Desktop Dark](docs/screenshots/profile-editor-dark.png) |

| Profile Editor · Mobile Light | Profile Editor · Mobile Dark | Continuous Geometry Playground |
| :---: | :---: | :---: |
| ![Profile Editor Mobile Light](docs/screenshots/profile-editor-mobile-light.png) | ![Profile Editor Mobile Dark](docs/screenshots/profile-editor-mobile-dark.png) | ![Geometry Playground](docs/screenshots/geometry-playground-light.png) |

> Clean-room Figma design system & full component catalog (Tokens, Profile Editor, Structural & Geometry Catalog, Liquid Glass Catalog): [gpui-glass Design System](https://www.figma.com/design/64HIs2JdmDMdPCjaqYEqLh)

### Full Component Design Catalog (Metal GPU Renders)

| Structural & Geometry Catalog (Light) | Structural & Geometry Catalog (Dark) |
| :---: | :---: |
| ![Structural & Geometry Catalog Light](docs/screenshots/catalog-structural-light.png) | ![Structural & Geometry Catalog Dark](docs/screenshots/catalog-structural-dark.png) |

| Liquid Glass Catalog (Light) | Liquid Glass Catalog (Dark) |
| :---: | :---: |
| ![Liquid Glass Catalog Light](docs/screenshots/catalog-glass-light.png) | ![Liquid Glass Catalog Dark](docs/screenshots/catalog-glass-dark.png) |

---

## Quick Start for External Projects (Cargo Git Dependency)

### Option A: Continuous Geometry Only (Zero Liquid Glass Effects)
Recommended for forms, profile editors, settings, grouped lists, and crisp tonal UIs (does not pull `liquid-glass-engine` or run backdrop refraction/blur shaders):

```toml
# Release tag pinning (recommended for production apps such as meishi service):
[dependencies]
gpui-glass = { git = "https://github.com/NaaaaGata/gpui-glass.git", tag = "v0.1.0", default-features = false, features = ["ui", "platform"] }

# Or track latest main:
# gpui-glass = { git = "https://github.com/NaaaaGata/gpui-glass.git", branch = "main", default-features = false, features = ["ui", "platform"] }
```

### Option B: Full Mode (Continuous Geometry + Liquid Glass)
Includes all 8 optical Liquid Glass controls (`GlassButton`, `Toggle`, `Slider`, `SegmentedControl`, `TabBar`, `Toolbar`, `Popover`, `GlassIconButton`) + custom Metal framebuffer refraction/dispersion shader:

```toml
[dependencies]
gpui-glass = { git = "https://github.com/NaaaaGata/gpui-glass.git", tag = "v0.1.0" }
```

> **No GPUI version conflicts:** Do **not** add `gpui` or `gpui_platform` separately in your project's `Cargo.toml`. Import everything from `gpui_glass::prelude::*` (or `gpui_glass::gpui` / `gpui_glass::application()`).

### Minimal Application Entry Point
```rust
use gpui_glass::prelude::*;

fn main() {
    gpui_glass::application().run(|cx: &mut App| {
        gpui_glass::init(cx); // Binds Japanese IME TextInput shortcuts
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
crates/liquid-glass-geometry/# Pure Geometry Engine (zero dependency on Liquid Glass):
                             #   - ContinuousRoundedRect, Squircle, Superellipse (WGSL Lamé SDF),
                             #     Capsule, Circle, ConcentricRoundedRect
                             #   - 4-corner independent radii, smoothing 0.0..=1.0, ConcentricContext
crates/liquid-glass-engine/  # Optional optical Liquid Glass engine (enabled by `glass` feature)
crates/liquid-glass-ui/      # Reusable UI components (geometry-only core always enabled; 8 glass
                             #   controls gated by `glass` feature):
                             #   Core: ConcentricContainer, ContinuousCard, NavigationHeader,
                             #         ScrollContainer, InsetGroupedList, SettingsSection,
                             #         SettingsRow, FormSection, GroupedInlineInput,
                             #         StandaloneInput, SearchField, SecureInput,
                             #         MultilineInput, TextInput (Japanese IME /
                             #         InputFocusStyle), CapsuleButton, CircularButton, Avatar
                             #   Glass: GlassButton, GlassIconButton, Toggle, Slider,
                             #          SegmentedControl, TabBar, Toolbar, Popover
apps/gallery/                # Interactive bench (Liquid Glass, Geometry Playground, Components)
examples/profile-editor/     # Standalone external sample app (Japanese Profile Editor, Geometry-only)
vendor/gpui/                 # Pinned sonorahq/gpui @ 469cee3ae1 (Apache-2.0)
```

---

## External Sample App (`examples/profile-editor`)

`examples/profile-editor` is an independent Cargo project (excluded from the root workspace) demonstrating a refined Japanese profile editor in **Geometry-only** mode with Apple-native inline grouped forms (`FormSection::inline_input` + `MultilineInput` with zero nested input boxes and `InputFocusStyle::Adaptive` mobile caret-only focus without underlines), responsive Desktop (`FormLayout::Horizontal`) and Mobile (`FormLayout::Stacked` + centered `NavigationHeader`) layouts, tonal Light/Dark palettes, and Japanese IME support:

```bash
# Run standalone Japanese profile editor sample
cargo run --release --manifest-path examples/profile-editor/Cargo.toml

# Optional flags: --dark, --width <px>, --height <px>
```

---

## Gallery & Tests

```bash
# Run workspace tests (including Japanese IME conversion/commit, geometry-only, and WGSL validation)
cargo test --workspace
cargo test -p liquid-glass-ui --no-default-features

# Run Metal runtime shader & headless refraction test
cargo test -p gpui_platform_apple --features runtime_shaders,test-support \
  --manifest-path vendor/gpui/Cargo.toml liquid_glass

# Launch verification gallery (Liquid Glass / Geometry / Components / Full Catalogs)
cargo run --release -p liquid-glass-gallery
cargo run --release -p liquid-glass-gallery -- --tab geometry
cargo run --release -p liquid-glass-gallery -- --tab components
cargo run --release -p liquid-glass-gallery -- --tab catalog-structural
cargo run --release -p liquid-glass-gallery -- --tab catalog-glass
```

## License & Attribution

- Licensed under **Apache-2.0** (`LICENSE`, `NOTICE`).
- `vendor/gpui` is vendored from `https://github.com/sonorahq/gpui` at exact commit `469cee3ae1d5b6156f77a36ec01c3a60b94b6997`, reusing its Apache-2.0 `Styled::corner_smoothing`, `Styled::squircle`, Metal `superellipse_sdf` (`SQUIRCLE_REACH = 0.528665`), and `LayerFilter::clip_corners`.
- All optical shaders, WGSL superellipse / curvature shaders, material presets, parameters, geometric vector icons (`PathBuilder`), IME `TextInput`, and UI components are original implementations. No proprietary Apple UI Kit assets, icons, fonts, or token values are included.
