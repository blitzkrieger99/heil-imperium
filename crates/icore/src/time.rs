use std::time::Duration;

#[derive(Debug, Default)]
pub struct Time {
    delta: Duration,
    elapsed: Duration,
}

impl Time {
    pub fn delta(&self) -> Duration {
        self.delta
    }

    pub fn elapsed(&self) -> Duration {
        self.elapsed
    }

    pub fn update(&mut self, delta: Duration) {
        self.delta = delta;
        self.elapsed += delta;
    }

    pub fn delta_secs(&self) -> f32 {
        self.delta.as_secs_f32()
    }
}
