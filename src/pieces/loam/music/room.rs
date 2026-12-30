//! A small wooden room.
use super::guitar::opening;

const LINES: usize = 8;
/// Milliseconds from wall to wall.
const WAYS: [f32; LINES] = [11.3, 13.9, 17.1, 19.7, 23.9, 28.7, 33.1, 38.9];

pub struct Room {
    lines: [Vec<f32>; LINES],
    at: [usize; LINES],
    gains: [f32; LINES],
    dull: [f32; LINES],
    deep: [f32; LINES],
    open: f32,
    under: f32,
}
impl Room {
    /// One that rings for so many seconds.
    pub fn new(ringing: f32, rate: f32) -> Self {
        Self {
            lines: WAYS.map(|way| vec![0.; (way * rate / 1000.) as usize]),
            at: [0; LINES],
            gains: WAYS.map(|way| 10_f32.powf(-3. * way / 1000. / ringing)),
            dull: [0.; LINES],
            deep: [0.; LINES],
            open: opening(3800., rate),
            under: opening(61., rate),
        }
    }

    #[inline(always)]
    pub fn sound(&mut self, near: [f32; 2]) -> [f32; 2] {
        let mut out = [0.; LINES];
        for (i, out) in out.iter_mut().enumerate() {
            let x = self.lines[i][self.at[i]];
            self.dull[i] += self.open * (x - self.dull[i]);
            self.deep[i] += self.under * (self.dull[i] - self.deep[i]);
            *out = self.gains[i] * (self.dull[i] - 0.7 * self.deep[i]);
        }
        let sum = out.iter().sum::<f32>() * 2. / LINES as f32;
        for i in 0..LINES {
            let line = &mut self.lines[i];
            line[self.at[i]] = out[i] - sum + near[i % 2];
            self.at[i] = if self.at[i] + 1 == line.len() {
                0
            } else {
                self.at[i] + 1
            };
        }
        [
            out[0] - out[2] + out[4] - out[6],
            out[1] - out[3] + out[5] - out[7],
        ]
    }
}
