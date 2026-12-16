# GPUI Liquid Glass & Continuous Geometry System

Native macOS (Apple Silicon / Metal) Liquid Glass rendering engine, independent Continuous Geometry System, and interactive UI component library built in Rust on top of a pinned, Apache-2.0-licensed fork of GPUI.

## Architecture & Separation of Concerns

```
vendor/gpui/                 # Pinned sonorahq/gpui @ 469cee3ae1 (Apache-2.0)
                             # - GPU superellipse corner_smoothing & squircle SDF
                             #   (Quad, Shadow, LayerFilter::clip_corners, LiquidGlass)
                             # - Extended with LiquidGlass scene primitive, Window::paint_liquid_glass,
                             #   dual-texture Metal framebuffer capture, and liquid_glass_fragment shader
crates/liquid-glass-geometry/# Independent Continuous Geometry Engine (zero dependency on Liquid Glass)
                             # - Shapes: ContinuousRoundedRect, Squircle, Superellipse (WGSL Lamé SDF),
                             #   Capsule, Circle, ConcentricRoundedRect
                             # - Independent 4-corner radii + corner_smoothing (0.0..=1.0)
                             # - ConcentricContext automatic inner radius derivation (r_outer - padding)
                             # - Shared ResolvedGeometry pipeline for fills, borders, shadows, clip masks,
                             #   and curvature comparison overlays (curvature_compare_shader)
crates/liquid-glass-engine/  # Component-agnostic optical material system:
                             # GlassMaterial presets, GlassMorphConfig / SpringState, GlassPalette,
                             # and GlassSurface / paint_glass_with_geometry unified with GeometryShape
crates/liquid-glass-ui/      # 18 native interactive components sharing Geometry & Material layers:
                             # - Liquid Glass (8): GlassButton, GlassIconButton, Toggle, Slider,
                             #   SegmentedControl, TabBar, Toolbar, Popover
                             # - Continuous Geometry (10): ConcentricContainer, ContinuousCard,
                             #   InsetGroupedList, SettingsSection, SettingsRow, FormSection,
                             #   CapsuleButton, CircularButton, Avatar, NavigationHeader
apps/gallery/                # Native macOS GPUI verification gallery:
                             # - Tab 1: Liquid Glass interactive optical bench
                             # - Tab 2: Geometry Playground (radius, smoothing, Lamé n, size,
                             #          concentric nesting chain, circular-vs-continuous overlay)
                             # - Tab 3: Components & Lists showcase (clean grouped hierarchy)
```

## License & Attribution

- Licensed under **Apache-2.0** (`LICENSE`, `NOTICE`).
- `vendor/gpui` is vendored from `https://github.com/sonorahq/gpui` at exact commit `469cee3ae1d5b6156f77a36ec01c3a60b94b6997`, reusing its Apache-2.0 `Styled::corner_smoothing`, `Styled::squircle`, Metal `superellipse_sdf` (`SQUIRCLE_REACH = 0.528665`), and `LayerFilter::clip_corners`.
- All optical shaders, WGSL superellipse / curvature shaders, material presets, parameters, geometric vector icons (`PathBuilder`), and UI components are original implementations. No proprietary Apple UI Kit assets, icons, fonts, or token values are included.

## Build & Run

```bash
# Run all workspace unit & WGSL naga validation tests
cargo test --workspace

# Run Metal runtime shader & headless refraction test
cargo test -p gpui_platform_apple --features runtime_shaders,test-support \
  --manifest-path vendor/gpui/Cargo.toml liquid_glass

# Build and launch the interactive gallery (Apple Silicon macOS)
cargo run --release -p liquid-glass-gallery

# Optional startup flags:
#   --tab glass|geometry|components   Open a specific gallery tab directly
#   --dark                            Start in Dark Mode
#   --popover                         Start with the multi-layer Popover open
#   --log-metrics                     Log FPS and frame-time telemetry every 30 frames
```
