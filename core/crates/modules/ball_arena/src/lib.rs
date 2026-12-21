//! Ball Multiplication Arena. Simulation, metrics, and benchmarks live here.
//! Apps render packed frames and persist the JSON the effects name.

mod animation;
mod ball;
mod benchmark;
mod collisions;
mod config;
mod engine;
mod metrics;
mod model;
mod repository;
mod rng;
mod service;
mod simulation;
mod spatial_index;
mod view_models;

pub use view_models::arena::{
    arena_background, arena_foreground, arena_load, arena_pause, arena_reduce, arena_report_memory, arena_reset, arena_resume,
    arena_set_arena_size, arena_set_ball_collisions, arena_set_ball_radius, arena_set_ball_speed, arena_set_duplication,
    arena_set_glow, arena_set_initial_balls, arena_set_max_balls, arena_set_seed, arena_set_trails, arena_set_wall_duplication,
    arena_start, arena_tick, ArenaAction, ArenaEffect, ArenaState, ArenaStep, ArenaStore,
};
pub use view_models::benchmark::{
    benchmarks_background, benchmarks_clear_history, benchmarks_compare, benchmarks_load, benchmarks_reduce,
    benchmarks_report_memory, benchmarks_select_left, benchmarks_select_preset, benchmarks_select_right, benchmarks_set_ball_collisions,
    benchmarks_set_ball_radius, benchmarks_set_ball_speed, benchmarks_set_duplication, benchmarks_set_duration, benchmarks_set_glow,
    benchmarks_set_host, benchmarks_set_initial_balls, benchmarks_set_max_balls, benchmarks_set_seed, benchmarks_set_trails,
    benchmarks_set_wall_duplication, benchmarks_start, benchmarks_stop,     benchmarks_tick, BenchmarkAction, BenchmarkEffect,
    BenchmarkRecordView, BenchmarkState, BenchmarkStep, BenchmarksStore,
};

pub fn engine_version() -> String {
    crate::config::ENGINE_VERSION.to_string()
}

pub fn history_views(history: &str) -> Vec<BenchmarkRecordView> {
    serde_json::from_str(history).unwrap_or_default()
}
