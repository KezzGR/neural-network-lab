pub struct Pulse {
    pub amplitude: f32,
    pub duration: f32,
    pub period: f32,
}

impl Pulse {
    pub fn current_at(&self, t: f32) -> f32 {
        if t % self.period < self.duration {
            self.amplitude
        } else {
            0.0
        }
    }
}
