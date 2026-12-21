use crate::config::ArenaConfig;
use crate::engine::Engine;
use crate::view_models::arena::ArenaState;

pub fn apply_config_to_state(state: &mut ArenaState, config: &ArenaConfig) {
    state.initialBalls = config.initial_balls;
    state.ballSpeed = config.ball_speed as f64;
    state.ballRadius = config.ball_radius as f64;
    state.maxBalls = config.max_balls;
    state.duplication = config.duplication;
    state.trails = config.trails;
    state.glow = config.glow;
    state.ballCollisions = config.ball_collisions;
    state.wallDuplication = config.wall_duplication;
    state.seed = config.seed as i64;
}

pub fn pending_from_state(state: &ArenaState) -> ArenaConfig {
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
    }
}

pub fn sync_controls(engine: &Engine, state: &mut ArenaState) {
    apply_config_to_state(state, &engine.pending);
}
