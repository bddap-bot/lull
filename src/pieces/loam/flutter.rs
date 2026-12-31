//! Butterflies that come by in the warm part of the year.
use super::ground::height;
use lull::loam_state::{chance, Year, PASSAGE, STAY};
use lull::noise::smoothstep;
use macroquad::prelude::{vec3, Mat4, Quat, Vec3};
use std::f32::consts::TAU;

/// Seconds one is about, and how many could be, one after another, while the year stands still.
const STAYS: f64 = 22.;
const VISITS: u64 = 6;
const _: () = assert!(PASSAGE + STAYS * VISITS as f64 <= STAY);

pub struct Butterfly {
    slot: u64,
    began: f64,
    /// Which of the four in `wing.frag`.
    pub kind: usize,
}
impl Butterfly {
    /// The one that is about, if any is.
    pub fn at(now: f64) -> Option<Self> {
        let year = Year::at(now);
        // Brimstones wake first, whites and blues follow, and speckled woods fly into the autumn.
        let kinds: &[usize] = match (year.phase * 12.).round() as u64 {
            1 => &[1],
            2 => &[1, 2, 3],
            3 | 4 => &[0, 0, 2, 3],
            5 => &[0],
            _ => return None,
        };
        let visit = ((year.since - PASSAGE) / STAYS).floor();
        if !(0. ..VISITS as f64).contains(&visit) {
            return None;
        }
        let slot = year.stop * VISITS + visit as u64;
        (chance(slot, 80) < 0.45).then(|| Self {
            slot,
            began: now - year.since + PASSAGE + visit * STAYS,
            kind: kinds[(chance(slot, 81) * kinds.len() as f32) as usize],
        })
    }

    fn place(&self, t: f32) -> Vec3 {
        let c = |k: u64| chance(self.slot, k);
        let side = if c(82) < 0.5 { -1. } else { 1. };
        let part = t / STAYS as f32;
        // It is quick to come and to go, and dallies between.
        let along = part + 0.13 * (part * 2. * TAU).sin() / 2.;
        let wave = |every: f32, k: u64| (t * TAU / every + c(k) * TAU).sin();
        let away = 9. + 3.5 * c(83) + 4. * (c(84) - 0.3) * along + 0.9 * wave(6.1, 85);
        let wide = 0.95 * away + 1.5;
        let x = side * wide * (2. * along - 1.)
            + 1.1 * wave(4.3, 86)
            + 0.45 * wave(1.7, 87)
            + 0.12 * wave(0.62, 88);
        let up = 2.3
            + 0.6 * wave(5.2, 89)
            + 0.38 * wave(1.45, 90)
            + 0.13 * wave(0.51, 91)
            + 2.5 * smoothstep(0.35, 0.5, (part - 0.5).abs());
        vec3(x, height(x, away).max(0.) + up, -away)
    }

    /// How far its wings are up, in radians.
    fn wings(&self, t: f32) -> f32 {
        let c = |k: u64| chance(self.slot, k);
        // It beats in bursts, and sails between them on wings held up a little.
        let beats = smoothstep(
            -0.75,
            -0.35,
            (t * 2.9 + c(92) * TAU).sin() + 0.4 * (t * 4.7).sin(),
        );
        let beat = 0.25 + 1.1 * (t * 9.5 * TAU).sin();
        0.38 + (beat - 0.38) * beats
    }

    /// Its right wings, its left wings and its body, out along x and ahead along -z.
    pub fn parts(&self, now: f64) -> [Mat4; 3] {
        let t = (now - self.began) as f32;
        let at = self.place(t);
        let way = self.place(t + 0.12) - self.place(t - 0.12);
        let wings = self.wings(t);
        let lean = (way.x * 0.6).clamp(-0.35, 0.35);
        let body = Mat4::from_rotation_translation(
            Quat::from_rotation_y((-way.x).atan2(-way.z))
                * Quat::from_rotation_x(0.30)
                * Quat::from_rotation_z(lean),
            // Each beat lifts it.
            at - Vec3::Y * 0.045 * wings,
        );
        let size = [0.24, 0.29, 0.18, 0.27][self.kind];
        let wing = |side: f32| {
            body * Mat4::from_rotation_z(side * wings) * Mat4::from_scale(vec3(side, 1., 1.) * size)
        };
        [
            wing(1.),
            wing(-1.),
            body * Mat4::from_scale(Vec3::splat(size)),
        ]
    }
}

/// One side's wings, whose shape `wing.frag` cuts out, and the body.
pub fn shapes() -> [(Vec<f32>, Vec<u16>); 2] {
    let mut wing = Vec::new();
    for (x, z) in [(0., -1.), (1.1, -1.), (1.1, 1.), (0., 1.)] {
        wing.extend([x, 0., z, 0., 1., 0., x, -z]);
    }
    let (mut body, mut faces) = (Vec::new(), Vec::new());
    const ROUND: u16 = 8;
    const LONG: u16 = 10;
    for j in 0..=LONG {
        let along = j as f32 / LONG as f32;
        // A head, a stout breast and a thin tail.
        let thick = 0.062
            * (1. - (along * 2. - 1.).powi(8)).max(0.).sqrt()
            * (1. - 0.45 * smoothstep(0.4, 0.6, along) - 0.3 * smoothstep(0.24, 0.14, along));
        for i in 0..=ROUND {
            let (sin, cos) = (i as f32 / ROUND as f32 * TAU).sin_cos();
            let z = -0.42 + 0.95 * along;
            body.extend([cos * thick, sin * thick, z, cos, sin, 0., -1., along]);
            if i < ROUND && j < LONG {
                let k = j * (ROUND + 1) + i;
                let next = k + ROUND + 1;
                faces.extend([k, k + 1, next, k + 1, next + 1, next]);
            }
        }
    }
    [(wing, vec![0, 1, 2, 0, 2, 3]), (body, faces)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn butterflies_fly_when_it_is_warm() {
        let mut seen = [0; 12];
        for i in 0..12 * STAY as u64 * 6 {
            let now = 1_800_000_000. + i as f64;
            let Some(one) = Butterfly::at(now) else {
                continue;
            };
            seen[Year::at(now).stop as usize % 12] += 1;
            let at = one.parts(now)[2].w_axis;
            assert!((5. ..18.).contains(&-at.z));
            assert!(at.y > height(at.x, -at.z) + 0.5);
        }
        for (stop, seen) in seen.iter().enumerate() {
            assert_eq!(*seen > 0, (1..6).contains(&stop), "stop {stop}");
        }
    }
}
