use crate::config::ArenaConfig;

/// Host facts the apps can supply. Empty strings mean unavailable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostInfo {
    pub platform: String,
    pub device: String,
    pub os: String,
    pub backend: String,
    pub app_version: String,
}

impl Default for HostInfo {
    fn default() -> Self {
        Self {
            platform: "unknown".into(),
            device: String::new(),
            os: String::new(),
            backend: String::new(),
            app_version: String::new(),
        }
    }
}

pub fn memory_label(process_bytes: i64, rust_estimate: i64) -> String {
    if process_bytes > 0 {
        format!("{process_bytes}")
    } else if rust_estimate > 0 {
        format!("estimate:{rust_estimate}")
    } else {
        "unavailable".into()
    }
}

pub fn rust_heap_estimate(ball_count: i32) -> i64 {
    (ball_count as i64) * 64
}

pub fn config_from_state_fields(
    initial_balls: i32,
    ball_speed: f64,
    ball_radius: f64,
    max_balls: i32,
    duplication: i32,
    trails: bool,
    glow: bool,
    ball_collisions: bool,
    wall_duplication: bool,
    seed: i64,
) -> ArenaConfig {
    ArenaConfig {
        initial_balls,
        ball_speed: ball_speed as f32,
        ball_radius: ball_radius as f32,
        max_balls,
        duplication,
        trails,
        glow,
        ball_collisions,
        wall_duplication,
        seed: seed.max(0) as u64,
    }
}
