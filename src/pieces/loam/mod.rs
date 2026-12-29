//! A forest floor, and the creek that crosses it, through the year.
mod sound;

use lull::loam_state::{snow, Year};
use macroquad::prelude::*;

pub struct Loam {
    sound: sound::Sound,
}

impl super::Place for Loam {
    async fn open() -> Self {
        Self {
            sound: sound::Sound::new(crate::device_rate()),
        }
    }
    fn frame(&mut self, _: f64, heard: bool) {
        let now = crate::wall_time();
        self.sound.frame(now, get_frame_time(), heard);
        let white = 0.1 + 0.3 * snow(Year::at(now).phase);
        clear_background(Color::new(white * 0.8, white, white * 0.7, 1.));
    }
    fn hush(&mut self) {
        self.sound.hush();
    }
}
