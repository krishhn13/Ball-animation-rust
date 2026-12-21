use crate::ball::{Balls, WALL_BOTTOM, WALL_LEFT, WALL_RIGHT, WALL_TOP};
use crate::spatial_index::SpatialIndex;

pub struct WallHit {
    pub index: usize,
}

pub fn resolve_walls(balls: &mut Balls, width: f32, height: f32) -> Vec<WallHit> {
    let mut hits = Vec::new();
    for i in 0..balls.len() {
        if !balls.active[i] {
            continue;
        }
        let r = balls.radius[i];
        let mut lock = balls.wall_lock[i];
        let mut collided = false;

        if balls.x[i] - r < 0.0 {
            balls.x[i] = r;
            if lock & WALL_LEFT == 0 {
                balls.vx[i] = balls.vx[i].abs();
                collided = true;
            }
            lock |= WALL_LEFT;
        } else if balls.x[i] - r > 1.0 {
            lock &= !WALL_LEFT;
        }

        if balls.x[i] + r > width {
            balls.x[i] = width - r;
            if lock & WALL_RIGHT == 0 {
                balls.vx[i] = -balls.vx[i].abs();
                collided = true;
            }
            lock |= WALL_RIGHT;
        } else if balls.x[i] + r < width - 1.0 {
            lock &= !WALL_RIGHT;
        }

        if balls.y[i] - r < 0.0 {
            balls.y[i] = r;
            if lock & WALL_TOP == 0 {
                balls.vy[i] = balls.vy[i].abs();
                collided = true;
            }
            lock |= WALL_TOP;
        } else if balls.y[i] - r > 1.0 {
            lock &= !WALL_TOP;
        }

        if balls.y[i] + r > height {
            balls.y[i] = height - r;
            if lock & WALL_BOTTOM == 0 {
                balls.vy[i] = -balls.vy[i].abs();
                collided = true;
            }
            lock |= WALL_BOTTOM;
        } else if balls.y[i] + r < height - 1.0 {
            lock &= !WALL_BOTTOM;
        }

        balls.wall_lock[i] = lock;
        if balls.vx[i].abs() < 8.0 {
            balls.vx[i] = if balls.vx[i] < 0.0 { -8.0 } else { 8.0 };
        }
        if balls.vy[i].abs() < 8.0 {
            balls.vy[i] = if balls.vy[i] < 0.0 { -8.0 } else { 8.0 };
        }
        if collided {
            hits.push(WallHit { index: i });
        }
    }
    hits
}

pub fn resolve_balls(balls: &mut Balls, index: &mut SpatialIndex, width: f32, height: f32) {
    let max_radius = balls.radius.iter().copied().fold(0.0_f32, f32::max);
    index.rebuild(width, height, max_radius, &balls.x, &balls.y, &balls.active);
    let count = balls.len();
    for i in 0..count {
        if !balls.active[i] {
            continue;
        }
        let mut neighbors = Vec::new();
        index.for_neighbors(balls.x[i], balls.y[i], |j| neighbors.push(j));
        for j in neighbors {
            if j <= i || !balls.active[j] {
                continue;
            }
            let dx = balls.x[j] - balls.x[i];
            let dy = balls.y[j] - balls.y[i];
            let dist_sq = dx * dx + dy * dy;
            let min_dist = balls.radius[i] + balls.radius[j];
            if dist_sq <= 0.0001 || dist_sq >= min_dist * min_dist {
                continue;
            }
            let dist = dist_sq.sqrt();
            let nx = dx / dist;
            let ny = dy / dist;
            let overlap = min_dist - dist;
            balls.x[i] -= nx * overlap * 0.5;
            balls.y[i] -= ny * overlap * 0.5;
            balls.x[j] += nx * overlap * 0.5;
            balls.y[j] += ny * overlap * 0.5;
            let rvx = balls.vx[j] - balls.vx[i];
            let rvy = balls.vy[j] - balls.vy[i];
            let closing = rvx * nx + rvy * ny;
            if closing < 0.0 {
                balls.vx[i] += closing * nx;
                balls.vy[i] += closing * ny;
                balls.vx[j] -= closing * nx;
                balls.vy[j] -= closing * ny;
            }
        }
    }
}
