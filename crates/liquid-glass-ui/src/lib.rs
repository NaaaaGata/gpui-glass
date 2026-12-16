//! Native interactive Liquid Glass & Continuous Geometry UI component library
//! built on [`liquid_glass_geometry`], [`liquid_glass_engine`], and GPUI.

pub mod components;
mod icons;
mod theme;

pub use components::{
    Avatar, AvatarShape, AvatarStatus, CapsuleButton, CircularButton, ConcentricContainer,
    ContinuousCard, FormSection, GlassButton, GlassButtonSize, GlassButtonVariant,
    GlassIconButton, InsetGroupedList, NavigationHeader, Popover, PopoverItem,
    SegmentedControl, SettingsAccessory, SettingsRow, SettingsSection, Slider,
    SurfaceButtonSize, SurfaceButtonVariant, TabBar, TabItem, Toggle, Toolbar, ToolbarAction,
};
pub use icons::{GlassIcon, icon_element};
pub use theme::{GlassTheme, SurfacePalette};

#[cfg(test)]
mod tests {
    use super::*;
    use liquid_glass_engine::GlassThemeMode;
    use liquid_glass_geometry::{CornerRadii, CornerSmoothing};

    #[test]
    fn concentric_container_and_card_derive_inner_radii() {
        let palette = SurfacePalette::for_mode(GlassThemeMode::Light);
        let container = ConcentricContainer::new("outer", 26.0, 12.0);
        let inner = container.inner_concentric();
        assert_eq!(inner.radii, CornerRadii::all(14.0));
        assert!((inner.smoothing - CornerSmoothing::APPLE_CONTINUOUS).abs() < 1e-5);

        let card = ContinuousCard::new("card", palette).radius(20.0).padding(8.0);
        assert_eq!(card.inner_concentric().radii, CornerRadii::all(12.0));
    }
}
