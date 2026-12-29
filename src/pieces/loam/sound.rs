//! What is heard on the forest floor.

pub struct Sound;

impl Sound {
    pub fn new(_rate: u32) -> Self {
        Self
    }
    /// Once a frame, with the seconds of the epoch and those the last frame took.
    pub fn frame(&mut self, _epoch: f64, _dt: f32, _heard: bool) {}
    pub fn hush(&mut self) {}
}
