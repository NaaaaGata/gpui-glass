use gpui::{Bounds, Corners, Pixels, point, px, size};

/// Secondary rounded-rectangle shape to fuse with the primary Liquid Glass surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlassMorphPartner {
    pub bounds: Bounds<Pixels>,
    pub corner_radii: Corners<Pixels>,
}

/// GPU smooth-min liquid fusion configuration.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GlassMorphConfig {
    pub partner: Option<GlassMorphPartner>,
    /// Smooth-min transition radius `k` in logical pixels.
    pub smoothness: f32,
    /// Blend weight in `0.0..=1.0`.
    pub weight: f32,
}

impl GlassMorphConfig {
    pub fn new(partner: GlassMorphPartner, smoothness: f32, weight: f32) -> Self {
        Self {
            partner: Some(partner),
            smoothness: smoothness.max(0.0),
            weight: weight.clamp(0.0, 1.0),
        }
    }
}

pub fn lerp_f32(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0).max(1e-5)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn lerp_bounds(a: Bounds<Pixels>, b: Bounds<Pixels>, t: f32) -> Bounds<Pixels> {
    Bounds::new(
        point(
            px(lerp_f32(f32::from(a.origin.x), f32::from(b.origin.x), t)),
            px(lerp_f32(f32::from(a.origin.y), f32::from(b.origin.y), t)),
        ),
        size(
            px(lerp_f32(f32::from(a.size.width), f32::from(b.size.width), t)),
            px(lerp_f32(f32::from(a.size.height), f32::from(b.size.height), t)),
        ),
    )
}

pub fn lerp_corners(a: Corners<Pixels>, b: Corners<Pixels>, t: f32) -> Corners<Pixels> {
    Corners {
        top_left: px(lerp_f32(f32::from(a.top_left), f32::from(b.top_left), t)),
        top_right: px(lerp_f32(f32::from(a.top_right), f32::from(b.top_right), t)),
        bottom_right: px(lerp_f32(
            f32::from(a.bottom_right),
            f32::from(b.bottom_right),
            t,
        )),
        bottom_left: px(lerp_f32(f32::from(a.bottom_left), f32::from(b.bottom_left), t)),
    }
}

/// Critically damped spring integrator for liquid motion of thumbs and indicator pills.
#[derive(Clone, Copy, Debug)]
pub struct SpringState {
    pub value: f32,
    pub target: f32,
    pub velocity: f32,
}

impl SpringState {
    pub fn new(initial: f32) -> Self {
        Self {
            value: initial,
            target: initial,
            velocity: 0.0,
        }
    }

    pub fn set_target(&mut self, target: f32) {
        self.target = target;
    }

    /// Advances the spring by `dt` seconds. Returns `true` if still animating.
    pub fn step(&mut self, dt: f32, stiffness: f32, damping: f32) -> bool {
        let dt = dt.clamp(0.0001, 0.033);
        let disp = self.value - self.target;
        let accel = -stiffness * disp - damping * self.velocity;
        self.velocity += accel * dt;
        self.value += self.velocity * dt;

        if (self.value - self.target).abs() < 0.001 && self.velocity.abs() < 0.01 {
            self.value = self.target;
            self.velocity = 0.0;
            false
        } else {
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spring_converges_to_target() {
        let mut s = SpringState::new(0.0);
        s.set_target(1.0);
        for _ in 0..180 {
            s.step(1.0 / 60.0, 260.0, 24.0);
        }
        assert!((s.value - 1.0).abs() < 0.01);
    }
}
