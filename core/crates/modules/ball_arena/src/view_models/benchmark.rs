use crate::benchmark::{
    comparable, config_for_preset, encode_history, parse_history, validate_duration, BenchmarkRecord, BenchmarkRun,
};
use crate::config::ArenaConfig;
use crate::model::{memory_label, rust_heap_estimate, HostInfo};

#[derive(Clone, Debug, PartialEq)]
pub struct BenchmarkState {
    pub status: String,
    pub preset: String,
    pub initialBalls: i32,
    pub maxBalls: i32,
    pub ballSpeed: f64,
    pub ballRadius: f64,
    pub duplication: i32,
    pub durationS: f64,
    pub seed: i64,
    pub ballCollisions: bool,
    pub trails: bool,
    pub glow: bool,
    pub wallDuplication: bool,
    pub progress: f64,
    pub configError: bool,
    pub historyError: bool,
    pub reportJson: String,
    pub history: String,
    pub compareLeft: String,
    pub compareRight: String,
    pub comparable: bool,
    pub fpsDelta: f64,
    pub p95Delta: f64,
    pub peakDelta: i32,
    pub simDelta: f64,
    pub memoryDelta: String,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BenchmarkRecordView {
    pub id: String,
    pub preset: String,
    pub initialBalls: i32,
    pub peakBalls: i32,
    pub avgFps: f64,
    pub p95FrameMs: f64,
    pub seed: i64,
    pub durationS: f64,
    pub platform: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum BenchmarkAction {
    BenchmarksSelectPreset { id: String },
    BenchmarksSetInitialBalls { count: i32 },
    BenchmarksSetMaxBalls { count: i32 },
    BenchmarksSetBallSpeed { speed: f64 },
    BenchmarksSetBallRadius { radius: f64 },
    BenchmarksSetDuplication { count: i32 },
    BenchmarksSetDuration { seconds: f64 },
    BenchmarksSetSeed { seed: i64 },
    BenchmarksSetBallCollisions { enabled: bool },
    BenchmarksSetTrails { enabled: bool },
    BenchmarksSetGlow { enabled: bool },
    BenchmarksSetWallDuplication { enabled: bool },
    BenchmarksSetHost { platform: String, device: String, os: String, backend: String, app_version: String },
    BenchmarksStart,
    BenchmarksStop,
    BenchmarksTick { dt_ms: f64, frame_ms: f64 },
    BenchmarksSelectLeft { id: String },
    BenchmarksSelectRight { id: String },
    BenchmarksCompare,
    BenchmarksClearHistory,
    BenchmarksReportMemory { process_bytes: i64 },
    BenchmarksBackground,
}

#[derive(Clone, Debug, PartialEq)]
pub enum BenchmarkEffect {
    PersistHistory { json: String },
    PresentFrame { packed: String },
}

#[derive(Clone, Debug, PartialEq)]
pub struct BenchmarkStep {
    pub state: BenchmarkState,
    pub effects: Vec<BenchmarkEffect>,
}

pub struct BenchmarksStore {
    state: BenchmarkState,
    records: Vec<BenchmarkRecord>,
    run: BenchmarkRun,
    host: HostInfo,
    process_bytes: i64,
    next_id: u64,
}

impl BenchmarksStore {
    pub fn new(stored_history: Option<String>) -> Self {
        let state = benchmarks_load(stored_history.clone());
        let (records, historyError) = match parse_history(stored_history.as_deref()) {
            Ok(records) => (records, false),
            Err(_) => (Vec::new(), true),
        };
        let mut store = Self {
            state,
            records,
            run: BenchmarkRun::default(),
            host: HostInfo::default(),
            process_bytes: 0,
            next_id: 1,
        };
        store.state.historyError = historyError;
        store.refresh();
        store
    }

    pub fn state(&self) -> BenchmarkState {
        self.state.clone()
    }

    pub fn dispatch(&mut self, action: BenchmarkAction) -> Vec<BenchmarkEffect> {
        let mut effects = Vec::new();
        match action {
            BenchmarkAction::BenchmarksSelectPreset { id } => {
                if let Some(config) = config_for_preset(&id) {
                    self.state.preset = id;
                    self.apply_config(&config);
                    self.state.configError = false;
                }
            }
            BenchmarkAction::BenchmarksSetInitialBalls { count } => self.state.initialBalls = count,
            BenchmarkAction::BenchmarksSetMaxBalls { count } => self.state.maxBalls = count,
            BenchmarkAction::BenchmarksSetBallSpeed { speed } => self.state.ballSpeed = speed,
            BenchmarkAction::BenchmarksSetBallRadius { radius } => self.state.ballRadius = radius,
            BenchmarkAction::BenchmarksSetDuplication { count } => self.state.duplication = count,
            BenchmarkAction::BenchmarksSetDuration { seconds } => {
                if validate_duration(seconds) {
                    self.state.durationS = seconds;
                    self.state.configError = false;
                } else {
                    self.state.configError = true;
                }
            }
            BenchmarkAction::BenchmarksSetSeed { seed } => self.state.seed = seed.max(0),
            BenchmarkAction::BenchmarksSetBallCollisions { enabled } => self.state.ballCollisions = enabled,
            BenchmarkAction::BenchmarksSetTrails { enabled } => self.state.trails = enabled,
            BenchmarkAction::BenchmarksSetGlow { enabled } => self.state.glow = enabled,
            BenchmarkAction::BenchmarksSetWallDuplication { enabled } => self.state.wallDuplication = enabled,
            BenchmarkAction::BenchmarksSetHost { platform, device, os, backend, app_version } => {
                self.host = HostInfo { platform, device, os, backend, app_version };
            }
            BenchmarkAction::BenchmarksStart => {
                if let Some(config) = self.current_config() {
                    self.run.start(self.state.preset.clone(), config, self.state.durationS);
                    self.state.status = "running".into();
                    self.state.configError = false;
                } else {
                    self.state.configError = true;
                }
            }
            BenchmarkAction::BenchmarksStop | BenchmarkAction::BenchmarksBackground => {
                if self.run.active {
                    self.finish(true, &mut effects);
                }
            }
            BenchmarkAction::BenchmarksTick { dt_ms, frame_ms } => {
                if self.run.active {
                    let done = self.run.tick(dt_ms, frame_ms);
                    if let Some(engine) = self.run.engine.as_ref() {
                        effects.push(BenchmarkEffect::PresentFrame {
                            packed: serde_json::to_string(&engine.frame).unwrap_or_else(|_| "[]".into()),
                        });
                    }
                    if done {
                        self.finish(false, &mut effects);
                    }
                }
            }
            BenchmarkAction::BenchmarksSelectLeft { id } => self.state.compareLeft = id,
            BenchmarkAction::BenchmarksSelectRight { id } => self.state.compareRight = id,
            BenchmarkAction::BenchmarksCompare => self.compare(),
            BenchmarkAction::BenchmarksClearHistory => {
                self.records.clear();
                effects.push(BenchmarkEffect::PersistHistory { json: encode_history(&self.records) });
            }
            BenchmarkAction::BenchmarksReportMemory { process_bytes } => self.process_bytes = process_bytes,
        }
        if self.run.active {
            self.state.progress = if self.run.duration_s > 0.0 { (self.run.elapsed_s / self.run.duration_s).clamp(0.0, 1.0) } else { 0.0 };
            self.state.status = "running".into();
        }
        self.refresh();
        effects
    }

    fn current_config(&self) -> Option<ArenaConfig> {
        let config = ArenaConfig {
            initial_balls: self.state.initialBalls,
            ball_speed: self.state.ballSpeed as f32,
            ball_radius: self.state.ballRadius as f32,
            max_balls: self.state.maxBalls,
            duplication: self.state.duplication,
            trails: self.state.trails,
            glow: self.state.glow,
            ball_collisions: self.state.ballCollisions,
            wall_duplication: self.state.wallDuplication,
            seed: self.state.seed.max(0) as u64,
        };
        if config.validate().is_ok() && validate_duration(self.state.durationS) {
            Some(config)
        } else {
            None
        }
    }

    fn apply_config(&mut self, config: &ArenaConfig) {
        self.state.initialBalls = config.initial_balls;
        self.state.maxBalls = config.max_balls;
        self.state.ballSpeed = config.ball_speed as f64;
        self.state.ballRadius = config.ball_radius as f64;
        self.state.duplication = config.duplication;
        self.state.seed = config.seed as i64;
        self.state.ballCollisions = config.ball_collisions;
        self.state.trails = config.trails;
        self.state.glow = config.glow;
        self.state.wallDuplication = config.wall_duplication;
    }

    fn finish(&mut self, stopped: bool, effects: &mut Vec<BenchmarkEffect>) {
        self.run.stop();
        let memory = memory_label(self.process_bytes, rust_heap_estimate(self.run.peak_balls));
        let id = format!("run-{}", self.next_id);
        self.next_id += 1;
        if let Some(record) = self.run.report(&self.host, memory, stopped, id) {
            self.state.reportJson = serde_json::to_string(&record).unwrap_or_default();
            self.records.insert(0, record);
            effects.push(BenchmarkEffect::PersistHistory { json: encode_history(&self.records) });
        }
        self.state.status = "idle".into();
        self.state.progress = 1.0;
    }

    fn compare(&mut self) {
        let left = self.records.iter().find(|record| record.id == self.state.compareLeft);
        let right = self.records.iter().find(|record| record.id == self.state.compareRight);
        match (left, right) {
            (Some(a), Some(b)) if comparable(a, b) => {
                self.state.comparable = true;
                self.state.fpsDelta = b.avg_fps - a.avg_fps;
                self.state.p95Delta = b.p95_frame_ms - a.p95_frame_ms;
                self.state.peakDelta = b.peak_balls - a.peak_balls;
                self.state.simDelta = b.avg_sim_ms - a.avg_sim_ms;
                self.state.memoryDelta = match (a.memory.parse::<f64>(), b.memory.parse::<f64>()) {
                    (Ok(left_mem), Ok(right_mem)) => format!("{}", right_mem - left_mem),
                    _ => "unavailable".into(),
                };
            }
            (Some(_), Some(_)) => {
                self.state.comparable = false;
                self.state.fpsDelta = 0.0;
                self.state.p95Delta = 0.0;
                self.state.peakDelta = 0;
                self.state.simDelta = 0.0;
                self.state.memoryDelta = "unavailable".into();
            }
            _ => {
                self.state.comparable = false;
            }
        }
    }

    fn refresh(&mut self) {
        let views: Vec<BenchmarkRecordView> = self
            .records
            .iter()
            .map(|record| BenchmarkRecordView {
                id: record.id.clone(),
                preset: record.preset.clone(),
                initialBalls: record.initial_balls,
                peakBalls: record.peak_balls,
                avgFps: record.avg_fps,
                p95FrameMs: record.p95_frame_ms,
                seed: record.seed,
                durationS: record.duration_s,
                platform: record.platform.clone(),
            })
            .collect();
        self.state.history = serde_json::to_string(&views).unwrap_or_else(|_| "[]".into());
    }
}

pub fn benchmarks_load(stored_history: Option<String>) -> BenchmarkState {
    let config = ArenaConfig::default();
    let (records, historyError) = match parse_history(stored_history.as_deref()) {
        Ok(records) => (records, false),
        Err(_) => (Vec::new(), true),
    };
    BenchmarkState {
        status: "idle".into(),
        preset: "custom".into(),
        initialBalls: config.initial_balls,
        maxBalls: config.max_balls,
        ballSpeed: config.ball_speed as f64,
        ballRadius: config.ball_radius as f64,
        duplication: config.duplication,
        durationS: 10.0,
        seed: config.seed as i64,
        ballCollisions: config.ball_collisions,
        trails: config.trails,
        glow: config.glow,
        wallDuplication: config.wall_duplication,
        progress: 0.0,
        configError: false,
        historyError,
        reportJson: records
            .first()
            .and_then(|record| serde_json::to_string(record).ok())
            .unwrap_or_default(),
        history: serde_json::to_string(
            &records
                .iter()
                .map(|record| BenchmarkRecordView {
                    id: record.id.clone(),
                    preset: record.preset.clone(),
                    initialBalls: record.initial_balls,
                    peakBalls: record.peak_balls,
                    avgFps: record.avg_fps,
                    p95FrameMs: record.p95_frame_ms,
                    seed: record.seed,
                    durationS: record.duration_s,
                    platform: record.platform.clone(),
                })
                .collect::<Vec<_>>(),
        )
        .unwrap_or_else(|_| "[]".into()),
        compareLeft: String::new(),
        compareRight: String::new(),
        comparable: false,
        fpsDelta: 0.0,
        p95Delta: 0.0,
        peakDelta: 0,
        simDelta: 0.0,
        memoryDelta: "unavailable".into(),
    }
}

pub fn benchmarks_reduce(state: BenchmarkState, action: BenchmarkAction) -> BenchmarkStep {
    let history = encode_history(&[]);
    let mut store = BenchmarksStore::new(Some(history));
    store.state = state;
    let effects = store.dispatch(action);
    BenchmarkStep { state: store.state, effects }
}

pub fn benchmarks_select_preset(id: String) -> BenchmarkAction { BenchmarkAction::BenchmarksSelectPreset { id } }
pub fn benchmarks_set_initial_balls(count: i32) -> BenchmarkAction { BenchmarkAction::BenchmarksSetInitialBalls { count } }
pub fn benchmarks_set_max_balls(count: i32) -> BenchmarkAction { BenchmarkAction::BenchmarksSetMaxBalls { count } }
pub fn benchmarks_set_ball_speed(speed: f64) -> BenchmarkAction { BenchmarkAction::BenchmarksSetBallSpeed { speed } }
pub fn benchmarks_set_ball_radius(radius: f64) -> BenchmarkAction { BenchmarkAction::BenchmarksSetBallRadius { radius } }
pub fn benchmarks_set_duplication(count: i32) -> BenchmarkAction { BenchmarkAction::BenchmarksSetDuplication { count } }
pub fn benchmarks_set_duration(seconds: f64) -> BenchmarkAction { BenchmarkAction::BenchmarksSetDuration { seconds } }
pub fn benchmarks_set_seed(seed: i64) -> BenchmarkAction { BenchmarkAction::BenchmarksSetSeed { seed } }
pub fn benchmarks_set_ball_collisions(enabled: bool) -> BenchmarkAction { BenchmarkAction::BenchmarksSetBallCollisions { enabled } }
pub fn benchmarks_set_trails(enabled: bool) -> BenchmarkAction { BenchmarkAction::BenchmarksSetTrails { enabled } }
pub fn benchmarks_set_glow(enabled: bool) -> BenchmarkAction { BenchmarkAction::BenchmarksSetGlow { enabled } }
pub fn benchmarks_set_wall_duplication(enabled: bool) -> BenchmarkAction { BenchmarkAction::BenchmarksSetWallDuplication { enabled } }
pub fn benchmarks_set_host(platform: String, device: String, os: String, backend: String, app_version: String) -> BenchmarkAction {
    BenchmarkAction::BenchmarksSetHost { platform, device, os, backend, app_version }
}
pub fn benchmarks_start() -> BenchmarkAction { BenchmarkAction::BenchmarksStart }
pub fn benchmarks_stop() -> BenchmarkAction { BenchmarkAction::BenchmarksStop }
pub fn benchmarks_tick(dt_ms: f64, frame_ms: f64) -> BenchmarkAction { BenchmarkAction::BenchmarksTick { dt_ms, frame_ms } }
pub fn benchmarks_select_left(id: String) -> BenchmarkAction { BenchmarkAction::BenchmarksSelectLeft { id } }
pub fn benchmarks_select_right(id: String) -> BenchmarkAction { BenchmarkAction::BenchmarksSelectRight { id } }
pub fn benchmarks_compare() -> BenchmarkAction { BenchmarkAction::BenchmarksCompare }
pub fn benchmarks_clear_history() -> BenchmarkAction { BenchmarkAction::BenchmarksClearHistory }
pub fn benchmarks_report_memory(process_bytes: i64) -> BenchmarkAction { BenchmarkAction::BenchmarksReportMemory { process_bytes } }
pub fn benchmarks_background() -> BenchmarkAction { BenchmarkAction::BenchmarksBackground }
