use serde::{Deserialize, Serialize};

pub const ENGINE_VERSION: &str = "1.0.0";
pub const FIXED_DT: f32 = 1.0 / 120.0;
pub const MAX_SUBSTEPS: u32 = 8;
pub const DEFAULT_WIDTH: f32 = 800.0;
pub const DEFAULT_HEIGHT: f32 = 600.0;
pub const MAX_BALL_CAP: i32 = 10_000;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArenaConfig {
    pub initial_balls: i32,
    pub ball_speed: f32,
    pub ball_radius: f32,
    pub max_balls: i32,
    pub duplication: i32,
    pub trails: bool,
    pub glow: bool,
    pub ball_collisions: bool,
    pub wall_duplication: bool,
    pub seed: u64,
}

impl Default for ArenaConfig {
    fn default() -> Self {
        Self {
            initial_balls: 100,
            ball_speed: 180.0,
            ball_radius: 6.0,
            max_balls: 10_000,
            duplication: 1,
            trails: true,
            glow: false,
            ball_collisions: false,
            wall_duplication: true,
            seed: 1,
        }
    }
}

impl ArenaConfig {
    pub fn validate(&self) -> Result<(), String> {
        if self.max_balls < 1 || self.max_balls > MAX_BALL_CAP {
            return Err("max balls out of range".into());
        }
        if self.initial_balls < 1 || self.initial_balls > self.max_balls {
            return Err("initial balls out of range".into());
        }
        if !(20.0..=800.0).contains(&self.ball_speed) {
            return Err("speed out of range".into());
        }
        if !(2.0..=24.0).contains(&self.ball_radius) {
            return Err("radius out of range".into());
        }
        if self.duplication < 0 || self.duplication > 8 {
            return Err("duplication out of range".into());
        }
        Ok(())
    }

    pub fn from_stored(stored: Option<&str>) -> (Self, bool) {
        let Some(raw) = stored.filter(|value| !value.is_empty()) else {
            return (Self::default(), false);
        };
        match serde_json::from_str::<ArenaConfig>(raw) {
            Ok(config) if config.validate().is_ok() => (config, false),
            _ => (Self::default(), true),
        }
    }

    pub fn to_stored(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{}".into())
    }
}

pub fn preset_config(id: &str) -> Option<(ArenaConfig, i32)> {
    let mut config = ArenaConfig::default();
    let max = match id {
        "light" => {
            config.initial_balls = 100;
            500
        }
        "medium" => {
            config.initial_balls = 500;
            2_000
        }
        "heavy" => {
            config.initial_balls = 1_000;
            4_000
        }
        "extreme" => {
            config.initial_balls = 5_000;
            8_000
        }
        "stress" => {
            config.initial_balls = 10_000;
            10_000
        }
        _ => return None,
    };
    config.max_balls = max;
    Some((config, max))
}
