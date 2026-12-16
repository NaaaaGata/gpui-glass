//! Core Liquid Glass material model, morphing kinematics, adaptive contrast,
//! and GPUI painting primitives separated from high-level UI components.

mod contrast;
mod element;
mod material;
mod morph;

pub use contrast::GlassPalette;
pub use element::{GlassSurface, glass_surface, paint_glass_surface, paint_glass_with_geometry};
pub use material::{GlassMaterial, GlassPreset, GlassThemeMode};
pub use morph::{
    GlassMorphConfig, GlassMorphPartner, SpringState, lerp_bounds, lerp_corners, lerp_f32,
    smoothstep,
};
