/// Logical width breakpoint separating compact mobile (`< 640pt`) from regular (`640..1024pt`).
pub const COMPACT_VIEWPORT_BREAKPOINT_PX: f32 = 640.0;

/// Logical width breakpoint separating regular (`640..1024pt`) from expanded (`>= 1024pt`).
pub const EXPANDED_VIEWPORT_BREAKPOINT_PX: f32 = 1024.0;

/// Target Apple-aligned operating system family.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TargetPlatform {
    MacOS,
    IOs,
    IpadOS,
}

impl TargetPlatform {
    pub const fn is_mac(self) -> bool {
        matches!(self, Self::MacOS)
    }

    pub const fn is_ios(self) -> bool {
        matches!(self, Self::IOs)
    }

    pub const fn is_ipados(self) -> bool {
        matches!(self, Self::IpadOS)
    }
}

impl Default for TargetPlatform {
    fn default() -> Self {
        detect_target_platform()
    }
}

/// Primary user input modality (strictly independent of viewport pixel width).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InputModality {
    Pointer,
    Touch,
    Hybrid,
}

impl InputModality {
    pub const fn has_touch(self) -> bool {
        matches!(self, Self::Touch | Self::Hybrid)
    }

    pub const fn has_pointer(self) -> bool {
        matches!(self, Self::Pointer | Self::Hybrid)
    }
}

impl Default for InputModality {
    fn default() -> Self {
        match detect_target_platform() {
            TargetPlatform::MacOS => Self::Pointer,
            TargetPlatform::IOs => Self::Touch,
            TargetPlatform::IpadOS => Self::Hybrid,
        }
    }
}

/// Window viewport size class derived dynamically from window logical width.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ViewportClass {
    /// Narrow single-column width (`< 640pt`, e.g., iPhone portrait or narrow Split View / window).
    Compact,
    /// Standard medium width (`640pt..1024pt`, e.g., iPad portrait / compact desktop).
    #[default]
    Regular,
    /// Wide multi-column width (`>= 1024pt`, e.g., macOS desktop or landscape iPad).
    Expanded,
}

/// Decoupled UI environment separating target platform, input modality, and viewport size class.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct UiEnvironment {
    pub platform: TargetPlatform,
    pub modality: InputModality,
    pub viewport: ViewportClass,
}

impl Default for UiEnvironment {
    fn default() -> Self {
        let platform = detect_target_platform();
        let modality = match platform {
            TargetPlatform::MacOS => InputModality::Pointer,
            TargetPlatform::IOs => InputModality::Touch,
            TargetPlatform::IpadOS => InputModality::Hybrid,
        };
        let viewport = match platform {
            TargetPlatform::IOs => ViewportClass::Compact,
            TargetPlatform::MacOS | TargetPlatform::IpadOS => ViewportClass::Regular,
        };
        Self {
            platform,
            modality,
            viewport,
        }
    }
}

impl UiEnvironment {
    pub const fn new(
        platform: TargetPlatform,
        modality: InputModality,
        viewport: ViewportClass,
    ) -> Self {
        Self {
            platform,
            modality,
            viewport,
        }
    }

    pub const fn macos_desktop() -> Self {
        Self::new(
            TargetPlatform::MacOS,
            InputModality::Pointer,
            ViewportClass::Expanded,
        )
    }

    pub const fn ios_touch() -> Self {
        Self::new(
            TargetPlatform::IOs,
            InputModality::Touch,
            ViewportClass::Compact,
        )
    }

    pub const fn ipados_touch() -> Self {
        Self::new(
            TargetPlatform::IpadOS,
            InputModality::Touch,
            ViewportClass::Regular,
        )
    }

    pub fn with_viewport_width(mut self, width_px: f32) -> Self {
        self.viewport = viewport_from_width(width_px);
        self
    }

    /// Returns `true` when minimum `44pt` touch ergonomics are required.
    ///
    /// Driven by `InputModality` (`Touch` / `Hybrid`), independent of viewport pixel width.
    pub const fn requires_touch_target(&self) -> bool {
        self.modality.has_touch()
    }

    /// Returns the platform/modality minimum interactive hit target in logical pixels (`44.0` or `28.0`).
    pub const fn min_hit_target_px(&self) -> f32 {
        if self.requires_touch_target() {
            44.0
        } else {
            28.0
        }
    }

    /// Returns `true` when mobile/iOS navigation chrome (centered nav title, mobile control spacing)
    /// should be used rather than macOS desktop chrome.
    ///
    /// Narrow `MacOS + Pointer + Compact` windows preserve macOS chrome/alignment.
    pub const fn uses_mobile_chrome(&self) -> bool {
        match self.platform {
            TargetPlatform::IOs => true,
            TargetPlatform::IpadOS => matches!(self.viewport, ViewportClass::Compact),
            TargetPlatform::MacOS => false,
        }
    }

    /// Returns `true` when keyboard/pointer desktop focus rings should be painted.
    pub const fn uses_desktop_focus(&self) -> bool {
        self.modality.has_pointer()
            && (matches!(self.platform, TargetPlatform::MacOS)
                || !matches!(self.viewport, ViewportClass::Compact))
    }

    /// Returns `true` when the viewport is narrower than `640pt` (`ViewportClass::Compact`).
    pub const fn is_compact_viewport(&self) -> bool {
        matches!(self.viewport, ViewportClass::Compact)
    }
}

/// Maps a logical viewport width in points/pixels to a [`ViewportClass`].
pub fn viewport_from_width(width_px: f32) -> ViewportClass {
    if width_px < COMPACT_VIEWPORT_BREAKPOINT_PX {
        ViewportClass::Compact
    } else if width_px < EXPANDED_VIEWPORT_BREAKPOINT_PX {
        ViewportClass::Regular
    } else {
        ViewportClass::Expanded
    }
}

/// Detects the compile-time target OS family (`MacOS`, `IOs`, `IpadOS`).
pub const fn detect_target_platform() -> TargetPlatform {
    #[cfg(target_os = "ios")]
    {
        TargetPlatform::IOs
    }
    #[cfg(not(target_os = "ios"))]
    {
        TargetPlatform::MacOS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewport_class_maps_width_cleanly() {
        assert_eq!(viewport_from_width(430.0), ViewportClass::Compact);
        assert_eq!(viewport_from_width(639.9), ViewportClass::Compact);
        assert_eq!(viewport_from_width(640.0), ViewportClass::Regular);
        assert_eq!(viewport_from_width(1023.9), ViewportClass::Regular);
        assert_eq!(viewport_from_width(1024.0), ViewportClass::Expanded);
    }

    #[test]
    fn platform_and_modality_are_independent_of_viewport_width() {
        let narrow_mac = UiEnvironment::new(
            TargetPlatform::MacOS,
            InputModality::Pointer,
            viewport_from_width(430.0),
        );
        assert!(!narrow_mac.requires_touch_target());
        assert!((narrow_mac.min_hit_target_px() - 28.0).abs() < 1e-6);
        assert!(!narrow_mac.uses_mobile_chrome());
        assert!(narrow_mac.uses_desktop_focus());
        assert!(narrow_mac.is_compact_viewport());

        let wide_ipad_touch = UiEnvironment::new(
            TargetPlatform::IpadOS,
            InputModality::Touch,
            viewport_from_width(1024.0),
        );
        assert!(wide_ipad_touch.requires_touch_target());
        assert!((wide_ipad_touch.min_hit_target_px() - 44.0).abs() < 1e-6);
        assert!(!wide_ipad_touch.uses_mobile_chrome());
        assert!(!wide_ipad_touch.uses_desktop_focus());

        let hybrid_ipad = UiEnvironment::new(
            TargetPlatform::IpadOS,
            InputModality::Hybrid,
            viewport_from_width(1024.0),
        );
        assert!(hybrid_ipad.requires_touch_target());
        assert!((hybrid_ipad.min_hit_target_px() - 44.0).abs() < 1e-6);
        assert!(hybrid_ipad.uses_desktop_focus());

        let ios_phone = UiEnvironment::ios_touch();
        assert!(ios_phone.requires_touch_target());
        assert!((ios_phone.min_hit_target_px() - 44.0).abs() < 1e-6);
        assert!(ios_phone.uses_mobile_chrome());
        assert!(!ios_phone.uses_desktop_focus());
    }
}
