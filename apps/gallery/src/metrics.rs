use std::collections::VecDeque;
use std::time::Instant;

/// Rolling frame-timing and FPS telemetry tracker for the gallery HUD.
pub struct FrameMetrics {
    last_frame: Option<Instant>,
    frame_times_ms: VecDeque<f32>,
    fps: f32,
    avg_ms: f32,
    p95_ms: f32,
    frame_count: u64,
}

impl Default for FrameMetrics {
    fn default() -> Self {
        Self::new()
    }
}

impl FrameMetrics {
    pub fn new() -> Self {
        Self {
            last_frame: None,
            frame_times_ms: VecDeque::with_capacity(90),
            fps: 60.0,
            avg_ms: 16.6,
            p95_ms: 16.6,
            frame_count: 0,
        }
    }

    pub fn record_frame(&mut self) -> f32 {
        let now = Instant::now();
        let dt_sec = if let Some(prev) = self.last_frame {
            now.duration_since(prev).as_secs_f32().clamp(0.0005, 0.25)
        } else {
            1.0 / 60.0
        };
        self.last_frame = Some(now);
        self.frame_count += 1;

        let ms = dt_sec * 1000.0;
        if self.frame_times_ms.len() >= 90 {
            self.frame_times_ms.pop_front();
        }
        self.frame_times_ms.push_back(ms);

        let sum: f32 = self.frame_times_ms.iter().sum();
        let len = self.frame_times_ms.len().max(1) as f32;
        self.avg_ms = sum / len;
        self.fps = if self.avg_ms > 0.01 {
            1000.0 / self.avg_ms
        } else {
            0.0
        };

        let mut sorted: Vec<f32> = self.frame_times_ms.iter().copied().collect();
        sorted.sort_by(|a, b| a.total_cmp(b));
        let p95_idx = ((sorted.len() as f32) * 0.95).floor() as usize;
        self.p95_ms = sorted
            .get(p95_idx.min(sorted.len().saturating_sub(1)))
            .copied()
            .unwrap_or(ms);

        dt_sec
    }

    pub fn fps(&self) -> f32 {
        self.fps
    }

    pub fn avg_ms(&self) -> f32 {
        self.avg_ms
    }

    pub fn p95_ms(&self) -> f32 {
        self.p95_ms
    }

    pub fn frame_count(&self) -> u64 {
        self.frame_count
    }
}
