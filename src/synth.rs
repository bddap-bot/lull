//! What the pieces' sounds are made with.
use std::f32::consts::{FRAC_PI_2, PI};

pub struct Random(u32);
impl Random {
    pub fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(2654435769) ^ 0x7123_abcd | 1)
    }
    /// From zero to one.
    pub fn share(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1 << 24) as f32
    }
    pub fn range(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.share()
    }
    pub fn count(&mut self, low: usize, high: usize) -> usize {
        low + (self.share() * (high + 1 - low) as f32) as usize
    }
    /// One that goes its own way, for noise: how much of it is drawn depends on the device.
    pub fn fork(&mut self) -> Self {
        Self::new((self.share() * (1 << 24) as f32) as u32)
    }
    pub fn noise(&mut self) -> f32 {
        self.range(-1., 1.)
    }
}

/// Lets the sound about a pitch through.
#[derive(Clone, Copy, Default)]
pub struct Band {
    gain: f32,
    damping: f32,
    held: [f32; 2],
}
impl Band {
    pub fn tune(&mut self, pitch: f32, sharpness: f32, rate: f32) {
        self.gain = (PI * (pitch / rate).min(0.45)).tan();
        self.damping = 1. / sharpness;
    }
    /// Passes a sample at a pitch of its own.
    pub fn through(&mut self, x: f32, pitch: f32, sharpness: f32, rate: f32) -> (f32, f32) {
        self.tune(pitch, sharpness, rate);
        self.pass(x)
    }
    /// What lies below the pitch, and what lies about it.
    pub fn pass(&mut self, x: f32) -> (f32, f32) {
        let [band, low] = self.held;
        let open = 1. / (1. + self.gain * (self.gain + self.damping));
        let over = x - low;
        let about = open * (band + self.gain * over);
        let below = low + self.gain * about;
        self.held = [2. * about - band, 2. * below - low];
        (below, self.damping * about)
    }
}

/// How loud a sound from some way aside is in each ear, from fully left at -1 to right at 1.
pub fn ears(aside: f32) -> [f32; 2] {
    let (right, left) = ((aside.clamp(-1., 1.) + 1.) * 0.5 * FRAC_PI_2).sin_cos();
    [left, right]
}

/// Eases from zero to one.
pub fn ease(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

/// Leaves quiet as it is and holds what is loud under a ceiling.
pub fn rounded(x: f32, ceiling: f32) -> f32 {
    ceiling * (x / ceiling).tanh()
}

/// Lays the last `over` frames under the first, so that the end runs on into the beginning.
pub fn meet(frames: &mut Vec<[f32; 2]>, over: usize) {
    let count = frames.len() - over;
    for i in 0..over {
        let share = (i as f32 / over as f32 * FRAC_PI_2).sin_cos();
        for k in 0..2 {
            frames[i][k] = frames[i][k] * share.0 + frames[count + i][k] * share.1;
        }
    }
    frames.truncate(count);
}
