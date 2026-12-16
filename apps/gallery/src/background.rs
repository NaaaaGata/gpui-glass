use gpui::{
    AnyElement, Bounds, IntoElement, ParentElement, PathBuilder, SharedString, Styled, canvas, div,
    fill, hsla, linear_color_stop, linear_gradient, pattern_slash, point, px, size,
};
use liquid_glass_engine::GlassThemeMode;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BackgroundPattern {
    #[default]
    GridAndOrbs,
    OpticalStripes,
    TextAndShapes,
}

impl BackgroundPattern {
    pub fn from_index(idx: usize) -> Self {
        match idx {
            1 => Self::OpticalStripes,
            2 => Self::TextAndShapes,
            _ => Self::GridAndOrbs,
        }
    }

    pub fn index(self) -> usize {
        match self {
            Self::GridAndOrbs => 0,
            Self::OpticalStripes => 1,
            Self::TextAndShapes => 2,
        }
    }
}

/// Renders a high-contrast animated backdrop of geometric grids, moving colorful shapes,
/// diagonal bars, and drifting text so optical refraction, chromatic dispersion, blur,
/// and adaptive contrast are immediately observable behind every glass component.
pub fn render_animated_background(
    phase: f32,
    pattern: BackgroundPattern,
    mode: GlassThemeMode,
) -> AnyElement {
    let base_bg = match (pattern, mode) {
        (BackgroundPattern::GridAndOrbs, GlassThemeMode::Light) => linear_gradient(
            135.0,
            linear_color_stop(hsla(0.57, 0.42, 0.90, 1.0), 0.0),
            linear_color_stop(hsla(0.84, 0.36, 0.88, 1.0), 1.0),
        ),
        (BackgroundPattern::GridAndOrbs, GlassThemeMode::Dark) => linear_gradient(
            135.0,
            linear_color_stop(hsla(0.62, 0.44, 0.09, 1.0), 0.0),
            linear_color_stop(hsla(0.76, 0.42, 0.13, 1.0), 1.0),
        ),
        (BackgroundPattern::OpticalStripes, GlassThemeMode::Light) => linear_gradient(
            120.0,
            linear_color_stop(hsla(0.08, 0.65, 0.92, 1.0), 0.0),
            linear_color_stop(hsla(0.55, 0.55, 0.88, 1.0), 1.0),
        ),
        (BackgroundPattern::OpticalStripes, GlassThemeMode::Dark) => linear_gradient(
            120.0,
            linear_color_stop(hsla(0.64, 0.35, 0.08, 1.0), 0.0),
            linear_color_stop(hsla(0.92, 0.42, 0.12, 1.0), 1.0),
        ),
        (BackgroundPattern::TextAndShapes, GlassThemeMode::Light) => linear_gradient(
            155.0,
            linear_color_stop(hsla(0.47, 0.38, 0.89, 1.0), 0.0),
            linear_color_stop(hsla(0.62, 0.40, 0.92, 1.0), 1.0),
        ),
        (BackgroundPattern::TextAndShapes, GlassThemeMode::Dark) => linear_gradient(
            155.0,
            linear_color_stop(hsla(0.59, 0.36, 0.08, 1.0), 0.0),
            linear_color_stop(hsla(0.68, 0.40, 0.11, 1.0), 1.0),
        ),
    };

    let grid_canvas = canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let w = f32::from(bounds.size.width);
            let h = f32::from(bounds.size.height);

            let minor_color = if mode.is_dark() {
                hsla(0.58, 0.35, 0.78, 0.12)
            } else {
                hsla(0.62, 0.30, 0.20, 0.12)
            };
            let major_color = if mode.is_dark() {
                hsla(0.54, 0.55, 0.72, 0.26)
            } else {
                hsla(0.60, 0.45, 0.24, 0.26)
            };

            // Drifting geometric grid lines (24px minor, 96px major)
            let drift_x = (phase * 18.0) % 96.0;
            let drift_y = (phase * 12.0) % 96.0;
            let step = 24.0;
            let mut x = -96.0 + drift_x;
            let mut idx = 0_i32;
            while x < w + 24.0 {
                let is_major = idx % 4 == 0;
                let line_w = if is_major { 1.6 } else { 1.0 };
                let color = if is_major { major_color } else { minor_color };
                window.paint_quad(fill(
                    Bounds::new(
                        point(bounds.origin.x + px(x), bounds.origin.y),
                        size(px(line_w), bounds.size.height),
                    ),
                    color,
                ));
                x += step;
                idx += 1;
            }
            let mut y = -96.0 + drift_y;
            let mut idy = 0_i32;
            while y < h + 24.0 {
                let is_major = idy % 4 == 0;
                let line_h = if is_major { 1.6 } else { 1.0 };
                let color = if is_major { major_color } else { minor_color };
                window.paint_quad(fill(
                    Bounds::new(
                        point(bounds.origin.x, bounds.origin.y + px(y)),
                        size(bounds.size.width, px(line_h)),
                    ),
                    color,
                ));
                y += step;
                idy += 1;
            }

            // Moving vibrant orbs & capsules that vividly test refraction + chromatic dispersion
            let shapes = [
                (0.22, 0.30, 0.18, 0.14, 0.55, 130.0, hsla(0.54, 0.94, 0.52, 0.88)),
                (0.62, 0.28, 0.20, 0.18, 0.78, 110.0, hsla(0.96, 0.90, 0.56, 0.86)),
                (0.42, 0.66, 0.22, 0.15, 0.62, 150.0, hsla(0.77, 0.88, 0.58, 0.82)),
                (0.76, 0.72, 0.16, 0.16, -0.85, 105.0, hsla(0.11, 0.95, 0.56, 0.85)),
                (0.16, 0.74, 0.15, 0.12, 0.92, 95.0, hsla(0.41, 0.88, 0.48, 0.85)),
            ];
            for (cx_f, cy_f, rx_f, ry_f, speed, radius, col) in shapes {
                let cx = w * (cx_f + rx_f * (phase * speed).cos());
                let cy = h * (cy_f + ry_f * (phase * speed * 1.17).sin());
                let b = Bounds::new(
                    point(bounds.origin.x + px(cx - radius), bounds.origin.y + px(cy - radius)),
                    size(px(radius * 2.0), px(radius * 2.0)),
                );
                window.paint_quad(fill(b, col).corner_radii(px(radius)));
            }

            // Moving high-contrast rotating polygon / rings for sharp refractive edge distortion
            for ring_idx in 0..3 {
                let angle = phase * (0.45 + ring_idx as f32 * 0.22) * if ring_idx % 2 == 0 { 1.0 } else { -1.0 };
                let r_center = point(
                    bounds.origin.x + px(w * (0.28 + 0.22 * ring_idx as f32) + 60.0 * (phase * 0.7).sin()),
                    bounds.origin.y + px(h * (0.35 + 0.16 * (ring_idx % 2) as f32) + 45.0 * (phase * 0.6).cos()),
                );
                let mut pb = PathBuilder::stroke(px(4.5));
                let radius = 58.0 + ring_idx as f32 * 22.0;
                for s in 0..=6 {
                    let a = angle + (s as f32) * std::f32::consts::TAU / 6.0;
                    let p = point(r_center.x + px(radius * a.cos()), r_center.y + px(radius * a.sin()));
                    if s == 0 {
                        pb.move_to(p);
                    } else {
                        pb.line_to(p);
                    }
                }
                pb.close();
                if let Ok(path) = pb.build() {
                    let stroke_col = if mode.is_dark() {
                        hsla(0.14 + ring_idx as f32 * 0.25, 0.95, 0.64, 0.85)
                    } else {
                        hsla(0.62 + ring_idx as f32 * 0.22, 0.90, 0.42, 0.78)
                    };
                    window.paint_path(path, stroke_col);
                }
            }

            // High-contrast floating bar strips
            if matches!(pattern, BackgroundPattern::OpticalStripes | BackgroundPattern::TextAndShapes) {
                for i in 0..5 {
                    let bar_y = ((phase * 52.0 + i as f32 * 165.0) % (h + 120.0)) - 60.0;
                    let bar_col = if i % 2 == 0 {
                        if mode.is_dark() { hsla(0.52, 0.92, 0.56, 0.55) } else { hsla(0.62, 0.75, 0.24, 0.45) }
                    } else {
                        if mode.is_dark() { hsla(0.95, 0.92, 0.60, 0.55) } else { hsla(0.96, 0.88, 0.52, 0.45) }
                    };
                    window.paint_quad(
                        fill(
                            Bounds::new(
                                point(bounds.origin.x + px(40.0), bounds.origin.y + px(bar_y)),
                                size(px(w - 80.0), px(18.0)),
                            ),
                            bar_col,
                        )
                        .corner_radii(px(9.0)),
                    );
                }
            }
        },
    )
    .absolute()
    .inset_0();

    // Subtle drifting typography strips (full contrast only in TextAndShapes mode)
    let is_text_mode = matches!(pattern, BackgroundPattern::TextAndShapes);
    let text_color = if mode.is_dark() {
        hsla(0.0, 0.0, 0.98, if is_text_mode { 0.65 } else { 0.14 })
    } else {
        hsla(0.62, 0.30, 0.14, if is_text_mode { 0.65 } else { 0.14 })
    };
    let text_accent = if mode.is_dark() {
        hsla(0.53, 0.95, 0.68, if is_text_mode { 0.72 } else { 0.16 })
    } else {
        hsla(0.58, 0.92, 0.40, if is_text_mode { 0.72 } else { 0.16 })
    };

    let offset_a = ((phase * 44.0) % 420.0) - 210.0;
    let offset_b = -((phase * 36.0) % 420.0) + 120.0;

    let mut root = div()
        .absolute()
        .inset_0()
        .overflow_hidden()
        .bg(base_bg);

    if matches!(pattern, BackgroundPattern::OpticalStripes) {
        let stripe_col = if mode.is_dark() {
            hsla(0.0, 0.0, 1.0, 0.14)
        } else {
            hsla(0.62, 0.28, 0.18, 0.14)
        };
        root = root.child(
            div()
                .absolute()
                .inset_0()
                .bg(pattern_slash(stripe_col, 14.0, 26.0)),
        );
    }

    root.child(grid_canvas)
        .child(
            div()
                .absolute()
                .top(px(188.0))
                .left(px(offset_a))
                .text_size(px(30.0))
                .font_weight(gpui::FontWeight::EXTRA_BOLD)
                .text_color(text_color)
                .whitespace_nowrap()
                .child(SharedString::from(
                    "OPTICAL REFRACTION • CHROMATIC DISPERSION • 0123456789 • LIQUID GLASS • GPU METAL • OPTICAL REFRACTION",
                )),
        )
        .child(
            div()
                .absolute()
                .top(px(585.0))
                .left(px(offset_b))
                .text_size(px(26.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(text_accent)
                .whitespace_nowrap()
                .child(SharedString::from(
                    "SNELL BEVEL LENS • SUPERELLIPSE SDF • SMOOTH-MIN MORPHING • 0123456789 • DUAL KAWASE BLUR • SNELL BEVEL LENS",
                )),
        )
        .child(
            div()
                .absolute()
                .top(px(740.0))
                .left(px(offset_a * 0.8))
                .text_size(px(28.0))
                .font_weight(gpui::FontWeight::EXTRA_BOLD)
                .text_color(text_color)
                .whitespace_nowrap()
                .child(SharedString::from(
                    "ADAPTIVE LUMINANCE CONTRAST • FRESNEL RIM HIGHLIGHT • CAUSTIC BOUNCE • LIQUID GLASS • ADAPTIVE CONTRAST",
                )),
        )
        .into_any_element()
}
