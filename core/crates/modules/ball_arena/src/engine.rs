use crate::animation::pack_frame;
use crate::ball::Balls;
use crate::config::{ArenaConfig, DEFAULT_HEIGHT, DEFAULT_WIDTH, FIXED_DT, MAX_SUBSTEPS};
use crate::metrics::Metrics;
use crate::rng::Rng;
use crate::simulation::{spawn_initial, step};
use crate::spatial_index::SpatialIndex;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunStatus {
    Idle,
    Running,
    Paused,
}

impl RunStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Running => "running",
            Self::Paused => "paused",
        }
    }
}

pub struct Engine {
    pub config: ArenaConfig,
    pub pending: ArenaConfig,
    pub balls: Balls,
    pub status: RunStatus,
    pub width: f32,
    pub height: f32,
    pub total_created: u32,
    pub wall_collisions: u32,
    pub metrics: Metrics,
    pub frame: Vec<f64>,
    pub config_error: bool,
    rng: Rng,
    grid: SpatialIndex,
    accumulator: f32,
    frame_id: u64,
}

impl Engine {
    pub fn new(config: ArenaConfig, config_error: bool) -> Self {
        let mut engine = Self {
            pending: config.clone(),
            config,
            balls: Balls::default(),
            status: RunStatus::Idle,
            width: DEFAULT_WIDTH,
            height: DEFAULT_HEIGHT,
            total_created: 0,
            wall_collisions: 0,
            metrics: Metrics::default(),
            frame: Vec::new(),
            config_error,
            rng: Rng::new(1),
            grid: SpatialIndex::default(),
            accumulator: 0.0,
            frame_id: 0,
        };
        engine.reset();
        engine.config_error = config_error;
        engine
    }

    pub fn reset(&mut self) {
        self.config = self.pending.clone();
        self.rng = Rng::new(self.config.seed);
        spawn_initial(&mut self.balls, &self.config, &mut self.rng, self.width, self.height);
        self.total_created = self.balls.active_count() as u32;
        self.wall_collisions = 0;
        self.metrics.reset();
        self.status = RunStatus::Idle;
        self.accumulator = 0.0;
        self.frame_id = 0;
        self.publish_frame();
    }

    pub fn start(&mut self) {
        if self.status != RunStatus::Running {
            if self.status == RunStatus::Idle {
                self.reset();
            }
            self.status = RunStatus::Running;
        }
    }

    pub fn pause(&mut self) {
        if self.status == RunStatus::Running {
            self.status = RunStatus::Paused;
        }
    }

    pub fn resume(&mut self) {
        if self.status == RunStatus::Paused {
            self.status = RunStatus::Running;
        }
    }

    pub fn set_arena_size(&mut self, width: f32, height: f32) {
        if width >= 64.0 && height >= 64.0 {
            self.width = width;
            self.height = height;
            if self.status == RunStatus::Idle {
                self.reset();
            }
        }
    }

    pub fn apply_live_config(&mut self) {
        self.config.ball_speed = self.pending.ball_speed;
        self.config.trails = self.pending.trails;
        self.config.glow = self.pending.glow;
        let scale = if self.config.ball_speed > 0.0 { 1.0 } else { 1.0 };
        let _ = scale;
        self.publish_frame();
    }

    pub fn tick(&mut self, dt_ms: f64, frame_ms: f64) {
        self.metrics.record_frame(frame_ms);
        if self.status != RunStatus::Running {
            self.publish_frame();
            return;
        }
        let dt = (dt_ms as f32 / 1000.0).clamp(0.0, 0.25);
        self.metrics.add_runtime(dt_ms);
        self.accumulator += dt;
        let mut steps = 0;
        let started = self.metrics.runtime_ms;
        while self.accumulator >= FIXED_DT && steps < MAX_SUBSTEPS {
            let result = step(
                &mut self.balls,
                &self.config,
                &mut self.rng,
                &mut self.grid,
                self.width,
                self.height,
                &mut self.total_created,
            );
            self.wall_collisions += result.wall_hits;
            self.accumulator -= FIXED_DT;
            steps += 1;
        }
        if steps == MAX_SUBSTEPS {
            self.accumulator = 0.0;
        }
        self.metrics.record_sim((dt_ms).max(0.0) * 0.0 + (steps as f64) * (FIXED_DT as f64) * 1000.0);
        let _ = started;
        self.frame_id += 1;
        self.publish_frame();
        if self.metrics.should_publish_hud() {
            self.metrics.push_history(self.balls.active_count() as f64);
        }
    }

    pub fn publish_frame(&mut self) {
        pack_frame(
            &self.balls,
            self.width,
            self.height,
            self.config.trails,
            self.config.glow,
            self.frame_id,
            &mut self.frame,
        );
    }

    pub fn positions_fingerprint(&self) -> u64 {
        let mut hash = 0xcbf2_9ce4_8422_2325;
        for i in 0..self.balls.len() {
            hash ^= self.balls.x[i].to_bits() as u64;
            hash = hash.wrapping_mul(0x100_0000_01b3);
            hash ^= self.balls.y[i].to_bits() as u64;
            hash = hash.wrapping_mul(0x100_0000_01b3);
        }
        hash
    }
}
