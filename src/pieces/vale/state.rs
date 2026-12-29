//! An open ring world and the piece of country before the eye, in kilometres.
use crate::noise::{fractal, hash, mix, smoothstep};
use crate::rest::rest;

/// From the axis to the ground, and from the middle to either wall.
pub const RADIUS: f32 = 1000.;
pub const WIDE: f32 = 250.;
/// How high the walls stand that keep the air in.
pub const WALL: f32 = 100.;
/// The lake's level.
pub const WATER: f32 = 0.022;

/// Cells along each side of the map, which meets itself at its edges.
pub const SIDE: usize = 1024;
/// How far the map reaches.
pub const REACH: f32 = 24.576;
/// The highest it holds.
pub const PEAK: f32 = 3.2;

/// How hard it blows, from about 0 to 1. The treetops and the sound of them both follow it.
pub fn gust(seconds: f64) -> f32 {
    smoothstep(0.27, 0.70, fractal((seconds / 23.) as f32, 3.7, 2))
}

/// Cells looked at between two rests.
const STRETCH: usize = 16384;

struct Land {
    side: usize,
    height: Vec<f32>,
    /// What each cell drains into, itself if it lies under water.
    into: Vec<u32>,
    /// Every cell after the one it drains into.
    order: Vec<u32>,
    /// Ground drained, in cells.
    drained: Vec<f32>,
    /// How fast the ground rises, nothing where the lowlands stay at their level.
    uplift: Vec<f32>,
    /// How steep the rock stands.
    stands: Vec<f32>,
}

/// Noise that meets itself after `across` cells.
fn round_noise(x: f32, y: f32, across: f32, seed: f32) -> f32 {
    let at = |x: f32, y: f32| fractal(x + seed, y + seed * 1.7, 4);
    let (u, v) = (x / across, y / across);
    let ease = |t: f32| smoothstep(0.5, 1., t);
    let (a, b) = (ease(u), ease(v));
    mix(
        mix(at(x, y), at(x - across, y), a),
        mix(at(x, y - across), at(x - across, y - across), a),
        b,
    )
}

impl Land {
    async fn new(side: usize) -> Self {
        let at = |cell: usize, waves: f32, seed: f32| {
            let part = |k: usize| k as f32 / side as f32 * waves;
            round_noise(part(cell % side), part(cell / side), waves, seed)
        };
        let count = side * side;
        let mut land = Self {
            side,
            height: Vec::with_capacity(count),
            into: vec![0; count],
            order: vec![0; count],
            drained: vec![0.; count],
            uplift: Vec::with_capacity(count),
            stands: Vec::with_capacity(count),
        };
        for cell in 0..count {
            if cell % 256 == 0 {
                rest().await;
            }
            land.height
                .push(0.05 * hash(cell as i32, 5) + 0.3 * at(cell, 6., 3.));
            land.uplift
                .push(0.035 * smoothstep(0.42, 0.66, at(cell, 5., 40.)));
            land.stands.push(0.45 + 1.1 * at(cell, 17., 71.));
        }
        land
    }

    /// The same country at twice the detail.
    async fn finer(self) -> Self {
        let n = self.side;
        let side = n * 2;
        let mut fine = Self {
            side,
            height: Vec::with_capacity(side * side),
            into: vec![0; side * side],
            order: vec![0; side * side],
            drained: vec![0.; side * side],
            uplift: Vec::with_capacity(side * side),
            stands: Vec::with_capacity(side * side),
        };
        for y in 0..side {
            if y % 8 == 0 {
                rest().await;
            }
            for x in 0..side {
                let at = |field: &[f32]| {
                    let h = |i: usize, j: usize| field[(j % n) * n + i % n];
                    let (i, j) = (x / 2, y / 2);
                    let (u, v) = ((x % 2) as f32 * 0.5, (y % 2) as f32 * 0.5);
                    mix(
                        mix(h(i, j), h(i + 1, j), u),
                        mix(h(i, j + 1), h(i + 1, j + 1), u),
                        v,
                    )
                };
                let height = at(&self.height);
                let rough = hash((y * side + x) as i32, n as i32) - 0.5;
                let grit = 14. / n as f32;
                fine.height
                    .push(height + 0.45 * grit * rough * smoothstep(0., 0.1, height));
                fine.uplift.push(at(&self.uplift));
                fine.stands.push(at(&self.stands) * (1. + 0.35 * rough));
            }
        }
        fine
    }

    /// Lets rivers cut the rising ground, all of it at once however long the step.
    async fn wear(&mut self, cutting: f32) {
        let n = self.side;
        let cell = REACH / n as f32;
        let uplift = &self.uplift;
        const WAYS: [(usize, usize, f32); 8] = [
            (1, 0, 1.),
            (usize::MAX, 0, 1.),
            (0, 1, 1.),
            (0, usize::MAX, 1.),
            (1, 1, std::f32::consts::SQRT_2),
            (usize::MAX, 1, std::f32::consts::SQRT_2),
            (1, usize::MAX, std::f32::consts::SQRT_2),
            (usize::MAX, usize::MAX, std::f32::consts::SQRT_2),
        ];
        // Each cell drains down its steepest side.
        let mut givers = vec![0_u32; n * n + 1];
        for j in 0..n {
            if j % 8 == 0 {
                rest().await;
            }
            for i in 0..n {
                let at = j * n + i;
                let here = self.height[at];
                let (mut best, mut fall) = (at, 0.);
                if uplift[at] > 0. {
                    for (way, (di, dj, far)) in WAYS.into_iter().enumerate() {
                        let to =
                            (j.wrapping_add(dj) & (n - 1)) * n + (i.wrapping_add(di) & (n - 1));
                        // Cracks in the rock lead water aside, or it would run with the grid.
                        let leads = 0.55 + 0.9 * hash(at as i32, way as i32);
                        let drop = (here - self.height[to]) / far * leads;
                        if drop > fall {
                            (best, fall) = (to, drop);
                        }
                    }
                }
                self.into[at] = best as u32;
                givers[best + 1] += 1;
            }
        }
        // Whoever drains into a cell, listed cell by cell.
        for i in 0..n * n {
            if i % STRETCH == 0 {
                rest().await;
            }
            givers[i + 1] += givers[i];
        }
        let mut next = givers.clone();
        let mut given = vec![0_u32; n * n];
        for (at, &to) in self.into.iter().enumerate() {
            if at % STRETCH == 0 {
                rest().await;
            }
            let to = to as usize;
            given[next[to] as usize] = at as u32;
            next[to] += 1;
        }
        let mut count = 0;
        let mut waiting = vec![];
        for mouth in 0..n * n {
            if self.into[mouth] as usize != mouth {
                continue;
            }
            waiting.push(mouth as u32);
            while let Some(at) = waiting.pop() {
                if count % STRETCH == 0 {
                    rest().await;
                }
                self.order[count] = at;
                count += 1;
                let at = at as usize;
                for &giver in &given[givers[at] as usize..givers[at + 1] as usize] {
                    if giver as usize != at {
                        waiting.push(giver);
                    }
                }
            }
        }
        self.drained.fill(1.);
        for (k, &at) in self.order.iter().enumerate().rev() {
            if k % STRETCH == 0 {
                rest().await;
            }
            let to = self.into[at as usize];
            if to != at {
                self.drained[to as usize] += self.drained[at as usize];
            }
        }
        for k in 0..n * n {
            if k % STRETCH == 0 {
                rest().await;
            }
            let at = self.order[k] as usize;
            let to = self.into[at] as usize;
            let risen = self.height[at] + uplift[at];
            if to == at {
                // A hollow without a way out silts up.
                self.height[at] = if uplift[at] > 0. {
                    risen
                } else {
                    self.height[at].min(0.02)
                };
                continue;
            }
            let straight = to % n == at % n || to / n == at / n;
            let far = if straight {
                cell
            } else {
                cell * std::f32::consts::SQRT_2
            };
            let cut = cutting * (self.drained[at] * cell * cell).powf(0.45) / far;
            let low = self.height[to];
            self.height[at] = ((risen + cut * low) / (1. + cut)).min(low + self.stands[at] * far);
        }
    }

    /// Soil creeps downhill and rounds what is sharp.
    async fn soften(&mut self, share: f32) {
        let n = self.side;
        let old = self.height.clone();
        for j in 0..n {
            if j % 8 == 0 {
                rest().await;
            }
            for i in 0..n {
                let h = |i: usize, j: usize| old[(j & (n - 1)) * n + (i & (n - 1))];
                let around = h(i + 1, j) + h(i + n - 1, j) + h(i, j + 1) + h(i, j + n - 1);
                let at = j * n + i;
                self.height[at] = mix(old[at], around / 4., share);
            }
        }
    }
}

/// The country as texels: height in two bytes, high one first, then how much water gathers
/// there, then how hollow the ground is.
pub async fn country() -> Vec<u8> {
    let mut land = Land::new(SIDE / 8).await;
    for (level, rounds) in [90, 24, 12, 7].into_iter().enumerate() {
        if level > 0 {
            land = land.finer().await;
        }
        for _ in 0..rounds {
            land.wear(0.075).await;
        }
        land.soften(0.3).await;
    }
    let n = SIDE;
    let sharp = land.height.clone();
    for _ in 0..12 {
        land.soften(1.).await;
    }
    let mut texels = Vec::with_capacity(n * n * 4);
    for at in 0..n * n {
        if at % (n * 32) == 0 {
            rest().await;
        }
        let tall = ((sharp[at] / PEAK).clamp(0., 1.) * 65535.) as u16;
        let [high, low] = tall.to_be_bytes();
        let gathered = (land.drained[at].log2() / 18.).clamp(0., 1.);
        let hollow = (0.5 + (land.height[at] - sharp[at]) / 0.16).clamp(0., 1.);
        texels.extend([high, low, (gathered * 255.) as u8, (hollow * 255.) as u8]);
    }
    texels
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;
    use std::future::Future;
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    #[test]
    fn spin_gives_weight_and_the_walls_hold_the_air() {
        // Seconds in a turn that presses with one gravity on the ground.
        let turn = TAU * (RADIUS * 1000. / 9.81).sqrt();
        assert!((turn / 60. - 33.43).abs() < 0.05, "{}", turn / 60.);
        // Air thins by e every 8 km, a little faster as weight falls off toward the axis.
        let left = (-(WALL - WALL * WALL / (2. * RADIUS)) / 8.0).exp();
        assert!(left < 2e-5, "{left}");
    }

    #[test]
    fn wind_comes_and_goes_slowly() {
        let blown: Vec<f32> = (0..7200).map(|i| gust(i as f64 * 0.5)).collect();
        let mean = blown.iter().sum::<f32>() / blown.len() as f32;
        assert!((0.3..0.7).contains(&mean), "{mean}");
        assert!(blown
            .windows(2)
            .all(|pair| (pair[1] - pair[0]).abs() < 0.12));
        let lulls = blown
            .windows(2)
            .filter(|pair| pair[0] >= mean && pair[1] < mean);
        let lulls = lulls.count();
        assert!((40..200).contains(&lulls), "{lulls}");
    }

    #[test]
    fn rivers_cut_a_country_of_lakes_and_peaks_that_meets_itself() {
        let mut making = pin!(country());
        let mut context = Context::from_waker(Waker::noop());
        let texels = loop {
            if let Poll::Ready(texels) = making.as_mut().poll(&mut context) {
                break texels;
            }
        };
        let height: Vec<f32> = texels
            .chunks(4)
            .map(|t| u16::from_be_bytes([t[0], t[1]]) as f32 / 65535. * PEAK)
            .collect();
        let share = |is: &dyn Fn(f32) -> bool| {
            height.iter().filter(|&&h| is(h)).count() as f32 / height.len() as f32
        };
        let (lakes, peaks) = (share(&|h| h < WATER), share(&|h| h > 1.5));
        assert!((0.05..0.5).contains(&lakes), "{lakes}");
        assert!((0.005..0.3).contains(&peaks), "{peaks}");
        assert!(share(&|h| h >= PEAK) == 0.);
        // Across the map's edge the ground steps no more than within it.
        let step = |a: usize, b: usize, along: usize, across: usize| {
            let at = |line: usize, j: usize| height[line * along + j * across];
            let steps = (0..SIDE).map(|j| (at(a, j) - at(b, j)).abs());
            steps.sum::<f32>() / SIDE as f32
        };
        for (along, across) in [(1, SIDE), (SIDE, 1)] {
            assert!(step(0, SIDE - 1, along, across) < 2. * step(500, 499, along, across));
        }
    }
}
