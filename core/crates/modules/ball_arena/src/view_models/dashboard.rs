use crate::engine::Engine;
use crate::model::{memory_label, rust_heap_estimate};
use crate::view_models::arena::ArenaState;

pub fn sync_dashboard(engine: &Engine, state: &mut ArenaState, process_bytes: i64) {
    state.activeBalls = engine.balls.active_count() as i32;
    state.totalCreated = engine.total_created as i32;
    state.wallCollisions = engine.wall_collisions as i32;
    state.fps = engine.metrics.fps;
    state.avgFrameMs = engine.metrics.avg_frame_ms;
    state.p95FrameMs = engine.metrics.p95_frame_ms;
    state.minFps = engine.metrics.min_fps;
    state.maxFps = engine.metrics.max_fps;
    state.runtimeMs = engine.metrics.runtime_ms;
    state.memoryLabel = memory_label(process_bytes, rust_heap_estimate(state.activeBalls));
    state.fpsHistory = serde_json::to_string(&engine.metrics.fps_history).unwrap_or_else(|_| "[]".into());
    state.ballsHistory = serde_json::to_string(&engine.metrics.balls_history).unwrap_or_else(|_| "[]".into());
    state.frameHistory = serde_json::to_string(&engine.metrics.frame_history).unwrap_or_else(|_| "[]".into());
    state.status = engine.status.as_str().into();
    state.arenaWidth = engine.width as f64;
    state.arenaHeight = engine.height as f64;
    state.configError = engine.config_error;
}
