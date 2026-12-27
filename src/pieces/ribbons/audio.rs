use std::f32::consts::{FRAC_PI_2, TAU};

use super::ribbons_orbits::{Moment, RADIUS};

pub const RATE: u32 = 22050;
const SECONDS: f32 = 5.;
/// Three five-note scales. Each differs from the next in one note, so harmony shifts under
/// the ribbons without a break.
const SCALES: [[i32; 11]; 3] = [
    [50, 52, 54, 57, 59, 62, 64, 66, 69, 71, 74],
    [50, 52, 55, 57, 59, 62, 64, 67, 69, 71, 74],
    [50, 52, 55, 57, 60, 62, 64, 67, 69, 72, 74],
];
const ROOTS: [i32; 3] = [38, 43, 36];
/// The scales over one round of the background's hues.
const ROUND: [usize; 4] = [0, 1, 2, 1];

/// A struck string to play now, and how loud from the left and from the right.
#[derive(Clone, Copy, Debug)]
pub struct Strike {
    /// In MIDI numbers.
    pub pitch: i32,
    pub left: f32,
    pub right: f32,
}

/// Every pitch the ribbons use, in MIDI numbers: the scales' notes, then the roots.
pub fn pitches() -> Vec<i32> {
    let mut all = SCALES.concat();
    all.sort();
    all.dedup();
    all.extend(ROOTS);
    all
}

/// The string a moment strikes while the background is at `ground` in its round of hues.
pub fn strike(moment: &Moment, ground: f64) -> Strike {
    let scale = ROUND[(ground * ROUND.len() as f64) as usize % ROUND.len()];
    match moment {
        Moment::Fold { pair, place, touch } => {
            // Up the scale with the hues, and part of the way down again.
            let top = SCALES[scale].len() - 1;
            let degree = top - top.abs_diff(*pair);
            let aside = (0.6 * place.x / RADIUS).clamp(-0.9, 0.9) as f32;
            let angle = (aside + 1.) * 0.5 * FRAC_PI_2;
            let loud = 0.15 + 0.19 * *touch as f32 - 0.008 * degree as f32;
            Strike {
                pitch: SCALES[scale][degree],
                left: loud * angle.cos(),
                right: loud * angle.sin(),
            }
        }
        Moment::Turn => Strike {
            pitch: ROOTS[scale],
            left: 0.14,
            right: 0.14,
        },
    }
}

/// A felt-damped string and the room it rings in, struck at the left. Swapping the
/// channels puts it at the right.
fn ring(pitch: i32) -> Vec<[f32; 2]> {
    let low = pitch < SCALES[0][0];
    let frequency = 440. * 2f32.powf((pitch - 69) as f32 / 12.);
    let rate = RATE as f32;
    let count = (SECONDS * rate) as usize;
    let octaves = (pitch - SCALES[0][0]) as f32 / 12.;
    let attack = if low { 0.03 } else { 0.007 + 0.006 * octaves };
    let lasting = 1.2 * (220. / frequency).powf(0.25);

    let mut dry = vec![0f32; count];
    for partial in 1..=7 {
        let k = partial as f32;
        // Stiffness spreads the upper partials.
        let tone = frequency * k * (1. + 0.0004 * k * k).sqrt();
        if tone > 0.4 * rate {
            break;
        }
        let softness = if low { 1.2 } else { 1.55 + 0.25 * octaves };
        let fade = (-1. / (rate * lasting / k.powf(0.9))).exp();
        // Two strings to a note, not quite in tune.
        for (detune, share) in [(1., 0.6), (1.0007, 0.4)] {
            let mut level = share / k.powf(softness);
            let (step_sin, step_cos) = (TAU * tone * detune / rate).sin_cos();
            let (mut sin, mut cos) = (0f32, 1f32);
            for sample in &mut dry {
                *sample += level * sin;
                (sin, cos) = (
                    sin * step_cos + cos * step_sin,
                    cos * step_cos - sin * step_sin,
                );
                level *= fade;
            }
        }
    }
    for (i, sample) in dry.iter_mut().enumerate().take((attack * rate) as usize) {
        *sample *= 0.5 - 0.5 * (std::f32::consts::PI * i as f32 / (attack * rate)).cos();
    }

    let mut lines = [887usize, 1103, 1327, 1613].map(|length| vec![0f32; length]);
    let mut damped = [0f32; 4];
    let across = 14;
    let end = 2.5 * rate;
    (0..count)
        .map(|i| {
            let mut out = [0f32; 4];
            for (out, line) in out.iter_mut().zip(&lines) {
                *out = line[i % line.len()];
            }
            let sum = out.iter().sum::<f32>() / 2.;
            for (j, line) in lines.iter_mut().enumerate() {
                damped[j] += 0.42 * (out[j] - sum - damped[j]);
                let at = i % line.len();
                line[at] = dry[i] * 0.25 + 0.9 * damped[j];
            }
            let far = if i >= across { dry[i - across] } else { 0. };
            let fade = 0.55 * ((count - i) as f32 / end).min(1.).powi(2);
            let direct = if low { 0.7 } else { 0.9 };
            [
                fade * (direct * dry[i] + 0.5 * (out[0] - out[2])),
                fade * ((1.1 - direct) * far + 0.5 * (out[1] - out[3])),
            ]
        })
        .collect()
}

/// A pitch struck at the left and at the right, as WAV files.
pub fn string(pitch: i32) -> [Vec<u8>; 2] {
    let left = ring(pitch);
    let right: Vec<[f32; 2]> = left.iter().map(|[l, r]| [*r, *l]).collect();
    [wav(&left), wav(&right)]
}

fn wav(frames: &[[f32; 2]]) -> Vec<u8> {
    let bytes = (frames.len() * 4) as u32;
    let mut wav = Vec::with_capacity(bytes as usize + 44);
    wav.extend(b"RIFF");
    wav.extend((bytes + 36).to_le_bytes());
    wav.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
    wav.extend(RATE.to_le_bytes());
    wav.extend((RATE * 4).to_le_bytes());
    wav.extend([4, 0, 16, 0]);
    wav.extend(b"data");
    wav.extend(bytes.to_le_bytes());
    for sample in frames.iter().flatten() {
        wav.extend(((sample.clamp(-1., 1.) * i16::MAX as f32) as i16).to_le_bytes());
    }
    wav
}

#[cfg(test)]
mod tests {
    use super::super::ribbons_orbits::Orbits;
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn neighboring_scales_differ_in_one_note() {
        for (at, scale) in ROUND.iter().enumerate() {
            let next = SCALES[ROUND[(at + 1) % ROUND.len()]];
            let class = |scale: [i32; 11]| {
                let mut notes = scale.map(|p| p % 12).to_vec();
                notes.sort();
                notes.dedup();
                notes
            };
            let (a, b) = (class(SCALES[*scale]), class(next));
            assert_eq!(a.iter().filter(|p| !b.contains(p)).count(), 1);
        }
    }

    #[test]
    fn a_string_starts_soft_and_ends_silent() {
        for pitch in pitches() {
            let ring = ring(pitch);
            let peak = |part: &[[f32; 2]]| part.iter().flatten().fold(0f32, |a, x| a.max(x.abs()));
            assert!(peak(&ring) < 1., "{pitch}: {}", peak(&ring));
            assert!(peak(&ring[..8]) < 0.02 && peak(&ring[ring.len() - 8..]) < 0.001);
        }
    }

    #[test]
    fn five_minutes_are_audible_quiet_and_balanced() {
        let mut orbits = Orbits::new(1);
        let all: HashMap<_, _> = pitches().into_iter().map(|p| (p, ring(p))).collect();
        let frames = RATE as usize / 60;
        let mut heard = vec![[0f32; 2]; 300 * 60 * frames + all[&ROOTS[0]].len()];
        for step in 0..300 * 60 {
            orbits.advance(1. / 60. + 1e-9);
            for moment in &orbits.moments {
                let Strike { pitch, left, right } = strike(moment, orbits.ground());
                for (out, [near, far]) in heard[step * frames..].iter_mut().zip(&all[&pitch]) {
                    out[0] += left * near + right * far;
                    out[1] += right * near + left * far;
                }
            }
        }
        let level = |side: usize| {
            let power = heard.iter().map(|f| f[side] * f[side]).sum::<f32>() / heard.len() as f32;
            10. * power.log10()
        };
        let peak = heard.iter().flatten().fold(0f32, |a, x| a.max(x.abs()));
        println!(
            "ribbons: RMS {:.1} {:.1} dBFS, peak {peak:.2}",
            level(0),
            level(1)
        );
        assert!((level(0) - level(1)).abs() < 3. && peak < 0.9);
        assert!((-32. ..-24.).contains(&level(0)));
    }
}
