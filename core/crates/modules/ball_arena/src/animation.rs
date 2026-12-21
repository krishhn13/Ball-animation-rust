use crate::ball::Balls;

pub const FRAME_HEADER: usize = 7;

/// Packed layout: count, alpha, trails, glow, width, height, frame, then
/// id, x, y, prev_x, prev_y, radius, generation for each active ball.
pub fn pack_frame(balls: &Balls, width: f32, height: f32, trails: bool, glow: bool, frame: u64, out: &mut Vec<f64>) {
    out.clear();
    let active = balls.active_count();
    out.reserve(FRAME_HEADER + active * 7);
    out.push(active as f64);
    out.push(1.0);
    out.push(if trails { 1.0 } else { 0.0 });
    out.push(if glow { 1.0 } else { 0.0 });
    out.push(width as f64);
    out.push(height as f64);
    out.push(frame as f64);
    for i in 0..balls.len() {
        if !balls.active[i] {
            continue;
        }
        out.push(balls.ids[i] as f64);
        out.push(balls.x[i] as f64);
        out.push(balls.y[i] as f64);
        out.push(balls.prev_x[i] as f64);
        out.push(balls.prev_y[i] as f64);
        out.push(balls.radius[i] as f64);
        out.push(balls.generation[i] as f64);
    }
}
