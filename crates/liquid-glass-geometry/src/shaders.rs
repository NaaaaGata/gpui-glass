use std::sync::OnceLock;

use gpui::{Shader, ShaderError, ShaderSource};

const SUPERELLIPSE_WGSL: &str = r#"
// True Lamé Superellipse SDF: |x/a|^n + |y/b|^n = 1 with gradient-normalized Euclidean distance.
// params[0].x = exponent n (2.0..12.0)
// params[0].y = border width in logical px
// params[0].z = inner specular rim opacity (0.0..1.0)
// params[0].w = inset in logical px (default 0.6 so outer tangent midpoints do not double-AA against bounds)
// colors[0] = fill color
// colors[1] = border / stroke color
fn geo_superellipse_sdf(p: vec2<f32>, half_size: vec2<f32>, n: f32) -> f32 {
    let hs = max(half_size, vec2<f32>(1.0));
    let q = max(abs(p) / hs, vec2<f32>(1e-5));
    let qn = pow(q, vec2<f32>(n));
    let sum = qn.x + qn.y;
    let inv_n = 1.0 / n;
    let g = pow(sum, inv_n) - 1.0;
    let factor = pow(sum, inv_n - 1.0);
    let grad = factor * vec2<f32>(pow(q.x, n - 1.0) / hs.x, pow(q.y, n - 1.0) / hs.y);
    return g / max(length(grad), 1e-5);
}

fn shade(input: ShaderInput) -> vec4<f32> {
    let n = clamp(input.params[0].x, 2.0, 12.0);
    let border_w = max(input.params[0].y, 0.0);
    let rim_strength = clamp(input.params[0].z, 0.0, 1.0);
    let inset = select(input.params[0].w, 0.6, input.params[0].w <= 0.0);

    let center = input.size * 0.5;
    let p = input.position - center;
    let hs = max(center - vec2<f32>(inset), vec2<f32>(1.0));
    let d = geo_superellipse_sdf(p, hs, n);

    let s = input.scale_factor;
    let outer_cov = coverage(d, s);
    if outer_cov <= 0.001 {
        return vec4<f32>(0.0);
    }

    let fill_col = input.colors[0];
    let stroke_col = input.colors[1];

    // Subtle interior dome shading proportional to normalized distance inside the curve
    var rgb = fill_col.rgb;
    var a = fill_col.a;

    if rim_strength > 0.001 {
        let bevel = exp(-max(-d, 0.0) * 0.14);
        let top_bias = clamp(0.5 - p.y / max(hs.y, 1.0), 0.0, 1.0);
        rgb = mix(rgb, vec3<f32>(1.0), bevel * top_bias * 0.16 * rim_strength);
    }

    if border_w > 0.01 && stroke_col.a > 0.001 {
        let inner_cov = coverage(d + border_w, s);
        let ring = clamp(outer_cov - inner_cov, 0.0, 1.0);
        let ring_w = ring * stroke_col.a;
        let fill_w = inner_cov * a;
        let out_a = ring_w + fill_w * (1.0 - ring_w);
        if out_a > 1e-4 {
            rgb = (stroke_col.rgb * ring_w + rgb * fill_w * (1.0 - ring_w)) / out_a;
        }
        return vec4<f32>(rgb, out_a);
    }

    return vec4<f32>(rgb, a * outer_cov);
}
"#;

const CURVATURE_COMPARE_WGSL: &str = r#"
// Side-by-side / overlaid curvature comparison shader for Geometry Playground.
// Visualizes an active continuous corner / squircle / superellipse / capsule / circle contour
// alongside a reference pure-circular (smoothing = 0.0) contour.
//
// params[0] = corner_radii (tl, tr, br, bl) in logical px
// params[1].x = corner_smoothing (0.0..1.0)
// params[1].y = superellipse_exponent (0.0 if piecewise continuous corner, >= 2.0 if Lamé superellipse)
// params[1].z = show_circular_overlay (0.0 or 1.0)
// params[1].w = stroke_width in logical px
// colors[0] = active shape fill
// colors[1] = active shape border
// colors[2] = circular reference overlay stroke
// colors[3] = tangent-reach tick / grid accent
const GEO_SQUIRCLE_REACH: f32 = 0.528665;

fn geo_pick_radius(pos: vec2<f32>, radii: vec4<f32>) -> f32 {
    var r = select(radii.z, radii.y, pos.y < 0.0);
    if pos.x < 0.0 {
        r = select(radii.w, radii.x, pos.y < 0.0);
    }
    return max(r, 0.0);
}

fn geo_corner_shape(radius: f32, smoothing: f32, half_size: vec2<f32>) -> vec2<f32> {
    let room = min(half_size.x, half_size.y);
    let r = clamp(radius, 0.0, room);
    if r <= 0.0 || smoothing <= 0.0 {
        return vec2<f32>(2.0, r);
    }
    let extent = max(r, min(r * (1.0 + GEO_SQUIRCLE_REACH * smoothing), room));
    let inset = (1.0 - 0.70710678) * r / max(extent, 1e-4);
    if inset <= 0.0 || inset >= 1.0 {
        return vec2<f32>(2.0, extent);
    }
    return vec2<f32>(max(-1.0 / log2(1.0 - inset), 2.0), extent);
}

fn geo_continuous_sdf(pos: vec2<f32>, half_size: vec2<f32>, radii: vec4<f32>, smoothing: f32) -> f32 {
    let r = geo_pick_radius(pos, radii);
    let shape = geo_corner_shape(r, smoothing, half_size);
    let exponent = shape.x;
    let extent = shape.y;

    let inner = max(half_size - vec2<f32>(extent), vec2<f32>(0.0));
    let d = abs(pos) - inner;
    let outside = max(d, vec2<f32>(0.0));
    let inside_part = min(max(d.x, d.y), 0.0) - extent;

    if outside.x <= 0.0 && outside.y <= 0.0 {
        return inside_part;
    }

    let safe = max(outside, vec2<f32>(1e-5));
    let scaled = safe / max(extent, 1e-4);
    let norm = pow(pow(scaled.x, exponent) + pow(scaled.y, exponent), 1.0 / exponent) * extent;
    let grad_scaled = pow(scaled, vec2<f32>(exponent - 1.0));
    let euclid = (norm - extent) / max(length(grad_scaled), 1e-5);
    return outside.x * 0.0 + euclid + min(max(d.x, d.y), 0.0);
}

fn geo_lame_sdf(p: vec2<f32>, half_size: vec2<f32>, n: f32) -> f32 {
    let hs = max(half_size, vec2<f32>(1.0));
    let q = max(abs(p) / hs, vec2<f32>(1e-5));
    let qn = pow(q, vec2<f32>(n));
    let sum = qn.x + qn.y;
    let inv_n = 1.0 / n;
    let g = pow(sum, inv_n) - 1.0;
    let factor = pow(sum, inv_n - 1.0);
    let grad = factor * vec2<f32>(pow(q.x, n - 1.0) / hs.x, pow(q.y, n - 1.0) / hs.y);
    return g / max(length(grad), 1e-5);
}

fn shade(input: ShaderInput) -> vec4<f32> {
    let radii = max(input.params[0], vec4<f32>(0.0));
    let smoothing = clamp(input.params[1].x, 0.0, 1.0);
    let lame_n = input.params[1].y;
    let show_overlay = input.params[1].z > 0.5;
    let stroke_w = max(input.params[1].w, 1.4);

    let center = input.size * 0.5;
    let p = input.position - center;
    // Inset slightly so stroke & overlay never get hard-clipped by bounding rect edge
    let pad = 2.0;
    let hs = max(center - vec2<f32>(pad), vec2<f32>(1.0));
    let s = input.scale_factor;

    var d_active = 0.0;
    if lame_n >= 2.0 {
        d_active = geo_lame_sdf(p, hs, clamp(lame_n, 2.0, 12.0));
    } else {
        d_active = geo_continuous_sdf(p, hs, radii, smoothing);
    }

    let d_circ = sd_rounded_rect(p, hs, radii);

    let fill_col = input.colors[0];
    let stroke_col = input.colors[1];
    let overlay_col = input.colors[2];
    let tick_col = input.colors[3];

    let fill_cov = coverage(d_active, s);
    let stroke_cov = clamp(coverage(d_active - stroke_w * 0.5, s) - coverage(d_active + stroke_w * 0.5, s), 0.0, 1.0);

    var out_rgb = vec3<f32>(0.0);
    var out_a = 0.0;

    // 1. Subtle fill inside active shape
    if fill_cov > 0.001 && fill_col.a > 0.001 {
        out_rgb = fill_col.rgb;
        out_a = fill_col.a * fill_cov;
    }

    // 2. Active shape crisp outline
    let active_a = stroke_cov * stroke_col.a;
    if active_a > 0.001 {
        let new_a = active_a + out_a * (1.0 - active_a);
        out_rgb = (stroke_col.rgb * active_a + out_rgb * out_a * (1.0 - active_a)) / max(new_a, 1e-4);
        out_a = new_a;
    }

    // 3. Reference circular arc dashed overlay drawn on top for clear curvature comparison
    if show_overlay {
        let circ_stroke = clamp(coverage(d_circ - 0.9, s) - coverage(d_circ + 0.9, s), 0.0, 1.0);
        let dash_phase = fract((p.x + p.y) * 0.11);
        let dash_mask = smoothstep(0.05, 0.12, dash_phase) * (1.0 - smoothstep(0.55, 0.62, dash_phase));
        let ref_a = circ_stroke * overlay_col.a * mix(0.25, 1.0, dash_mask);
        if ref_a > 0.001 {
            let new_a = ref_a + out_a * (1.0 - ref_a);
            out_rgb = (overlay_col.rgb * ref_a + out_rgb * out_a * (1.0 - ref_a)) / max(new_a, 1e-4);
            out_a = new_a;
        }
    }

    // 4. Tangent transition marker dots showing where continuous curve reaches straight edges
    if show_overlay && lame_n < 2.0 {
        let r = geo_pick_radius(p, radii);
        let cs = geo_corner_shape(r, smoothing, hs);
        let extent = cs.y;
        let sx = select(-1.0, 1.0, p.x >= 0.0);
        let sy = select(-1.0, 1.0, p.y >= 0.0);
        let mark_x = vec2<f32>(sx * max(hs.x - extent, 0.0), sy * hs.y);
        let mark_y = vec2<f32>(sx * hs.x, sy * max(hs.y - extent, 0.0));
        let d_mark = min(length(p - mark_x), length(p - mark_y)) - 3.2;
        let dot_a = coverage(d_mark, s) * tick_col.a;
        if dot_a > 0.001 {
            let new_a = dot_a + out_a * (1.0 - dot_a);
            out_rgb = (tick_col.rgb * dot_a + out_rgb * out_a * (1.0 - dot_a)) / max(new_a, 1e-4);
            out_a = new_a;
        }
    }

    return vec4<f32>(out_rgb, out_a);
}
"#;

/// Returns the cached GPU shader for true full-perimeter Lamé Superellipses (`|x/a|^n + |y/b|^n = 1`).
pub fn superellipse_shader() -> Result<Shader, ShaderError> {
    static LOCK: OnceLock<Shader> = OnceLock::new();
    if let Some(shader) = LOCK.get() {
        return Ok(*shader);
    }
    let shader = Shader::new(ShaderSource::new("liquid_glass_superellipse", SUPERELLIPSE_WGSL))?;
    let _ = LOCK.set(shader);
    Ok(shader)
}

/// Returns the cached GPU shader that renders an active geometry contour overlaid against
/// a pure-circular (`smoothing = 0.0`) reference contour and tangent-reach markers.
pub fn curvature_compare_shader() -> Result<Shader, ShaderError> {
    static LOCK: OnceLock<Shader> = OnceLock::new();
    if let Some(shader) = LOCK.get() {
        return Ok(*shader);
    }
    let shader = Shader::new(ShaderSource::new(
        "liquid_glass_curvature_compare",
        CURVATURE_COMPARE_WGSL,
    ))?;
    let _ = LOCK.set(shader);
    Ok(shader)
}

/// Validates both geometry shaders via naga without requiring a live window.
pub fn validate_geometry_shaders() -> Result<(), ShaderError> {
    let _ = superellipse_shader()?;
    let _ = curvature_compare_shader()?;
    Ok(())
}
