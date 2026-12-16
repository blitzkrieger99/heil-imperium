#[derive(Debug, Default)]
pub struct Time {
    delta: f32,
    elapsed: f64,
}

impl Time {
    pub fn delta(&self) -> f32 {
        self.delta
    }

    pub fn elapsed(&self) -> f64 {
        self.elapsed
    }

    pub fn update(&mut self, delta: f32) {
        self.delta = delta;
        self.elapsed += delta as f64;
    }
}
