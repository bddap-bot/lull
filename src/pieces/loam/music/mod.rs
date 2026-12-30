//! What is heard on the forest floor: a guitar, and the floor itself.
pub mod floor;
pub mod guitar;
pub mod player;
mod room;
mod tunes;

use crate::loam_state::STAY;
use crate::rest::rest;
use crate::synth::rounded;
use guitar::{Act, Setup};
use player::Tune;

/// Runs through eight points round the year, from the thaw on.
fn round_the_year(phase: f32, points: [f32; 8]) -> f32 {
    let at = phase.rem_euclid(1.) * 8.;
    let (i, t) = (at as usize % 8, at.fract());
    points[i] * (1. - t) + points[(i + 1) % 8] * t
}

/// A line of a tune, and all it takes to play it.
pub struct Take {
    /// Seconds of the epoch.
    pub begins: f64,
    pub lasting: f32,
    pub acts: Vec<Act>,
    pub setup: Setup,
    near: f32,
    loud: f32,
}

/// What is played while the year stands at a stop. The last line rings on over the jump.
pub fn takes(stop: u64) -> Vec<Take> {
    let tune = Tune::new(stop);
    let take = |line: player::Line| Take {
        begins: stop as f64 * STAY + line.at as f64,
        lasting: line.lasting,
        acts: line.acts,
        setup: tune.setup(),
        near: tune.manner.near,
        loud: tune.manner.loud,
    };
    tune.lines(STAY as f32).into_iter().map(take).collect()
}

/// The first line to begin after a second of the epoch.
pub fn next(after: f64) -> Take {
    let mut stop = (after / STAY) as u64;
    loop {
        if let Some(take) = takes(stop).into_iter().find(|take| take.begins > after) {
            return take;
        }
        stop += 1;
    }
}

impl Take {
    /// Plays it, near enough to a quiet microphone that a hard note leans on it.
    pub async fn frames(&self, rate: f32) -> Vec<[f32; 2]> {
        const CEILING: f32 = 0.55;
        /// What a line comes to on the whole. One that strays from it is brought most of the way back.
        /// A season that is played softly is softer still.
        const USUAL: f32 = 0.040;
        let usual = USUAL * (self.loud / 0.6).sqrt();
        let mut frames = guitar::play(&self.setup, &self.acts, self.lasting, rate).await;
        let count = frames.len();
        let end = 2.5 * rate;
        let mut power = 0.;
        for some in frames.chunks(8192) {
            power += some.iter().flatten().map(|x| x * x).sum::<f32>() / 2.;
            rest().await;
        }
        let comes_to = self.near * (power / count as f32).sqrt();
        let near = self.near * (usual / comes_to.max(1e-6)).powf(0.7).clamp(0.4, 2.5);
        for (i, frame) in frames.iter_mut().enumerate() {
            if i % 8192 == 0 {
                rest().await;
            }
            let left = ((count - 1 - i) as f32 / end).min(1.).powi(2);
            *frame = frame.map(|x| left * rounded(near * x, CEILING));
        }
        frames
    }
}

#[cfg(test)]
mod tests {
    use super::guitar::{play, Act, Deed, Pluck, Setup};
    use super::*;
    use std::future::Future;
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    const RATE: f32 = 16000.;
    const NOW: u64 = 12_000_000;

    fn made<T>(making: impl Future<Output = T>) -> T {
        let mut making = pin!(making);
        let mut context = Context::from_waker(Waker::noop());
        loop {
            if let Poll::Ready(made) = making.as_mut().poll(&mut context) {
                return made;
            }
        }
    }

    fn peak(frames: &[[f32; 2]]) -> f32 {
        assert!(frames.iter().flatten().all(|x| x.is_finite()));
        frames
            .iter()
            .flatten()
            .fold(0., |most, x| most.max(x.abs()))
    }

    #[test]
    fn a_plucked_string_is_in_tune_and_dies_away() {
        let setup = Setup {
            tuning: [40., 45., 50., 55., 59., 64.],
            capo: 0.,
            room: (0.8, 0.),
            bright: 0.5,
            seed: 1,
        };
        // What a finger did to the string is over when it has left.
        let finger: [(f32, Deed); 3] = [
            (0.05, Deed::Stop { fret: 4. }),
            (
                0.2,
                Deed::Shake {
                    cents: 30.,
                    pace: 5.,
                    after: 0.,
                },
            ),
            (
                0.6,
                Deed::Pull {
                    fret: 2.,
                    hard: 0.3,
                },
            ),
        ];
        for (string, note, rate, finger) in [
            (0, 40., RATE, &finger[..0]),
            (2, 50., RATE, &[]),
            (5, 64., RATE, &[]),
            (0, 40., 192_000., &[]),
            (2, 52., RATE, &finger),
        ] {
            let pluck = Pluck {
                hard: 0.6,
                place: 0.17,
                flesh: 0.5,
                node: 1,
                choked: 0.,
            };
            let mut acts = vec![(0.1, Deed::Pluck(pluck))];
            acts.extend(finger);
            acts.sort_by(|a, b| a.0.total_cmp(&b.0));
            let acts = acts.into_iter().map(|(at, deed)| Act { at, string, deed });
            let acts = acts.collect::<Vec<_>>();
            let frames = made(play(&setup, &acts, 4., rate));
            // The pitch turns against its own phase by as much as it is off.
            let pitch = 440. * f32::exp2((note - 69.) / 12.);
            let turned = |from: f32| {
                let (mut re, mut im) = (0_f64, 0_f64);
                let first = (from * rate) as usize;
                for (i, frame) in frames
                    .iter()
                    .enumerate()
                    .skip(first)
                    .take(rate as usize / 2)
                {
                    let turn = std::f64::consts::TAU * pitch as f64 * i as f64 / rate as f64;
                    let hann =
                        (std::f64::consts::PI * (i - first) as f64 / (rate as f64 / 2.)).sin();
                    re += frame[0] as f64 * turn.cos() * hann;
                    im += frame[0] as f64 * turn.sin() * hann;
                }
                im.atan2(re)
            };
            let slip = (turned(1.5) - turned(1.4) + 3. * std::f64::consts::PI)
                .rem_euclid(std::f64::consts::TAU)
                - std::f64::consts::PI;
            let cents = 1200. * (slip / std::f64::consts::TAU / 0.1 / pitch as f64);
            assert!(cents.abs() < 6., "string {string} at {rate}: {cents} cents");
            let second = rate as usize;
            let early = peak(&frames[second / 5..second * 2 / 5]);
            let late = peak(&frames[second * 18 / 5..]);
            assert!(late < 0.4 * early && early > 0.002, "{early} {late}");
        }
    }

    #[test]
    fn every_stop_of_a_year_is_played_through_and_rings_over_the_jump() {
        for stop in NOW..NOW + 36 {
            let lines = takes(stop);
            assert!(lines.len() >= 4, "{stop}: {}", lines.len());
            for pair in lines.windows(2) {
                let apart = (pair[1].begins - pair[0].begins) as f32;
                assert!(
                    apart > 5. && apart - pair[0].lasting < 9.,
                    "{stop}: {apart}"
                );
            }
            let last = lines.last().unwrap();
            let pluck = |act: &&Act| matches!(act.deed, Deed::Pluck(_));
            let struck = last.acts.iter().filter(pluck).map(|act| act.at);
            let jump = (stop + 1) as f64 * STAY;
            assert!(last.begins + (struck.fold(0., f32::max) as f64) < jump);
            assert!(last.begins + last.lasting as f64 > jump + 2.);
        }
    }

    #[test]
    fn everyone_hears_the_same_lines_in_order_and_none_twice() {
        let mut heard: Vec<Vec<(usize, i32)>> = vec![];
        let mut after = NOW as f64 * STAY;
        for take in (NOW..NOW + 24).flat_map(takes) {
            let same = next(after);
            assert!(same.begins == take.begins && same.acts == take.acts);
            after = same.begins;
            let stop = |act: &Act| match act.deed {
                Deed::Stop { fret } => Some((act.string, fret.round() as i32)),
                _ => None,
            };
            let notes = take.acts.iter().filter_map(stop).collect();
            assert!(!heard.contains(&notes), "{after}");
            heard.push(notes);
        }
    }

    #[test]
    fn a_line_of_each_season_is_plainly_heard_and_never_clips_or_clicks() {
        for season in 0..4 {
            let frames = made(takes(NOW + 3 * season)[1].frames(RATE));
            let ends = [frames[0], frames[frames.len() - 1]];
            assert!(peak(&ends) < 1e-4, "{ends:?}");
            let peak = peak(&frames);
            assert!((0.08..0.56).contains(&peak), "season {season}: {peak}");
            let power = frames.iter().flatten().map(|x| x * x).sum::<f32>();
            let level = 10. * (power / (2 * frames.len()) as f32).log10();
            assert!((-37. ..-20.).contains(&level), "season {season}: {level}");
        }
    }

    #[test]
    fn a_line_is_played_alike_on_every_device() {
        let take = &takes(NOW + 4)[1];
        // How loud each tenth of a second is, in decibels.
        let levels = |rate: f32| {
            let frames = made(take.frames(rate));
            let tenth = (rate / 10.) as usize;
            let power = |part: &[[f32; 2]]| {
                part.iter().flatten().map(|x| x * x).sum::<f32>() / part.len() as f32
            };
            let levels = frames.chunks(tenth).map(|part| power(part) + 1e-6);
            levels.map(|x| 10. * x.log10()).collect::<Vec<_>>()
        };
        let (slow, fast) = (levels(24000.), levels(96000.));
        let apart = slow.iter().zip(&fast).map(|(a, b)| (a - b).abs());
        let mean = apart.sum::<f32>() / slow.len() as f32;
        assert!(mean < 0.8, "{mean} dB apart");
    }

    #[test]
    fn a_string_rings_as_long_on_every_device() {
        let setup = Setup {
            tuning: [40., 45., 50., 55., 59., 64.],
            capo: 0.,
            room: (0.8, 0.),
            bright: 0.5,
            seed: 3,
        };
        for string in 0..4 {
            let level = |rate: f32| {
                let pluck = Pluck {
                    hard: 0.4,
                    place: 0.17,
                    flesh: 0.5,
                    node: 1,
                    choked: 0.,
                };
                let deed = Deed::Pluck(pluck);
                let act = Act {
                    at: 0.1,
                    string,
                    deed,
                };
                let frames = made(play(&setup, &[act], 2., rate));
                let late = &frames[(1.2 * rate) as usize..(1.8 * rate) as usize];
                let power = late.iter().flatten().map(|x| x * x).sum::<f32>();
                10. * (power / late.len() as f32).log10()
            };
            let apart = level(24000.) - level(96000.);
            assert!(apart.abs() < 0.8, "string {string}: {apart} dB");
        }
    }

    #[test]
    fn no_finger_rests_on_a_string_that_only_just_sounded() {
        for take in (NOW..NOW + 36).flat_map(takes) {
            for lift in (take.acts.iter()).filter(|act| matches!(act.deed, Deed::Lift { .. })) {
                let on = || take.acts.iter().filter(|act| act.string == lift.string);
                let fresh = on()
                    .filter_map(player::sounds)
                    .any(|(from, to)| (from..to + 0.2).contains(&lift.at));
                // Unless to strike it again.
                let again = on().any(|act| {
                    matches!(act.deed, Deed::Pluck(_)) && (0. ..0.2).contains(&(act.at - lift.at))
                });
                assert!(!fresh || again, "{} at {}", take.begins, lift.at);
            }
        }
    }

    #[test]
    fn a_squeaking_string_stays_sound_however_the_finger_drags() {
        for seed in 0..60 {
            let setup = Setup {
                tuning: [40., 45., 50., 55., 59., 64.],
                capo: 0.,
                room: (0.8, 0.2),
                bright: 0.5,
                seed,
            };
            let deed = Deed::Rub {
                from: 1.,
                to: 8.,
                over: 0.4,
                loud: 0.05,
            };
            let acts = [Act {
                at: 0.,
                string: 0,
                deed,
            }];
            assert!(peak(&made(play(&setup, &acts, 0.45, 48000.))) < 0.3);
        }
    }

    #[test]
    fn the_floor_goes_round_without_a_seam_and_stays_under_the_guitar() {
        use crate::voice::Voiced;
        for voice in floor::voices() {
            let frames = made(voice.frames(RATE));
            assert!(
                (0.002..0.5).contains(&peak(&frames)),
                "{voice:?} {}",
                peak(&frames)
            );
            let (first, last) = (frames[0], frames[frames.len() - 1]);
            for k in 0..2 {
                if voice.goes_round() {
                    let steps = frames
                        .windows(2)
                        .map(|pair| (pair[1][k] - pair[0][k]).powi(2));
                    let usual = (steps.sum::<f32>() / frames.len() as f32).sqrt();
                    assert!((first[k] - last[k]).abs() < 5. * usual, "{voice:?}");
                } else {
                    assert!(first[k].abs().max(last[k].abs()) < 0.003, "{voice:?}");
                }
            }
        }
    }
}
