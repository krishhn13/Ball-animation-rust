/// Uniform grid rebuilt each collision pass. Cell size tracks the largest radius.
#[derive(Default)]
pub struct SpatialIndex {
    cell: f32,
    cols: i32,
    rows: i32,
    buckets: Vec<Vec<usize>>,
}

impl SpatialIndex {
    pub fn rebuild(&mut self, width: f32, height: f32, radius: f32, xs: &[f32], ys: &[f32], active: &[bool]) {
        self.cell = (radius * 2.0).max(8.0);
        self.cols = ((width / self.cell).ceil() as i32).max(1);
        self.rows = ((height / self.cell).ceil() as i32).max(1);
        let count = (self.cols * self.rows) as usize;
        if self.buckets.len() != count {
            self.buckets = vec![Vec::new(); count];
        } else {
            for bucket in &mut self.buckets {
                bucket.clear();
            }
        }
        for index in 0..xs.len() {
            if !active[index] {
                continue;
            }
            let col = ((xs[index] / self.cell) as i32).clamp(0, self.cols - 1);
            let row = ((ys[index] / self.cell) as i32).clamp(0, self.rows - 1);
            self.buckets[(row * self.cols + col) as usize].push(index);
        }
    }

    pub fn for_neighbors(&self, x: f32, y: f32, mut visit: impl FnMut(usize)) {
        let col = ((x / self.cell) as i32).clamp(0, self.cols - 1);
        let row = ((y / self.cell) as i32).clamp(0, self.rows - 1);
        for dy in -1..=1 {
            for dx in -1..=1 {
                let c = col + dx;
                let r = row + dy;
                if c < 0 || r < 0 || c >= self.cols || r >= self.rows {
                    continue;
                }
                for &index in &self.buckets[(r * self.cols + c) as usize] {
                    visit(index);
                }
            }
        }
    }
}
