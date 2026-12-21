use serde::{Deserialize, Serialize};

use crate::config::{preset_config, ArenaConfig, ENGINE_VERSION};
use crate::engine::Engine;
use crate::model::HostInfo;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BenchmarkRecord {
    pub id: String,
    pub preset: String,
    pub initial_balls: i32,
    pub max_balls: i32,
    pub ball_speed: f64,
    pub ball_radius: f64,
    pub duplication: i32,
    pub ball_collisions: bool,
    pub trails: bool,
    pub glow: bool,
    pub wall_duplication: bool,
    pub seed: i64,
    pub duration_s: f64,
    pub timestep: f64,
    pub peak_balls: i32,
    pub final_balls: i32,
    pub total_created: i32,
    pub wall_collisions: i32,
    pub avg_fps: f64,
    pub min_fps: f64,
    pub max_fps: f64,
    pub avg_frame_ms: f64,
    pub p95_frame_ms: f64,
    pub p99_frame_ms: f64,
    pub avg_sim_ms: f64,
    pub runtime_ms: f64,
    pub memory: String,
    pub platform: String,
    pub device: String,
    pub os: String,
    pub backend: String,
    pub app_version: String,
    pub engine_version: String,
    pub stopped: bool,
}

#[derive(Default)]
pub struct BenchmarkRun {
    pub engine: Option<Engine>,
    pub duration_s: f64,
    pub elapsed_s: f64,
    pub peak_balls: i32,
    pub preset: String,
    pub active: bool,
}

impl BenchmarkRun {
    pub fn start(&mut self, preset: String, config: ArenaConfig, duration_s: f64) {
        let mut engine = Engine::new(config, false);
        engine.start();
        self.engine = Some(engine);
        self.duration_s = duration_s;
        self.elapsed_s = 0.0;
        self.peak_balls = 0;
        self.preset = preset;
        self.active = true;
    }

    pub fn tick(&mut self, dt_ms: f64, frame_ms: f64) -> bool {
        if !self.active {
            return false;
        }
        if let Some(engine) = self.engine.as_mut() {
            engine.tick(dt_ms, frame_ms);
            self.peak_balls = self.peak_balls.max(engine.balls.active_count() as i32);
            self.elapsed_s += (dt_ms / 1000.0).max(0.0);
            if self.elapsed_s >= self.duration_s {
                self.active = false;
                engine.pause();
                return true;
            }
        }
        false
    }

    pub fn stop(&mut self) {
        self.active = false;
        if let Some(engine) = self.engine.as_mut() {
            engine.pause();
        }
    }

    pub fn report(&self, host: &HostInfo, memory: String, stopped: bool, id: String) -> Option<BenchmarkRecord> {
        let engine = self.engine.as_ref()?;
        Some(BenchmarkRecord {
            id,
            preset: self.preset.clone(),
            initial_balls: engine.config.initial_balls,
            max_balls: engine.config.max_balls,
            ball_speed: engine.config.ball_speed as f64,
            ball_radius: engine.config.ball_radius as f64,
            duplication: engine.config.duplication,
            ball_collisions: engine.config.ball_collisions,
            trails: engine.config.trails,
            glow: engine.config.glow,
            wall_duplication: engine.config.wall_duplication,
            seed: engine.config.seed as i64,
            duration_s: self.duration_s,
            timestep: crate::config::FIXED_DT as f64,
            peak_balls: self.peak_balls.max(engine.balls.active_count() as i32),
            final_balls: engine.balls.active_count() as i32,
            total_created: engine.total_created as i32,
            wall_collisions: engine.wall_collisions as i32,
            avg_fps: engine.metrics.fps,
            min_fps: engine.metrics.min_fps,
            max_fps: engine.metrics.max_fps,
            avg_frame_ms: engine.metrics.avg_frame_ms,
            p95_frame_ms: engine.metrics.p95_frame_ms,
            p99_frame_ms: engine.metrics.p99_frame_ms,
            avg_sim_ms: engine.metrics.avg_sim_ms(),
            runtime_ms: engine.metrics.runtime_ms,
            memory,
            platform: host.platform.clone(),
            device: host.device.clone(),
            os: host.os.clone(),
            backend: host.backend.clone(),
            app_version: host.app_version.clone(),
            engine_version: ENGINE_VERSION.into(),
            stopped,
        })
    }
}

pub fn parse_history(raw: Option<&str>) -> Result<Vec<BenchmarkRecord>, String> {
    let Some(raw) = raw.filter(|value| !value.is_empty()) else {
        return Ok(Vec::new());
    };
    serde_json::from_str(raw).map_err(|_| "history".into())
}

pub fn encode_history(records: &[BenchmarkRecord]) -> String {
    serde_json::to_string(records).unwrap_or_else(|_| "[]".into())
}

pub fn comparable(a: &BenchmarkRecord, b: &BenchmarkRecord) -> bool {
    a.initial_balls == b.initial_balls
        && a.max_balls == b.max_balls
        && (a.ball_speed - b.ball_speed).abs() < 0.001
        && (a.ball_radius - b.ball_radius).abs() < 0.001
        && a.duplication == b.duplication
        && a.ball_collisions == b.ball_collisions
        && a.trails == b.trails
        && a.glow == b.glow
        && a.wall_duplication == b.wall_duplication
        && a.seed == b.seed
        && (a.duration_s - b.duration_s).abs() < 0.001
        && (a.timestep - b.timestep).abs() < 0.000_000_1
}

pub fn config_for_preset(id: &str) -> Option<ArenaConfig> {
    preset_config(id).map(|(config, _)| config)
}

pub fn validate_duration(duration_s: f64) -> bool {
    (3.0..=120.0).contains(&duration_s)
}
