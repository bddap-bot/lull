//! What is heard in the yard itself: grass, the field beyond it, and cotton that fills and falls.
use crate::rest::rest;
use crate::synth::{ears, ease, meet, rounded, Band, Random};
use crate::voice::{Cue, Voiced};
use crate::washday_state::{Air, Passage, FAR, NEAR};
use std::f32::consts::{PI, TAU};

pub const FLAPS: usize = 5;
pub const CREAKS: usize = 3;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Voice {
    /// These go round without a seam.
    Field,
    Grass,
    Cotton,
    /// A sheet fills, or falls and gives up its air.
    Flap(usize),
    /// The line takes the weight.
    Creak(usize),
}

pub fn voices() -> impl Iterator<Item = Voice> {
    [Voice::Field, Voice::Grass, Voice::Cotton]
        .into_iter()
        .chain((0..FLAPS).map(Voice::Flap))
        .chain((0..CREAKS).map(Voice::Creak))
}

/// The yard makes room for the one note that is carried.
fn hushed(air: &Air) -> f32 {
    1. - 0.70 * air.over
}

/// How loud what goes round is in this wind.
pub fn loudness(voice: Voice, air: &Air) -> f32 {
    let force = |after: f64| (air.blows(after) / 4.5).min(1.3);
    hushed(air)
        * match voice {
            Voice::Field => 0.14 + 0.55 * force(FAR * 1.7).powf(1.4),
            Voice::Grass => 0.010 + 0.25 * force(-0.4).powf(1.3) + 0.25 * force(FAR).powf(1.5),
            Voice::Cotton => 0.01 + 0.37 * force(NEAR).powf(1.6) + 0.18 * force(FAR).powf(1.6),
            _ => 1.,
        }
}

/// What is struck between two seconds of the epoch.
pub fn cues(from: f64, to: f64) -> Vec<Cue<Voice>> {
    let mut heard = vec![];
    // A passage's last gust is over before the next begins.
    for gust in Passage::at(to).gusts() {
        let mut random = Random::new((gust.at * 8.) as u64 as u32);
        let mut strike = |at: f64, voice: Voice, volume: f32| {
            if from < at && at <= to {
                let volume = volume * hushed(&Air::at(at));
                heard.push(Cue { voice, volume });
            }
        };
        let hard = (gust.hard / 4.3).powf(1.2);
        for (after, lasts, near) in [(NEAR, gust.near, 1.), (FAR, gust.far, 0.45)] {
            let (fills, falls) = (random.range(0.9, 1.4), random.range(1.2, 1.9));
            let which = random.count(0, FLAPS - 1);
            let creak = random.count(0, CREAKS - 1);
            let creaks = gust.hard > 2.2 && random.share() < 0.4;
            let soft = random.range(0.55, 1.1);
            if lasts > 0. {
                let at = gust.at + after;
                strike(
                    at + fills as f64,
                    Voice::Flap(which),
                    0.28 * hard * near * soft,
                );
                let falls = (lasts + falls) as f64;
                strike(
                    at + falls,
                    Voice::Flap((which + 2) % FLAPS),
                    0.18 * hard * near * soft,
                );
                if creaks {
                    strike(
                        at + falls + 0.5,
                        Voice::Creak(creak),
                        0.26 * hard * near * soft,
                    );
                }
            }
        }
    }
    heard
}

impl Voiced for Voice {
    fn goes_round(self) -> bool {
        matches!(self, Voice::Field | Voice::Grass | Voice::Cotton)
    }
    async fn sound(self, rate: u32) -> Vec<u8> {
        crate::wav_slowly(&self.frames(rate as f32).await, rate).await
    }
}

/// Wanders between 0 and 1, never in step with anything.
struct Wander {
    now: f32,
    towards: f32,
    left: f32,
}
impl Wander {
    fn new() -> Self {
        Self {
            now: 0.5,
            towards: 0.5,
            left: 0.,
        }
    }
    fn next(&mut self, every: f32, random: &mut Random, rate: f32) -> f32 {
        self.left -= 1. / rate;
        if self.left <= 0. {
            self.left = every * random.range(0.4, 1.7);
            self.towards = random.share();
        }
        self.now += (self.towards - self.now) * 3. / (every * rate);
        self.now
    }
}

impl Voice {
    pub async fn frames(self, rate: f32) -> Vec<[f32; 2]> {
        let grain = (rate / 48000.).sqrt();
        match self {
            Voice::Field | Voice::Grass | Voice::Cotton => {
                let (lasting, seed) = match self {
                    Voice::Field => (29., 11),
                    Voice::Grass => (23., 12),
                    _ => (17., 13),
                };
                let over = (2. * rate) as usize;
                let mut frames = vec![[0.; 2]; (lasting * rate) as usize + over];
                for ear in 0..2 {
                    let mut random = Random::new(seed * 10 + ear as u32);
                    let mut steer = random.fork();
                    let mut bands = [Band::default(); 3];
                    let mut wanders = [Wander::new(), Wander::new(), Wander::new()];
                    let mut smooth = 0.;
                    for (i, frame) in frames.iter_mut().enumerate() {
                        if i % 4096 == 0 {
                            rest().await;
                        }
                        let noise = grain * random.noise();
                        let mut wander = |k: usize, every| wanders[k].next(every, &mut steer, rate);
                        frame[ear] = match self {
                            Voice::Field => {
                                let (a, b) = (wander(0, 2.6), wander(1, 1.7));
                                let (low, _) = bands[0].through(noise, 210. + 170. * a, 0.7, rate);
                                let (_, about) =
                                    bands[1].through(noise, 520. + 260. * b, 0.7, rate);
                                0.42 * low + 0.13 * about * (0.4 + b)
                            }
                            Voice::Grass => {
                                // Blades brush each other here and there, and not all at once.
                                let (a, b, c) = (wander(0, 0.9), wander(1, 0.23), wander(2, 0.07));
                                let (_, dry) =
                                    bands[0].through(noise, 2700. + 1300. * a, 0.8, rate);
                                let (_, soft) =
                                    bands[1].through(noise, 1250. + 500. * b, 0.7, rate);
                                let (_, tips) = bands[2].through(noise, 6400., 1.1, rate);
                                0.085 * dry * (0.35 + b * b + 0.6 * c * c)
                                    + 0.085 * soft * (0.5 + a)
                                    + 0.032 * tips * c * c
                            }
                            _ => {
                                let (a, b) = (wander(0, 0.5), wander(1, 0.13));
                                let ripple = (a * (0.35 + b)).powi(2);
                                smooth += (ripple - smooth) * 40. / rate;
                                let (_, body) = bands[0].through(noise, 330. + 260. * a, 0.8, rate);
                                let (_, rub) = bands[1].through(noise, 980. + 500. * b, 0.8, rate);
                                let (_, thread) = bands[2].through(noise, 2600., 0.7, rate);
                                smooth * (0.55 * body + 0.34 * rub + 0.10 * thread)
                            }
                        };
                    }
                }
                meet(&mut frames, over);
                frames
            }
            Voice::Flap(which) => {
                let mut random = Random::new(300 + which as u32);
                let lasting = random.range(0.9, 1.4);
                let mut frames = vec![[0.; 2]; (lasting * rate) as usize];
                let [left, right] = ears(random.range(-0.45, 0.1));
                let mut bands = [Band::default(); 3];
                // Two or three folds take the air one after another.
                let folds: Vec<(f32, f32, f32)> = (0..random.count(2, 4))
                    .map(|i| {
                        (
                            0.14 + 0.16 * i as f32 * random.range(0.6, 1.5),
                            random.range(0.4, 1.) / (1. + i as f32 * 0.6),
                            random.range(0.05, 0.13),
                        )
                    })
                    .collect();
                let deep = random.range(64., 92.);
                let count = frames.len();
                let mut phase = 0.;
                for (i, frame) in frames.iter_mut().enumerate() {
                    if i % 4096 == 0 {
                        rest().await;
                    }
                    let t = i as f32 / rate;
                    let shape: f32 = folds
                        .iter()
                        .map(|(at, loud, wide)| {
                            let x = (t - at) / wide;
                            if x < -1. {
                                0.
                            } else {
                                loud * ease((x + 1.) * 0.9) * (-(x.max(0.)) * 1.5).exp()
                            }
                        })
                        .sum();
                    let noise = grain * random.noise();
                    let (low, _) = bands[0].through(noise, 260. + 260. * shape, 0.8, rate);
                    let (_, about) = bands[1].through(noise, 720. + 600. * shape, 0.8, rate);
                    let (_, thread) = bands[2].through(noise, 2300., 0.7, rate);
                    phase = (phase + deep * (0.8 + 0.3 * shape) / rate).fract();
                    let thump = 0.10 * (TAU * phase).sin() * shape;
                    let end = ((count - i) as f32 / rate / 0.25).min(1.);
                    let x = end
                        * (shape * (0.50 * low + 0.24 * about)
                            + shape * shape * 0.05 * thread
                            + thump);
                    *frame = [x * left, x * right].map(|x| rounded(x, 0.6));
                }
                frames
            }
            Voice::Creak(which) => {
                let mut random = Random::new(500 + which as u32);
                let lasting = random.range(0.35, 0.6);
                let mut frames = vec![[0.; 2]; ((lasting + 0.3) * rate) as usize];
                let [left, right] = ears(random.range(-0.3, 0.4));
                // Rope over wood sticks and slips, faster and then slower.
                let mut post = [(410., 9.), (890., 12.), (1630., 10.)].map(|(pitch, sharp)| {
                    let mut band = Band::default();
                    band.tune(pitch * random.range(0.9, 1.1), sharp, rate);
                    band
                });
                let (slow, fast) = (random.range(38., 52.), random.range(70., 110.));
                let (mut phase, mut catch) = (0_f32, 1.);
                for (i, frame) in frames.iter_mut().enumerate() {
                    if i % 4096 == 0 {
                        rest().await;
                    }
                    let along = (i as f32 / rate / lasting).min(1.);
                    let swell = (PI * along).sin().max(0.);
                    phase += (slow + (fast - slow) * swell) / rate;
                    let mut slip = 0.;
                    if phase >= 1. {
                        phase -= 1.;
                        catch = random.range(0.3, 1.);
                        slip = catch * swell * rate / 48000.;
                    }
                    let noise = 0.02 * grain * random.noise() * swell * catch;
                    let x: f32 = post
                        .iter_mut()
                        .zip([4.5, 3.5, 1.7])
                        .map(|(band, loud)| loud * band.pass(slip + noise).1)
                        .sum();
                    *frame = [x * left, x * right];
                }
                frames
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rest::at_once;
    use crate::washday_state::PASSAGE;

    #[test]
    fn what_goes_round_has_no_seam_and_what_is_struck_ends_in_silence() {
        for voice in voices() {
            let frames = at_once(voice.frames(16000.));
            let peak = frames
                .iter()
                .flatten()
                .fold(0_f32, |most, x| most.max(x.abs()));
            assert!((0.01..0.7).contains(&peak), "{voice:?}: {peak}");
            let (first, last) = (frames[0], frames[frames.len() - 1]);
            for ear in 0..2 {
                if voice.goes_round() {
                    let steps = frames
                        .windows(2)
                        .map(|pair| (pair[1][ear] - pair[0][ear]).powi(2));
                    let usual = (steps.sum::<f32>() / frames.len() as f32).sqrt();
                    assert!((first[ear] - last[ear]).abs() < 5. * usual, "{voice:?}");
                } else {
                    assert!(first[ear].abs().max(last[ear].abs()) < 0.003, "{voice:?}");
                }
            }
        }
    }

    #[test]
    fn every_flap_is_heard_once_whatever_the_frames() {
        let passage = Passage::of(3_000_000);
        let (from, until) = (passage.begins(), passage.begins() + PASSAGE - 0.01);
        let whole = cues(from, until).len();
        for rate in [7., 60., 144.] {
            let frames = ((until - from) * rate) as usize;
            let at = |i: usize| {
                if i == frames {
                    until
                } else {
                    from + i as f64 / rate
                }
            };
            let parts: usize = (0..frames).map(|i| cues(at(i), at(i + 1)).len()).sum();
            assert_eq!(parts, whole);
        }
        assert!(whole > 20);
    }
}
