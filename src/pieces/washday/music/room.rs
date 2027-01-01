//! What little of a sound the yard gives back: a wall behind the listener, the ground, a shed.
use crate::synth::Band;

const LINES: usize = 6;
/// Milliseconds there and back.
const WAYS: [f32; LINES] = [19.3, 26.9, 33.7, 43.1, 52.7, 61.3];
/// The first returns: milliseconds, how loud, and in which ear more.
const FIRST: [(f32, f32, f32); 5] = [
    (3.1, 0.30, 0.5),
    (11.7, 0.20, 0.25),
    (17.9, 0.17, 0.8),
    (29.3, 0.12, 0.4),
    (41.9, 0.08, 0.65),
];

pub struct Room {
    past: Vec<f32>,
    at: usize,
    first: [(usize, f32, f32); 5],
    lines: [Vec<f32>; LINES],
    heads: [usize; LINES],
    gains: [f32; LINES],
    dull: [f32; LINES],
    open: f32,
    under: Band,
    wet: f32,
}
impl Room {
    /// `wet` is how much of the long return is heard, which rings for so many seconds.
    pub fn new(wet: f32, ringing: f32, rate: f32) -> Self {
        let samples = |ms: f32| (ms * rate / 1000.) as usize;
        let mut under = Band::default();
        under.tune(160., 0.7, rate);
        Self {
            past: vec![0.; samples(50.) + 1],
            at: 0,
            first: FIRST.map(|(ms, loud, side)| (samples(ms), loud, side)),
            lines: WAYS.map(|way| vec![0.; samples(way)]),
            heads: [0; LINES],
            gains: WAYS.map(|way| 10_f32.powf(-3. * way / 1000. / ringing)),
            dull: [0.; LINES],
            open: 1. - (-std::f32::consts::TAU * 2600. / rate).exp(),
            under,
            wet,
        }
    }

    /// What comes back into each ear.
    #[inline]
    pub fn back(&mut self, x: f32) -> [f32; 2] {
        self.at = if self.at + 1 == self.past.len() {
            0
        } else {
            self.at + 1
        };
        self.past[self.at] = x;
        let mut ears = [0.; 2];
        for (late, loud, side) in self.first {
            let i = if self.at >= late {
                self.at - late
            } else {
                self.at + self.past.len() - late
            };
            let y = loud * self.past[i];
            ears[0] += y * (1. - side);
            ears[1] += y * side;
        }
        let (low, _) = self.under.pass(x);
        let fed = x - low;
        let mut out = [0.; LINES];
        for (k, out) in out.iter_mut().enumerate() {
            let y = self.lines[k][self.heads[k]];
            self.dull[k] += self.open * (y - self.dull[k]);
            *out = self.gains[k] * self.dull[k];
        }
        let sum = out.iter().sum::<f32>() * 2. / LINES as f32;
        for k in 0..LINES {
            let line = &mut self.lines[k];
            line[self.heads[k]] = out[k] - sum + fed;
            self.heads[k] = if self.heads[k] + 1 == line.len() {
                0
            } else {
                self.heads[k] + 1
            };
        }
        [
            ears[0] + self.wet * (out[0] - out[2] + out[4]),
            ears[1] + self.wet * (out[1] - out[3] + out[5]),
        ]
    }
}
