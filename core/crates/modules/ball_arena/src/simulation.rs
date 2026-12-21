use crate::ball::Balls;
use crate::collisions::{resolve_balls, resolve_walls};
use crate::config::{ArenaConfig, FIXED_DT};
use crate::rng::Rng;
use crate::spatial_index::SpatialIndex;

pub struct StepResult {
    pub wall_hits: u32,
    pub spawned: u32,
}

pub fn spawn_initial(balls: &mut Balls, config: &ArenaConfig, rng: &mut Rng, width: f32, height: f32) {
    balls.clear();
    let count = config.initial_balls.min(config.max_balls).max(0) as usize;
    for _ in 0..count {
        spawn_random(balls, config, rng, width, height, 0);
    }
}

pub fn spawn_random(
    balls: &mut Balls,
    config: &ArenaConfig,
    rng: &mut Rng,
    width: f32,
    height: f32,
    generation: u32,
) {
    let r = config.ball_radius;
    let x = rng.range_f32(r + 1.0, (width - r - 1.0).max(r + 1.0));
    let y = rng.range_f32(r + 1.0, (height - r - 1.0).max(r + 1.0));
    let angle = rng.range_f32(0.0, std::f32::consts::TAU);
    let speed = config.ball_speed * rng.range_f32(0.75, 1.25);
    balls.spawn(x, y, angle.cos() * speed, angle.sin() * speed, r, generation);
}

pub fn step(
    balls: &mut Balls,
    config: &ArenaConfig,
    rng: &mut Rng,
    grid: &mut SpatialIndex,
    width: f32,
    height: f32,
    total_created: &mut u32,
) -> StepResult {
    for i in 0..balls.len() {
        if !balls.active[i] {
            continue;
        }
        balls.prev_x[i] = balls.x[i];
        balls.prev_y[i] = balls.y[i];
        balls.x[i] += balls.vx[i] * FIXED_DT;
        balls.y[i] += balls.vy[i] * FIXED_DT;
    }

    let hits = resolve_walls(balls, width, height);
    let mut spawned = 0;
    if config.wall_duplication && config.duplication > 0 {
        for hit in &hits {
            for _ in 0..config.duplication {
                if balls.active_count() as i32 >= config.max_balls {
                    break;
                }
                let i = hit.index;
                let jitter = rng.range_f32(-0.6, 0.6);
                let speed = config.ball_speed * rng.range_f32(0.8, 1.2);
                let angle = balls.vy[i].atan2(balls.vx[i]) + jitter;
                let r = config.ball_radius;
                let x = balls.x[i].clamp(r, width - r);
                let y = balls.y[i].clamp(r, height - r);
                balls.spawn(x, y, angle.cos() * speed, angle.sin() * speed, r, balls.generation[i] + 1);
                spawned += 1;
                *total_created += 1;
            }
        }
    }

    if config.ball_collisions {
        resolve_balls(balls, grid, width, height);
        resolve_walls(balls, width, height);
    }

    StepResult { wall_hits: hits.len() as u32, spawned }
}
