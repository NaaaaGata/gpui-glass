use gpui::{AnyElement, Hsla, IntoElement, PathBuilder, Pixels, Styled, canvas, point, px};

/// Custom geometric vector icons rendered natively via GPUI `PathBuilder`
/// (zero third-party icon fonts or proprietary assets).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GlassIcon {
    Play,
    Pause,
    Plus,
    Star,
    Sliders,
    Sun,
    Moon,
    Search,
    Share,
    Layers,
    Sparkle,
    Check,
    Close,
    Home,
    Compass,
    Palette,
    Info,
    ChevronRight,
    Back,
    User,
    Bell,
    Shield,
    Lock,
    Shapes,
}

/// Builds a crisp GPUI vector icon element sized to `size` and tinted with `color`.
pub fn icon_element(icon: GlassIcon, size: Pixels, color: Hsla) -> AnyElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let s = bounds.size.width.min(bounds.size.height);
            let ox = bounds.origin.x + (bounds.size.width - s) * 0.5;
            let oy = bounds.origin.y + (bounds.size.height - s) * 0.5;
            let pt = |nx: f32, ny: f32| point(ox + s * nx, oy + s * ny);
            let s_px = f32::from(s);
            let stroke_w = px((s_px * 0.105).max(1.35));

            match icon {
                GlassIcon::Play => {
                    let mut b = PathBuilder::fill();
                    b.move_to(pt(0.28, 0.18));
                    b.line_to(pt(0.84, 0.50));
                    b.line_to(pt(0.28, 0.82));
                    b.close();
                    if let Ok(path) = b.build() {
                        window.paint_path(path, color);
                    }
                }
                GlassIcon::Pause => {
                    let mut b = PathBuilder::stroke(px((s_px * 0.14).max(1.8)));
                    b.move_to(pt(0.35, 0.22));
                    b.line_to(pt(0.35, 0.78));
                    b.move_to(pt(0.65, 0.22));
                    b.line_to(pt(0.65, 0.78));
                    if let Ok(path) = b.build() {
                        window.paint_path(path, color);
                    }
                }
                GlassIcon::Plus => {
                    let mut b = PathBuilder::stroke(stroke_w);
                    b.move_to(pt(0.50, 0.20));
                    b.line_to(pt(0.50, 0.80));
                    b.move_to(pt(0.20, 0.50));
                    b.line_to(pt(0.80, 0.50));
                    if let Ok(path) = b.build() {
                        window.paint_path(path, color);
                    }
                }
                GlassIcon::Close => {
                    let mut b = PathBuilder::stroke(stroke_w);
                    b.move_to(pt(0.24, 0.24));
                    b.line_to(pt(0.76, 0.76));
                    b.move_to(pt(0.76, 0.24));
                    b.line_to(pt(0.24, 0.76));
                    if let Ok(path) = b.build() {
                        window.paint_path(path, color);
                    }
                }
                GlassIcon::Check => {
                    let mut b = PathBuilder::stroke(stroke_w);
                    b.move_to(pt(0.20, 0.54));
                    b.line_to(pt(0.42, 0.74));
                    b.line_to(pt(0.82, 0.28));
                    if let Ok(path) = b.build() {
                        window.paint_path(path, color);
                    }
                }
                GlassIcon::Star => {
                    let mut b = PathBuilder::stroke(stroke_w);
                    let outer = 0.36_f32;
                    let inner = 0.16_f32;
                    for i in 0..10 {
                        let angle = -std::f32::consts::FRAC_PI_2
                            + (i as f32) * std::f32::consts::PI / 5.0;
                        let r = if i % 2 == 0 { outer } else { inner };
                        let p = pt(0.50 + r * angle.cos(), 0.52 + r * angle.sin());
                        if i == 0 {
                            b.move_to(p);
                        } else {
                            b.line_to(p);
                        }
                    }
                    b.close();
                    if let Ok(path) = b.build() {
                        window.paint_path(path, color);
                    }
                }
                GlassIcon::Sliders => {
                    let mut b = PathBuilder::stroke(stroke_w);
                    for (y, kx) in [(0.28, 0.36), (0.50, 0.66), (0.72, 0.44)] {
                        b.move_to(pt(0.16, y));
                        b.line_to(pt(kx - 0.08, y));
                        b.move_to(pt(kx + 0.08, y));
                        b.line_to(pt(0.84, y));
                        b.move_to(pt(kx, y - 0.08));
                        b.line_to(pt(kx, y + 0.08));
                    }
                    if let Ok(path) = b.build() {
                        window.paint_path(path, color);
                    }
                }
                GlassIcon::Sun => {
                    let mut b = PathBuilder::stroke(stroke_w);
                    let r = 0.17;
                    for i in 0..=16 {
                        let a = (i as f32) * std::f32::consts::TAU / 16.0;
                        let p = pt(0.50 + r * a.cos(), 0.50 + r * a.sin());
                        if i == 0 {
                            b.move_to(p);
                        } else {
                            b.line_to(p);
                        }
                    }
                    for i in 0..8 {
                        let a = (i as f32) * std::f32::consts::FRAC_PI_4;
                        b.move_to(pt(0.50 + 0.27 * a.cos(), 0.50 + 0.27 * a.sin()));
                        b.line_to(pt(0.50 + 0.37 * a.cos(), 0.50 + 0.37 * a.sin()));
                    }
                    if let Ok(path) = b.build() {
                        window.paint_path(path, color);
                    }
                }
                GlassIcon::Moon => {
                    let mut b = PathBuilder::stroke(stroke_w);
                    let r = 0.31_f32;
                    let a_start = 0.18_f32;
                    let a_end = 4.52_f32;
                    let steps = 20;
                    let p_start_x = 0.50 + r * a_start.cos();
                    let p_start_y = 0.50 + r * a_start.sin();
                    let p_end_x = 0.50 + r * a_end.cos();
                    let p_end_y = 0.50 + r * a_end.sin();
                    for i in 0..=steps {
                        let t = i as f32 / steps as f32;
                        let a = a_start + (a_end - a_start) * t;
                        let p = pt(0.50 + r * a.cos(), 0.50 + r * a.sin());
                        if i == 0 {
                            b.move_to(p);
                        } else {
                            b.line_to(p);
                        }
                    }
                    let (ctrl_x, ctrl_y) = (0.36_f32, 0.64_f32);
                    for i in 1..=steps {
                        let t = i as f32 / steps as f32;
                        let omt = 1.0 - t;
                        let x = omt * omt * p_end_x + 2.0 * omt * t * ctrl_x + t * t * p_start_x;
                        let y = omt * omt * p_end_y + 2.0 * omt * t * ctrl_y + t * t * p_start_y;
                        b.line_to(pt(x, y));
                    }
                    b.close();
                    if let Ok(path) = b.build() {
                        window.paint_path(path, color);
                    }
                }
                GlassIcon::Search => {
                    let mut b = PathBuilder::stroke(stroke_w);
                    let r = 0.23;
                    for i in 0..=18 {
                        let a = (i as f32) * std::f32::consts::TAU / 18.0;
                        let p = pt(0.43 + r * a.cos(), 0.43 + r * a.sin());
                        if i == 0 {
                            b.move_to(p);
                        } else {
                            b.line_to(p);
                        }
                    }
                    b.move_to(pt(0.60, 0.60));
                    b.line_to(pt(0.82, 0.82));
                    if let Ok(path) = b.build() {
                        window.paint_path(path, color);
                    }
                }
                GlassIcon::Share => {
                    let mut b = PathBuilder::stroke(stroke_w);
                    b.move_to(pt(0.50, 0.60));
                    b.line_to(pt(0.50, 0.18));
                    b.move_to(pt(0.32, 0.34));
                    b.line_to(pt(0.50, 0.18));
                    b.line_to(pt(0.68, 0.34));
                    b.move_to(pt(0.24, 0.46));
                    b.line_to(pt(0.24, 0.80));
                    b.line_to(pt(0.76, 0.80));
                    b.line_to(pt(0.76, 0.46));
                    if let Ok(path) = b.build() {
                        window.paint_path(path, color);
                    }
                }
                GlassIcon::Layers => {
                    let mut b = PathBuilder::stroke(stroke_w);
                    b.move_to(pt(0.50, 0.18));
                    b.line_to(pt(0.84, 0.36));
                    b.line_to(pt(0.50, 0.54));
                    b.line_to(pt(0.16, 0.36));
                    b.close();
                    b.move_to(pt(0.18, 0.54));
                    b.line_to(pt(0.50, 0.71));
                    b.line_to(pt(0.82, 0.54));
                    b.move_to(pt(0.18, 0.69));
                    b.line_to(pt(0.50, 0.85));
                    b.line_to(pt(0.82, 0.69));
                    if let Ok(path) = b.build() {
                        window.paint_path(path, color);
                    }
                }
                GlassIcon::Sparkle => {
                    let mut b = PathBuilder::stroke(stroke_w);
                    b.move_to(pt(0.50, 0.14));
                    b.line_to(pt(0.58, 0.42));
                    b.line_to(pt(0.86, 0.50));
                    b.line_to(pt(0.58, 0.58));
                    b.line_to(pt(0.50, 0.86));
                    b.line_to(pt(0.42, 0.58));
                    b.line_to(pt(0.14, 0.50));
                    b.line_to(pt(0.42, 0.42));
                    b.close();
                    if let Ok(path) = b.build() {
                        window.paint_path(path, color);
                    }
                }
                GlassIcon::Home => {
                    let mut b = PathBuilder::stroke(stroke_w);
                    b.move_to(pt(0.16, 0.46));
                    b.line_to(pt(0.50, 0.18));
                    b.line_to(pt(0.84, 0.46));
                    b.move_to(pt(0.26, 0.42));
                    b.line_to(pt(0.26, 0.82));
                    b.line_to(pt(0.74, 0.82));
                    b.line_to(pt(0.74, 0.42));
                    if let Ok(path) = b.build() {
                        window.paint_path(path, color);
                    }
                }
                GlassIcon::Compass => {
                    let mut b = PathBuilder::stroke(stroke_w);
                    let r = 0.34;
                    for i in 0..=20 {
                        let a = (i as f32) * std::f32::consts::TAU / 20.0;
                        let p = pt(0.50 + r * a.cos(), 0.50 + r * a.sin());
                        if i == 0 {
                            b.move_to(p);
                        } else {
                            b.line_to(p);
                        }
                    }
                    b.move_to(pt(0.38, 0.62));
                    b.line_to(pt(0.46, 0.46));
                    b.line_to(pt(0.64, 0.36));
                    b.line_to(pt(0.54, 0.54));
                    b.close();
                    if let Ok(path) = b.build() {
                        window.paint_path(path, color);
                    }
                }
                GlassIcon::Palette => {
                    let mut b = PathBuilder::stroke(stroke_w);
                    let r = 0.34;
                    for i in 0..=18 {
                        let a = (i as f32) * std::f32::consts::TAU / 18.0;
                        let p = pt(0.50 + r * a.cos(), 0.50 + r * a.sin());
                        if i == 0 {
                            b.move_to(p);
                        } else {
                            b.line_to(p);
                        }
                    }
                    for (dx, dy) in [(0.36, 0.42), (0.50, 0.32), (0.64, 0.44)] {
                        b.move_to(pt(dx - 0.03, dy));
                        b.line_to(pt(dx + 0.03, dy));
                    }
                    if let Ok(path) = b.build() {
                        window.paint_path(path, color);
                    }
                }
                GlassIcon::Info => {
                    let mut b = PathBuilder::stroke(stroke_w);
                    let r = 0.34;
                    for i in 0..=20 {
                        let a = (i as f32) * std::f32::consts::TAU / 20.0;
                        let p = pt(0.50 + r * a.cos(), 0.50 + r * a.sin());
                        if i == 0 {
                            b.move_to(p);
                        } else {
                            b.line_to(p);
                        }
                    }
                    b.move_to(pt(0.50, 0.46));
                    b.line_to(pt(0.50, 0.70));
                    b.move_to(pt(0.50, 0.32));
                    b.line_to(pt(0.50, 0.34));
                    if let Ok(path) = b.build() {
                        window.paint_path(path, color);
                    }
                }
                GlassIcon::ChevronRight => {
                    let mut b = PathBuilder::stroke(stroke_w);
                    b.move_to(pt(0.38, 0.22));
                    b.line_to(pt(0.66, 0.50));
                    b.line_to(pt(0.38, 0.78));
                    if let Ok(path) = b.build() {
                        window.paint_path(path, color);
                    }
                }
                GlassIcon::Back => {
                    let mut b = PathBuilder::stroke(stroke_w);
                    b.move_to(pt(0.62, 0.22));
                    b.line_to(pt(0.34, 0.50));
                    b.line_to(pt(0.62, 0.78));
                    if let Ok(path) = b.build() {
                        window.paint_path(path, color);
                    }
                }
                GlassIcon::User => {
                    let mut b = PathBuilder::stroke(stroke_w);
                    let r = 0.16;
                    for i in 0..=16 {
                        let a = (i as f32) * std::f32::consts::TAU / 16.0;
                        let p = pt(0.50 + r * a.cos(), 0.34 + r * a.sin());
                        if i == 0 {
                            b.move_to(p);
                        } else {
                            b.line_to(p);
                        }
                    }
                    b.move_to(pt(0.22, 0.80));
                    b.line_to(pt(0.30, 0.64));
                    b.line_to(pt(0.50, 0.58));
                    b.line_to(pt(0.70, 0.64));
                    b.line_to(pt(0.78, 0.80));
                    if let Ok(path) = b.build() {
                        window.paint_path(path, color);
                    }
                }
                GlassIcon::Bell => {
                    let mut b = PathBuilder::stroke(stroke_w);
                    b.move_to(pt(0.26, 0.66));
                    b.line_to(pt(0.32, 0.34));
                    b.line_to(pt(0.50, 0.22));
                    b.line_to(pt(0.68, 0.34));
                    b.line_to(pt(0.74, 0.66));
                    b.close();
                    b.move_to(pt(0.20, 0.66));
                    b.line_to(pt(0.80, 0.66));
                    b.move_to(pt(0.43, 0.76));
                    b.line_to(pt(0.57, 0.76));
                    if let Ok(path) = b.build() {
                        window.paint_path(path, color);
                    }
                }
                GlassIcon::Shield => {
                    let mut b = PathBuilder::stroke(stroke_w);
                    b.move_to(pt(0.50, 0.16));
                    b.line_to(pt(0.80, 0.28));
                    b.line_to(pt(0.74, 0.60));
                    b.line_to(pt(0.50, 0.84));
                    b.line_to(pt(0.26, 0.60));
                    b.line_to(pt(0.20, 0.28));
                    b.close();
                    if let Ok(path) = b.build() {
                        window.paint_path(path, color);
                    }
                }
                GlassIcon::Lock => {
                    let mut b = PathBuilder::stroke(stroke_w);
                    b.move_to(pt(0.24, 0.46));
                    b.line_to(pt(0.76, 0.46));
                    b.line_to(pt(0.76, 0.82));
                    b.line_to(pt(0.24, 0.82));
                    b.close();
                    b.move_to(pt(0.34, 0.46));
                    b.line_to(pt(0.34, 0.28));
                    b.line_to(pt(0.50, 0.20));
                    b.line_to(pt(0.66, 0.28));
                    b.line_to(pt(0.66, 0.46));
                    if let Ok(path) = b.build() {
                        window.paint_path(path, color);
                    }
                }
                GlassIcon::Shapes => {
                    let mut b = PathBuilder::stroke(stroke_w);
                    // Rounded square + circle outline
                    b.move_to(pt(0.18, 0.22));
                    b.line_to(pt(0.54, 0.22));
                    b.line_to(pt(0.54, 0.58));
                    b.line_to(pt(0.18, 0.58));
                    b.close();
                    let r = 0.20;
                    for i in 0..=14 {
                        let a = (i as f32) * std::f32::consts::TAU / 14.0;
                        let p = pt(0.64 + r * a.cos(), 0.64 + r * a.sin());
                        if i == 0 {
                            b.move_to(p);
                        } else {
                            b.line_to(p);
                        }
                    }
                    if let Ok(path) = b.build() {
                        window.paint_path(path, color);
                    }
                }
            }
        },
    )
    .size(size)
    .into_any_element()
}
