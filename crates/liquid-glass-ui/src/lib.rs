//! Native interactive Continuous Geometry & (optional) Liquid Glass UI component library
//! built on [`liquid_glass_geometry`], GPUI, and optionally `liquid_glass_engine`.
//!
//! Disable the default `glass` feature (`default-features = false`) to use Continuous Geometry,
//! Japanese IME [`TextInput`], [`ScrollContainer`], and all structural components without any
//! Liquid Glass shader/rendering dependency.

pub mod components;
mod icons;
mod theme;

pub use components::{
    Avatar, AvatarShape, AvatarStatus, CapsuleButton, CircularButton, ConcentricContainer,
    ContinuousCard, FormLayout, FormSection, GroupedInlineInput, InputFocusStyle, InsetGroupedList,
    MultilineInput, NavigationHeader, ScrollContainer, SearchField, SecureInput, SecureInputStyle,
    SettingsAccessory, SettingsRow, SettingsSection, StandaloneInput, StandaloneInputShape,
    SurfaceButtonSize, SurfaceButtonVariant, TextInput, TextInputState, TextInputVariant,
    bind_text_input_keys,
};
#[cfg(feature = "glass")]
pub use components::{
    GlassButton, GlassButtonSize, GlassButtonVariant, GlassIconButton, Popover, PopoverItem,
    SegmentedControl, Slider, TabBar, TabItem, Toggle, Toolbar, ToolbarAction,
};
pub use icons::{GlassIcon, icon_element};
#[cfg(feature = "glass")]
pub use theme::GlassTheme;
pub use theme::{
    SurfacePalette, default_cjk_font_family, resolve_ui_environment, set_ui_environment,
};

#[cfg(test)]
mod tests {
    use super::*;
    use liquid_glass_geometry::{CornerRadii, CornerSmoothing, ThemeMode};

    #[test]
    fn concentric_container_and_card_derive_inner_radii() {
        let palette = SurfacePalette::for_mode(ThemeMode::Light);
        let container = ConcentricContainer::new("outer", 26.0, 12.0);
        let inner = container.inner_concentric();
        assert_eq!(inner.radii, CornerRadii::all(14.0));
        assert!((inner.smoothing - CornerSmoothing::APPLE_CONTINUOUS).abs() < 1e-5);

        let card = ContinuousCard::new("card", palette).radius(20.0).padding(8.0);
        assert_eq!(card.inner_concentric().radii, CornerRadii::all(12.0));
    }
}
