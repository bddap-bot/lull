//! What is heard afloat in the hollow world: the fire's roar, its cracks and their echo from the
//! ground overhead, water under the boat, and a slow chord for each sixth of a turn.
use crate::ember_state::{angular_speed, blaze, FIRE, RADIUS};
use crate::rest::rest;
use crate::synth::{ears, ease, Band, Random};
use std::f32::consts::{PI, TAU};

type Frame = [f32; 2];
const SOUND: f32 = 340.;

/// Seconds by which a crack is heard after its sparks leap.
pub fn delay() -> f64 {
    (FIRE[0].hypot(FIRE[1]) / SOUND) as f64
}
/// Seconds by which the ground overhead throws it back.
pub fn return_delay() -> f64 {
    let up = 2. * RADIUS;
    let half = FIRE[0].hypot(FIRE[1]) / 2.;
    (2. * up.hypot(half) / SOUND) as f64
}

/// Leaves quiet as it is and holds a snap under a ceiling.
fn rounded(x: f32) -> f32 {
    const CEILING: f32 = 0.6;
    CEILING * (x / CEILING).tanh()
}

pub const LOOP: f32 = 17.;
pub const CHORDS: usize = 6;
pub const CRACKS: usize = 9;
pub const LAPS: usize = 6;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Voice {
    /// Goes round without a seam.
    Roar,
    /// Goes round too: the small dry ticking of twigs.
    Sizzle,
    Crack(usize),
    /// The same crack, from two kilometres overhead.
    Echo(usize),
    Lap(usize),
    /// Bowed strings, one chord to each of the six windows' panes.
    Chord(usize),
}

impl Voice {
    pub fn goes_round(self) -> bool {
        matches!(self, Voice::Roar | Voice::Sizzle)
    }
}

pub fn voices() -> impl Iterator<Item = Voice> {
    [Voice::Roar, Voice::Sizzle]
        .into_iter()
        .chain((0..LAPS).map(Voice::Lap))
        .chain((0..CRACKS).flat_map(|i| [Voice::Crack(i), Voice::Echo(i)]))
        .chain((0..CHORDS).map(Voice::Chord))
}

/// Of each chord: a low root, then three voices that move by a step or stay.
const HARMONY: [[i32; 4]; CHORDS] = [
    [38, 57, 65, 69], // D minor
    [34, 58, 65, 70], // B flat
    [41, 57, 65, 72], // F
    [36, 60, 64, 72], // C
    [43, 58, 62, 70], // G minor
    [33, 57, 64, 69], // A, open
];
/// Seconds a chord sounds, longer than the sixth of a turn, so that it overlaps the next.
pub const CHORD: f32 = 15.;

impl Voice {
    /// Makes it as a WAV file, resting often.
    pub async fn sound(self, rate: u32) -> Vec<u8> {
        crate::wav(&self.frames(rate as f32).await, rate)
    }

    async fn frames(self, rate: f32) -> Vec<Frame> {
        match self {
            Voice::Roar | Voice::Sizzle => {
                let count = (LOOP * rate) as usize;
                let over = (2. * rate) as usize;
                let mut random = Random::new(if self == Voice::Roar { 3 } else { 5 });
                let mut frames = vec![[0.; 2]; count + over];
                let mut rings = [[Band::default(); 3]; 2];
                let (mut ticks, mut tick) = ([Band::default(); 2], [0_f32; 2]);
                for (i, frame) in frames.iter_mut().enumerate() {
                    if i % 4096 == 0 {
                        rest().await;
                    }
                    for (k, x) in frame.iter_mut().enumerate() {
                        let noise = random.range(-1., 1.);
                        if self == Voice::Roar {
                            let (low, _) = rings[k][0].through(noise, 74., 0.7, rate);
                            let (_, body) = rings[k][1].through(noise, 210., 0.6, rate);
                            let (_, air) = rings[k][2].through(noise, 760., 0.5, rate);
                            *x = 1.5 * low + 0.36 * body + 0.05 * air;
                            *x *= if k == 0 { 1.24 } else { 0.84 };
                        } else {
                            if random.share() < 23. / rate {
                                tick[k] = random.range(0.2, 1.).powi(3);
                            }
                            tick[k] *= 1. - 900. / rate;
                            let (_, dry) = ticks[k].through(noise * tick[k], 2900., 0.9, rate);
                            *x = rounded(dry * if k == 0 { 1.9 } else { 1.2 });
                        }
                    }
                }
                // The end runs on into the beginning.
                for i in 0..over {
                    let share = (i as f32 / over as f32 * PI / 2.).sin_cos();
                    for k in 0..2 {
                        frames[i][k] = frames[i][k] * share.0 + frames[count + i][k] * share.1;
                    }
                }
                frames.truncate(count);
                frames
            }
            Voice::Crack(which) | Voice::Echo(which) => {
                let far = matches!(self, Voice::Echo(_));
                let mut random = Random::new(100 + which as u32);
                let lasting = 0.35 + 0.1 * which as f32;
                let tail = if far { 3.6 } else { 0.5 };
                let mut frames = vec![[0.; 2]; ((lasting + tail) * rate) as usize];
                let snaps = 3 + which * 2;
                for snap in 0..snaps {
                    rest().await;
                    let at = if snap == 0 {
                        0.012
                    } else {
                        0.012 + lasting * random.share().powf(1.6)
                    };
                    let loud = if snap == 0 {
                        1.
                    } else {
                        random.range(0.08, 0.5)
                    };
                    let pitch = random.range(700., 2600.);
                    let sides = ears(random.range(-0.62, -0.16));
                    let mut ring = Band::default();
                    let first = (at * rate) as usize;
                    for (i, frame) in frames
                        .iter_mut()
                        .skip(first)
                        .take((0.09 * rate) as usize)
                        .enumerate()
                    {
                        let t = i as f32 / rate;
                        let burst = random.range(-1., 1.) * (-t * 420.).exp()
                            + 0.25 * (-t * 90.).exp() * (TAU * 170. * t).sin();
                        let (low, about) = ring.through(burst, pitch, 2.2, rate);
                        let end = 1. - t / 0.09;
                        for k in 0..2 {
                            frame[k] += (1.6 * about + 1.4 * low) * loud * sides[k] * end;
                        }
                    }
                }
                for x in frames.iter_mut().flatten() {
                    *x = rounded(*x);
                }
                if far {
                    // The curve of the ground gathers it again from everywhere at nearly one time.
                    let dry = frames.clone();
                    let mut dark = [[Band::default(); 2]; 2];
                    let mut held = [0_f32; 2];
                    let mut taps = vec![];
                    for i in 0..26 {
                        let spread = (i as f32 / 26.).powi(2) * 2.6 + 0.06 * random.share();
                        taps.push((
                            (spread * rate) as usize,
                            random.range(-1., 1.) * (-spread * 1.3).exp(),
                        ));
                    }
                    let length = frames.len();
                    for i in 0..length {
                        if i % 1024 == 0 {
                            rest().await;
                        }
                        let fade = (((length - i) as f32 / rate) / 0.6).min(1.);
                        for k in 0..2 {
                            let sum: f32 = taps
                                .iter()
                                .enumerate()
                                .filter(|(n, (late, _))| (n % 3 != k + 1) && i >= *late)
                                .map(|(_, (late, share))| dry[i - late][k] * share)
                                .sum();
                            let (low, _) = dark[k][0].through(sum, 900., 0.7, rate);
                            let (low, _) = dark[k][1].through(low, 1300., 0.7, rate);
                            held[k] += (low - held[k]) * 0.5;
                            frames[i][k] = held[k] * 0.55 * fade;
                        }
                    }
                }
                frames
            }
            Voice::Lap(which) => {
                let mut random = Random::new(40 + which as u32);
                let lasting = 2.8 + 0.4 * which as f32;
                let sides = ears(random.range(-0.4, 0.5));
                let mut frames = vec![[0.; 2]; (lasting * rate) as usize];
                let mut rings = [Band::default(); 2];
                for (i, frame) in frames.iter_mut().enumerate() {
                    if i % 4096 == 0 {
                        rest().await;
                    }
                    let t = i as f32 / rate / lasting;
                    let shape = (PI * t.powf(0.55)).sin().powi(3);
                    let noise = random.range(-1., 1.);
                    let (low, _) = rings[0].through(noise, 360. + 420. * shape, 0.8, rate);
                    let (_, lisp) = rings[1].through(noise, 1500. + 500. * shape, 1.2, rate);
                    let x = (0.44 * low + 0.15 * lisp * shape) * shape;
                    *frame = sides.map(|side| x * side);
                }
                // Hollow drops under the planks.
                for _ in 0..2 + which % 3 {
                    let at = random.range(0.15, 0.7) * lasting;
                    let pitch = random.range(210., 430.);
                    for (i, frame) in frames
                        .iter_mut()
                        .skip((at * rate) as usize)
                        .take((0.16 * rate) as usize)
                        .enumerate()
                    {
                        let t = i as f32 / rate;
                        let drop = (TAU * pitch * (t + 1.8 * t * t)).sin()
                            * (-t * 34.).exp()
                            * (t * 160.).min(1.)
                            * (1. - t / 0.16);
                        for k in 0..2 {
                            frame[k] += 0.075 * drop * sides[k];
                        }
                    }
                }
                frames
            }
            Voice::Chord(which) => {
                let mut frames = vec![[0.; 2]; (CHORD * rate) as usize];
                for (voice, note) in HARMONY[which].into_iter().enumerate() {
                    let mut random = Random::new((which * 8 + voice) as u32 + 900);
                    let pitch = 440. * 2_f32.powf((note as f32 - 69.) / 12.);
                    // Two players to a part, a little apart in pitch and place.
                    for player in 0..2 {
                        let sides = ears(-0.5 + 0.33 * voice as f32 + 0.22 * player as f32);
                        let tuned = pitch * (1. + random.range(-0.0016, 0.0016));
                        let [enter, vibrato, turn] = [
                            random.range(0., 1.1),
                            random.range(4.3, 5.4),
                            random.range(0., TAU),
                        ];
                        let loud = if voice == 0 { 0.070 } else { 0.043 };
                        let mut phase = random.share();
                        let mut held = [0_f32; 2];
                        for (i, frame) in frames.iter_mut().enumerate() {
                            if i % 2048 == 0 {
                                rest().await;
                            }
                            let t = i as f32 / rate - enter;
                            let left = CHORD - 0.02 - i as f32 / rate;
                            if t < 0. || left < 0. {
                                continue;
                            }
                            let swell = ease(t / 4.6) * ease(left / 5.8);
                            let shake = 1.
                                + 0.0022 * ease((t - 1.5) / 3.) * (TAU * vibrato * t + turn).sin();
                            let step = tuned * shake / rate;
                            phase = (phase + step).fract();
                            // A bowed string slips once a cycle; rounding the slip keeps it from
                            // folding back over the highest pitch.
                            let mut saw = 2. * phase - 1.;
                            if phase < step {
                                let u = phase / step;
                                saw -= 2. * u - u * u - 1.;
                            } else if phase > 1. - step {
                                let u = (phase - 1.) / step;
                                saw -= u * u + 2. * u + 1.;
                            }
                            // More bow, more edge.
                            let open =
                                (TAU * (240. + pitch * 1.3 + 520. * swell * swell) / rate).min(0.9);
                            held[0] += (saw - held[0]) * open;
                            held[1] += (held[0] - held[1]) * open;
                            for k in 0..2 {
                                frame[k] += held[1] * swell * loud * sides[k];
                            }
                        }
                    }
                }
                frames
            }
        }
    }
}

/// Something heard now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    pub voice: Voice,
    pub volume: f32,
}

/// What happens when: cracks leap from the fire at random, oftener the harder it burns.
pub struct Score {
    random: Random,
    crack: f64,
    lap: f64,
    chord: Option<i64>,
    /// Cracks on their way here.
    coming: Vec<(f64, Cue)>,
}
impl Score {
    pub fn new(seed: u32) -> Self {
        Self {
            random: Random::new(seed),
            crack: 1.5,
            lap: 0.8,
            chord: None,
            coming: vec![],
        }
    }
    /// How hard the fire cracked, if it did, and what reaches the boat now.
    pub fn advance(&mut self, seconds: f64, blaze: f32) -> (Option<f32>, Vec<Cue>) {
        let (mut leap, mut cues) = (None, vec![]);
        if seconds >= self.crack {
            let wait = self.random.range(0.25, 1.).powi(2) * 6.5 / blaze;
            self.crack = seconds + wait as f64;
            let which = (self.random.share() * CRACKS as f32) as usize;
            let volume = self.random.range(0.25, 1.) * (0.4 + 0.07 * which as f32);
            leap = Some(volume);
            self.coming.push((
                seconds + delay(),
                Cue {
                    voice: Voice::Crack(which),
                    volume,
                },
            ));
            if volume > 0.45 {
                let volume = volume * 0.8;
                self.coming.push((
                    seconds + return_delay(),
                    Cue {
                        voice: Voice::Echo(which),
                        volume,
                    },
                ));
            }
        }
        if seconds >= self.lap {
            self.lap = seconds + self.random.range(4., 13.) as f64;
            let which = (self.random.share() * LAPS as f32) as usize;
            let volume = self.random.range(0.25, 0.6);
            cues.push(Cue {
                voice: Voice::Lap(which),
                volume,
            });
        }
        let pane = (seconds * angular_speed() / (std::f64::consts::TAU / CHORDS as f64)) as i64;
        if self.chord != Some(pane) {
            self.chord = Some(pane);
            let voice = Voice::Chord(pane.rem_euclid(CHORDS as i64) as usize);
            cues.push(Cue {
                voice,
                volume: 0.95,
            });
        }
        self.coming.retain(|(when, cue)| {
            let now = seconds >= *when;
            if now {
                cues.push(*cue);
            }
            !now
        });
        (leap, cues)
    }
}

/// The roar's own slow swell, about 1. The beats of the blaze please the eye and tire the ear.
fn breath(seconds: f64) -> f32 {
    let beat = |period: f64, phase: f64| (seconds * TAU as f64 / period + phase).sin();
    let early = |period: f64| 1.6 * beat(period, 0.);
    (1. + 0.16 * beat(23.7, 0.4 + early(97.)) + 0.13 * beat(38.3, 2.1 + early(61.7))) as f32
}

/// How loud a sound that goes round is at a moment.
pub fn loudness(voice: Voice, seconds: f64) -> f32 {
    let seconds = seconds - delay();
    match voice {
        Voice::Roar => 0.25 * breath(seconds),
        _ => 0.86 * blaze(seconds),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::Future;
    use std::pin::pin;
    use std::task::{Context, Waker};

    const RATE: f32 = 11025.;
    fn made(voice: Voice) -> Vec<Frame> {
        let mut making = pin!(voice.frames(RATE));
        let mut context = Context::from_waker(Waker::noop());
        loop {
            if let std::task::Poll::Ready(frames) = making.as_mut().poll(&mut context) {
                return frames;
            }
        }
    }

    #[test]
    fn every_voice_has_headroom_and_starts_and_ends_in_silence_unless_it_goes_round() {
        for voice in voices() {
            let frames = made(voice);
            let peak = frames
                .iter()
                .flatten()
                .fold(0_f32, |most, x| most.max(x.abs()));
            assert!((0.01..0.8).contains(&peak), "{voice:?} {peak}");
            let ends = [frames[0], frames[frames.len() - 1]];
            if voice.goes_round() {
                for k in 0..2 {
                    let step = |pair: &[Frame]| (pair[1][k] - pair[0][k]).powi(2);
                    let usual =
                        (frames.windows(2).map(step).sum::<f32>() / frames.len() as f32).sqrt();
                    let jump = (ends[0][k] - ends[1][k]).abs();
                    assert!(jump < 5. * usual, "{voice:?} {jump} {usual}");
                }
            } else {
                assert!(
                    ends.iter().flatten().all(|x| x.abs() < 0.004),
                    "{voice:?} {ends:?}"
                );
            }
        }
    }
    #[test]
    fn the_roar_swells_slowly_and_to_no_beat() {
        let loud: Vec<f32> = (0..36000)
            .map(|i| loudness(Voice::Roar, i as f64 * 0.1))
            .collect();
        let crests: Vec<usize> = (1..loud.len() - 1)
            .filter(|&i| loud[i - 1] < loud[i] && loud[i] >= loud[i + 1])
            .collect();
        let mut gaps: Vec<f32> = crests
            .windows(2)
            .map(|pair| (pair[1] - pair[0]) as f32 * 0.1)
            .collect();
        gaps.sort_by(f32::total_cmp);
        let of_ten = |tenth: usize| gaps[gaps.len() * tenth / 10];
        let [short, usual, long] = [1, 5, 9].map(of_ten);
        assert!(
            short > 12. && usual > 18. && long > 1.6 * short,
            "{short} {usual} {long}"
        );
    }
    #[test]
    fn the_roar_itself_does_not_flap() {
        let roar = made(Voice::Roar);
        let loud: Vec<f32> = roar
            .as_chunks::<{ RATE as usize / 10 }>()
            .0
            .iter()
            .map(|part| part.iter().map(|x| x[0] * x[0]).sum::<f32>().sqrt())
            .collect();
        let mean = loud.iter().sum::<f32>() / loud.len() as f32;
        let spread = loud.iter().map(|x| (x / mean - 1.).powi(2)).sum::<f32>();
        let spread = (spread / loud.len() as f32).sqrt();
        assert!(spread < 0.25, "{spread}");
    }
    #[test]
    fn a_crack_is_seen_then_heard_then_comes_back_from_overhead() {
        assert!((delay() - 1.634).abs() < 0.01, "{}", delay());
        assert!((return_delay() - 11.88).abs() < 0.02, "{}", return_delay());
        let mut score = Score::new(1);
        let (mut leaps, mut cracks, mut echoes, mut chords) = (vec![], vec![], 0, 0);
        for i in 0..36000 {
            let t = i as f64 * 0.1;
            let (leap, cues) = score.advance(t, 1.);
            leaps.extend(leap.map(|_| t));
            for cue in cues {
                assert!(cue.volume > 0. && cue.volume <= 1.);
                match cue.voice {
                    Voice::Crack(_) => cracks.push(t),
                    Voice::Echo(_) => echoes += 1,
                    Voice::Chord(_) => chords += 1,
                    _ => {}
                }
            }
        }
        assert!(leaps.len() > 700 && echoes > 60 && echoes < cracks.len());
        assert_eq!(chords, 341);
        for (leap, crack) in leaps.iter().zip(&cracks) {
            assert!((crack - leap - delay()).abs() < 0.11);
        }
    }
}
