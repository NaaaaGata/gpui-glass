//! Unified public entry point for external applications consuming `gpui-glass`
//! as a Cargo Git or path dependency.
//!
//! # Avoiding GPUI Dependency Conflicts
//! External projects do **not** need a separate `gpui` or `gpui_platform` dependency in
//! their own `Cargo.toml`. Import everything from `gpui_glass::prelude::*` (or
//! `gpui_glass::gpui` directly) so every type resolves against the single vendored GPUI crate.
//!
//! # Geometry-Only Mode (No Liquid Glass Effects)
//! ```toml
//! [dependencies]
//! gpui-glass = { git = "https://github.com/NaaaaGata/gpui-glass.git", branch = "main", default-features = false, features = ["ui", "platform"] }
//! ```

pub use gpui;
#[cfg(feature = "platform")]
pub use gpui_platform;
pub use liquid_glass_geometry as geometry;
#[cfg(feature = "glass")]
pub use liquid_glass_engine as engine;
#[cfg(feature = "ui")]
pub use liquid_glass_ui as ui;

/// Initializes required `gpui-glass` runtime keybindings (such as IME [`ui::TextInput`] shortcuts).
/// Call once inside `gpui_glass::application().run(|cx| { gpui_glass::init(cx); ... })`.
pub fn init(cx: &mut gpui::App) {
    let _ = cx;
    #[cfg(feature = "ui")]
    {
        liquid_glass_ui::bind_text_input_keys(cx);
    }
}

/// Launches the native GPUI desktop application platform.
#[cfg(feature = "platform")]
pub fn application() -> gpui::Application {
    gpui_platform::application()
}

/// Curated imports for concise application development with zero separate `gpui` imports.
pub mod prelude {
    pub use gpui::{
        App, AppContext, Bounds, ClickEvent, Context, ElementId, Entity, FocusHandle, Focusable,
        FontWeight, Hsla, InteractiveElement, IntoElement, MouseButton, ParentElement, Pixels,
        Render, RenderOnce, ScrollHandle, SharedString, StatefulInteractiveElement, Styled, Window,
        WindowBounds, WindowOptions, canvas, div, hsla, point, prelude::*, px, rgb, rgba, size,
    };

    pub use liquid_glass_geometry::{
        ConcentricContext, CornerRadii, CornerSmoothing, GeometryBox, GeometryPaintStyle,
        GeometryShape, InputModality, InsetEdges, ResolvedGeometry, StyledGeometryExt,
        TargetPlatform, ThemeMode, UiEnvironment, ViewportClass, detect_target_platform,
        geometry_box, paint_curvature_comparison, paint_geometry_surface, viewport_from_width,
        with_geometry_clip,
    };

    #[cfg(feature = "ui")]
    pub use liquid_glass_ui::{
        Avatar, AvatarShape, AvatarStatus, CapsuleButton, CircularButton, ConcentricContainer,
        ContinuousCard, FormLayout, FormSection, GlassIcon, GroupedInlineInput, InputFocusStyle,
        InsetGroupedList, MultilineInput, NavigationHeader, ScrollContainer, SearchField,
        SecureInput, SecureInputStyle, SettingsAccessory, SettingsRow, SettingsSection,
        StandaloneInput, StandaloneInputShape, SurfaceButtonSize, SurfaceButtonVariant,
        SurfacePalette, TextInput, TextInputState, TextInputVariant, default_cjk_font_family,
        icon_element, resolve_ui_environment, set_ui_environment,
    };

    #[cfg(feature = "glass")]
    pub use liquid_glass_engine::{
        GlassMaterial, GlassMorphConfig, GlassMorphPartner, GlassPalette, GlassPreset,
        GlassSurface, GlassThemeMode, SpringState, glass_surface, paint_glass_surface,
        paint_glass_with_geometry,
    };

    #[cfg(all(feature = "ui", feature = "glass"))]
    pub use liquid_glass_ui::{
        GlassButton, GlassButtonSize, GlassButtonVariant, GlassIconButton, GlassTheme, Popover,
        PopoverItem, SegmentedControl, Slider, TabBar, TabItem, Toggle, Toolbar, ToolbarAction,
    };
}
