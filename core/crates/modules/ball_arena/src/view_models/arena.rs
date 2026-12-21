use crate::config::ArenaConfig;
use crate::engine::Engine;
use crate::service::persistable_config;
use crate::view_models::controls::{apply_config_to_state, sync_controls};
use crate::view_models::dashboard::sync_dashboard;

#[derive(Clone, Debug, PartialEq)]
pub struct ArenaState {
    pub status: String,
    pub initialBalls: i32,
    pub ballSpeed: f64,
    pub ballRadius: f64,
    pub maxBalls: i32,
    pub duplication: i32,
    pub trails: bool,
    pub glow: bool,
    pub ballCollisions: bool,
    pub wallDuplication: bool,
    pub seed: i64,
    pub arenaWidth: f64,
    pub arenaHeight: f64,
    pub activeBalls: i32,
    pub totalCreated: i32,
    pub wallCollisions: i32,
    pub fps: f64,
    pub avgFrameMs: f64,
    pub p95FrameMs: f64,
    pub minFps: f64,
    pub maxFps: f64,
    pub runtimeMs: f64,
    pub memoryLabel: String,
    pub configError: bool,
    pub fpsHistory: String,
    pub ballsHistory: String,
    pub frameHistory: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ArenaAction {
    ArenaStart,
    ArenaPause,
    ArenaResume,
    ArenaReset,
    ArenaSetInitialBalls { count: i32 },
    ArenaSetBallSpeed { speed: f64 },
    ArenaSetBallRadius { radius: f64 },
    ArenaSetMaxBalls { count: i32 },
    ArenaSetDuplication { count: i32 },
    ArenaSetTrails { enabled: bool },
    ArenaSetGlow { enabled: bool },
    ArenaSetBallCollisions { enabled: bool },
    ArenaSetWallDuplication { enabled: bool },
    ArenaSetSeed { seed: i64 },
    ArenaSetArenaSize { width: f64, height: f64 },
    ArenaTick { dt_ms: f64, frame_ms: f64 },
    ArenaReportMemory { process_bytes: i64 },
    ArenaBackground,
    ArenaForeground,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ArenaEffect {
    PersistConfig { json: String },
    PresentFrame { packed: String },
}

#[derive(Clone, Debug, PartialEq)]
pub struct ArenaStep {
    pub state: ArenaState,
    pub effects: Vec<ArenaEffect>,
}

pub struct ArenaStore {
    state: ArenaState,
    engine: Engine,
    process_bytes: i64,
}

impl ArenaStore {
    pub fn new(stored_config: Option<String>) -> Self {
        let state = arena_load(stored_config.clone());
        let (config, error) = ArenaConfig::from_stored(stored_config.as_deref());
        let mut store = Self {
            state,
            engine: Engine::new(config, error),
            process_bytes: 0,
        };
        store.refresh(true);
        store
    }

    pub fn state(&self) -> ArenaState {
        self.state.clone()
    }

    pub fn dispatch(&mut self, action: ArenaAction) -> Vec<ArenaEffect> {
        let mut effects = Vec::new();
        match action {
            ArenaAction::ArenaStart => self.engine.start(),
            ArenaAction::ArenaPause | ArenaAction::ArenaBackground => self.engine.pause(),
            ArenaAction::ArenaResume => self.engine.resume(),
            ArenaAction::ArenaForeground => {}
            ArenaAction::ArenaReset => self.engine.reset(),
            ArenaAction::ArenaSetInitialBalls { count } => self.set_pending(|config| config.initial_balls = count, &mut effects),
            ArenaAction::ArenaSetBallSpeed { speed } => {
                self.set_pending(|config| config.ball_speed = speed as f32, &mut effects);
                if !self.engine.config_error {
                    self.engine.apply_live_config();
                }
            }
            ArenaAction::ArenaSetBallRadius { radius } => self.set_pending(|config| config.ball_radius = radius as f32, &mut effects),
            ArenaAction::ArenaSetMaxBalls { count } => self.set_pending(|config| config.max_balls = count, &mut effects),
            ArenaAction::ArenaSetDuplication { count } => self.set_pending(|config| config.duplication = count, &mut effects),
            ArenaAction::ArenaSetTrails { enabled } => {
                self.set_pending(|config| config.trails = enabled, &mut effects);
                if !self.engine.config_error {
                    self.engine.apply_live_config();
                }
            }
            ArenaAction::ArenaSetGlow { enabled } => {
                self.set_pending(|config| config.glow = enabled, &mut effects);
                if !self.engine.config_error {
                    self.engine.apply_live_config();
                }
            }
            ArenaAction::ArenaSetBallCollisions { enabled } => {
                self.set_pending(|config| config.ball_collisions = enabled, &mut effects)
            }
            ArenaAction::ArenaSetWallDuplication { enabled } => {
                self.set_pending(|config| config.wall_duplication = enabled, &mut effects)
            }
            ArenaAction::ArenaSetSeed { seed } => self.set_pending(|config| config.seed = seed.max(0) as u64, &mut effects),
            ArenaAction::ArenaSetArenaSize { width, height } => self.engine.set_arena_size(width as f32, height as f32),
            ArenaAction::ArenaTick { dt_ms, frame_ms } => self.engine.tick(dt_ms, frame_ms),
            ArenaAction::ArenaReportMemory { process_bytes } => self.process_bytes = process_bytes,
        }
        self.refresh(false);
        effects.push(ArenaEffect::PresentFrame { packed: encode_frame(&self.engine.frame) });
        effects
    }

    fn set_pending(&mut self, edit: impl FnOnce(&mut ArenaConfig), effects: &mut Vec<ArenaEffect>) {
        let mut next = self.engine.pending.clone();
        edit(&mut next);
        if next.validate().is_ok() {
            self.engine.pending = next;
            self.engine.config_error = false;
            effects.push(ArenaEffect::PersistConfig { json: persistable_config(&self.engine.pending) });
        } else {
            self.engine.config_error = true;
        }
    }

    fn refresh(&mut self, force_hud: bool) {
        let _ = force_hud;
        sync_controls(&self.engine, &mut self.state);
        sync_dashboard(&self.engine, &mut self.state, self.process_bytes);
    }
}

pub fn arena_load(stored_config: Option<String>) -> ArenaState {
    let (config, error) = ArenaConfig::from_stored(stored_config.as_deref());
    let engine = Engine::new(config.clone(), error);
    let mut state = ArenaState {
        status: "idle".into(),
        initialBalls: config.initial_balls,
        ballSpeed: config.ball_speed as f64,
        ballRadius: config.ball_radius as f64,
        maxBalls: config.max_balls,
        duplication: config.duplication,
        trails: config.trails,
        glow: config.glow,
        ballCollisions: config.ball_collisions,
        wallDuplication: config.wall_duplication,
        seed: config.seed as i64,
        arenaWidth: engine.width as f64,
        arenaHeight: engine.height as f64,
        activeBalls: engine.balls.active_count() as i32,
        totalCreated: engine.total_created as i32,
        wallCollisions: 0,
        fps: 0.0,
        avgFrameMs: 0.0,
        p95FrameMs: 0.0,
        minFps: 0.0,
        maxFps: 0.0,
        runtimeMs: 0.0,
        memoryLabel: "unavailable".into(),
        configError: error,
        fpsHistory: "[]".into(),
        ballsHistory: "[]".into(),
        frameHistory: "[]".into(),
    };
    apply_config_to_state(&mut state, &config);
    state
}

pub fn arena_reduce(state: ArenaState, action: ArenaAction) -> ArenaStep {
    let mut store = ArenaStore {
        engine: Engine::new(
            ArenaConfig {
                initial_balls: state.initialBalls,
                ball_speed: state.ballSpeed as f32,
                ball_radius: state.ballRadius as f32,
                max_balls: state.maxBalls,
                duplication: state.duplication,
                trails: state.trails,
                glow: state.glow,
                ball_collisions: state.ballCollisions,
                wall_duplication: state.wallDuplication,
                seed: state.seed.max(0) as u64,
            },
            state.configError,
        ),
        state,
        process_bytes: 0,
    };
    let effects = store.dispatch(action);
    ArenaStep { state: store.state, effects }
}

fn encode_frame(frame: &[f64]) -> String {
    serde_json::to_string(frame).unwrap_or_else(|_| "[]".into())
}

pub fn arena_start() -> ArenaAction { ArenaAction::ArenaStart }
pub fn arena_pause() -> ArenaAction { ArenaAction::ArenaPause }
pub fn arena_resume() -> ArenaAction { ArenaAction::ArenaResume }
pub fn arena_reset() -> ArenaAction { ArenaAction::ArenaReset }
pub fn arena_set_initial_balls(count: i32) -> ArenaAction { ArenaAction::ArenaSetInitialBalls { count } }
pub fn arena_set_ball_speed(speed: f64) -> ArenaAction { ArenaAction::ArenaSetBallSpeed { speed } }
pub fn arena_set_ball_radius(radius: f64) -> ArenaAction { ArenaAction::ArenaSetBallRadius { radius } }
pub fn arena_set_max_balls(count: i32) -> ArenaAction { ArenaAction::ArenaSetMaxBalls { count } }
pub fn arena_set_duplication(count: i32) -> ArenaAction { ArenaAction::ArenaSetDuplication { count } }
pub fn arena_set_trails(enabled: bool) -> ArenaAction { ArenaAction::ArenaSetTrails { enabled } }
pub fn arena_set_glow(enabled: bool) -> ArenaAction { ArenaAction::ArenaSetGlow { enabled } }
pub fn arena_set_ball_collisions(enabled: bool) -> ArenaAction { ArenaAction::ArenaSetBallCollisions { enabled } }
pub fn arena_set_wall_duplication(enabled: bool) -> ArenaAction { ArenaAction::ArenaSetWallDuplication { enabled } }
pub fn arena_set_seed(seed: i64) -> ArenaAction { ArenaAction::ArenaSetSeed { seed } }
pub fn arena_set_arena_size(width: f64, height: f64) -> ArenaAction { ArenaAction::ArenaSetArenaSize { width, height } }
pub fn arena_tick(dt_ms: f64, frame_ms: f64) -> ArenaAction { ArenaAction::ArenaTick { dt_ms, frame_ms } }
pub fn arena_report_memory(process_bytes: i64) -> ArenaAction { ArenaAction::ArenaReportMemory { process_bytes } }
pub fn arena_background() -> ArenaAction { ArenaAction::ArenaBackground }
pub fn arena_foreground() -> ArenaAction { ArenaAction::ArenaForeground }
