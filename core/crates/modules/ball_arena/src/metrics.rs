const WINDOW: usize = 120;
const HISTORY: usize = 60;

#[derive(Clone, Debug, Default)]
pub struct Metrics {
    frames: Vec<f64>,
    pub fps: f64,
    pub avg_frame_ms: f64,
    pub p95_frame_ms: f64,
    pub p99_frame_ms: f64,
    pub min_fps: f64,
    pub max_fps: f64,
    pub runtime_ms: f64,
    pub sim_ms_total: f64,
    pub sim_steps: u64,
    pub fps_history: Vec<f64>,
    pub balls_history: Vec<f64>,
    pub frame_history: Vec<f64>,
    hud_accum_ms: f64,
}

impl Metrics {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn add_runtime(&mut self, dt_ms: f64) {
        self.runtime_ms += dt_ms.max(0.0);
        self.hud_accum_ms += dt_ms.max(0.0);
    }

    pub fn record_frame(&mut self, frame_ms: f64) {
        if frame_ms <= 0.0 {
            return;
        }
        self.frames.push(frame_ms);
        if self.frames.len() > WINDOW {
            self.frames.remove(0);
        }
        self.recompute();
    }

    pub fn record_sim(&mut self, sim_ms: f64) {
        self.sim_ms_total += sim_ms.max(0.0);
        self.sim_steps += 1;
    }

    pub fn avg_sim_ms(&self) -> f64 {
        if self.sim_steps == 0 {
            0.0
        } else {
            self.sim_ms_total / self.sim_steps as f64
        }
    }

    pub fn should_publish_hud(&mut self) -> bool {
        if self.hud_accum_ms >= 250.0 {
            self.hud_accum_ms = 0.0;
            true
        } else {
            false
        }
    }

    pub fn push_history(&mut self, balls: f64) {
        push_capped(&mut self.fps_history, self.fps);
        push_capped(&mut self.balls_history, balls);
        push_capped(&mut self.frame_history, self.avg_frame_ms);
    }

    fn recompute(&mut self) {
        if self.frames.is_empty() {
            return;
        }
        let mut sorted = self.frames.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let sum: f64 = self.frames.iter().sum();
        self.avg_frame_ms = sum / self.frames.len() as f64;
        self.p95_frame_ms = nearest_rank(&sorted, 95.0);
        self.p99_frame_ms = nearest_rank(&sorted, 99.0);
        self.fps = if self.avg_frame_ms > 0.0 { 1000.0 / self.avg_frame_ms } else { 0.0 };
        let min_frame = sorted[0];
        let max_frame = *sorted.last().unwrap();
        self.max_fps = if min_frame > 0.0 { 1000.0 / min_frame } else { 0.0 };
        self.min_fps = if max_frame > 0.0 { 1000.0 / max_frame } else { 0.0 };
    }
}

/// Nearest-rank percentile: rank = ceil(p/100 * n), 1-based.
pub fn nearest_rank(sorted: &[f64], percentile: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let rank = ((percentile / 100.0) * sorted.len() as f64).ceil() as usize;
    sorted[rank.clamp(1, sorted.len()) - 1]
}

fn push_capped(values: &mut Vec<f64>, value: f64) {
    values.push(value);
    if values.len() > HISTORY {
        values.remove(0);
    }
}
