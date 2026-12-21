/// Structure-of-arrays ball storage. Inactive slots stay allocated until reset.
#[derive(Clone, Debug, Default)]
pub struct Balls {
    pub ids: Vec<u64>,
    pub x: Vec<f32>,
    pub y: Vec<f32>,
    pub prev_x: Vec<f32>,
    pub prev_y: Vec<f32>,
    pub vx: Vec<f32>,
    pub vy: Vec<f32>,
    pub radius: Vec<f32>,
    pub generation: Vec<u32>,
    pub active: Vec<bool>,
    pub wall_lock: Vec<u8>,
    next_id: u64,
}

pub const WALL_LEFT: u8 = 1;
pub const WALL_RIGHT: u8 = 2;
pub const WALL_TOP: u8 = 4;
pub const WALL_BOTTOM: u8 = 8;

impl Balls {
    pub fn len(&self) -> usize {
        self.ids.len()
    }

    pub fn active_count(&self) -> usize {
        self.active.iter().filter(|flag| **flag).count()
    }

    pub fn clear(&mut self) {
        self.ids.clear();
        self.x.clear();
        self.y.clear();
        self.prev_x.clear();
        self.prev_y.clear();
        self.vx.clear();
        self.vy.clear();
        self.radius.clear();
        self.generation.clear();
        self.active.clear();
        self.wall_lock.clear();
        self.next_id = 1;
    }

    pub fn spawn(&mut self, x: f32, y: f32, vx: f32, vy: f32, radius: f32, generation: u32) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.ids.push(id);
        self.x.push(x);
        self.y.push(y);
        self.prev_x.push(x);
        self.prev_y.push(y);
        self.vx.push(vx);
        self.vy.push(vy);
        self.radius.push(radius);
        self.generation.push(generation);
        self.active.push(true);
        self.wall_lock.push(0);
        id
    }
}
