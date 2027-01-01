//! Across the lake, with a slow air for divided strings.
use crate::ember_state::{FIRE, RADIUS};
use crate::rest::rest;
use crate::synth::{ears, ease, meet, rounded, Band, Random};
use crate::voice::{Cue, Voiced};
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

/// What a snap is held under.
const CEILING: f32 = 0.6;

pub const LOOP: f32 = 17.;

pub const CRACKS: usize = 9;
pub const LAPS: usize = 6;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Voice {
    /// Goes round without a seam.
    Roar,
    /// Goes round too: a soft rustle behind the flame.
    Sizzle,
    Crack(usize),
    /// The same crack, from two kilometres overhead.
    Echo(usize),
    Lap(usize),
    Bow(u8),
    Solo(u8),
}

pub fn voices() -> impl Iterator<Item = Voice> {
    [Voice::Roar, Voice::Sizzle]
        .into_iter()
        .chain(HELD.iter().copied().map(Voice::Bow))
        .chain(LINE.iter().copied().map(Voice::Solo))
        .chain((0..LAPS).map(Voice::Lap))
        .chain((0..CRACKS).flat_map(|i| [Voice::Crack(i), Voice::Echo(i)]))
}

/// Seconds to the next bass entry, three sustained parts, and a cantilena.
/// A zero leaves that place in the line unplayed.
struct Bar(u8, [u8; 3], [u8; 3]);

const BARS: &[Bar] = &[
    // D minor. F–E–D falls twice, the second time into the relative major.
    Bar(11, [38, 57, 65], [77, 76, 74]),
    Bar(10, [36, 57, 64], [72, 0, 69]),
    Bar(12, [34, 57, 62], [65, 64, 62]),
    Bar(10, [33, 55, 60], [0, 64, 67]),
    Bar(17, [41, 57, 60], [69, 0, 0]),
    // A rising answer in the tenor. The bass slips back under it.
    Bar(10, [43, 58, 62], [55, 57, 58]),
    Bar(9, [41, 58, 62], [0, 60, 62]),
    Bar(12, [40, 55, 62], [64, 65, 67]),
    Bar(11, [33, 55, 61], [70, 69, 67]),
    Bar(10, [38, 57, 65], [65, 64, 62]),
    Bar(16, [36, 57, 64], [0, 0, 0]),
    // Turn towards B flat through F7. Hold the ninth across the change.
    Bar(11, [41, 57, 63], [72, 0, 69]),
    Bar(12, [34, 53, 62], [72, 70, 69]),
    Bar(9, [38, 58, 65], [0, 67, 65]),
    Bar(10, [43, 58, 62], [62, 64, 65]),
    Bar(10, [36, 55, 64], [67, 0, 70]),
    Bar(11, [41, 57, 65], [69, 72, 76]),
    Bar(18, [34, 57, 62], [77, 76, 74]),
    // Thin to two parts. The cell is stretched across three bass notes.
    Bar(10, [43, 58, 0], [65, 0, 0]),
    Bar(12, [40, 55, 0], [0, 64, 0]),
    Bar(10, [33, 55, 0], [0, 0, 62]),
    Bar(15, [33, 55, 61], [0, 0, 0]),
    // Deceptive return. Recover the opening register over a D pedal.
    Bar(12, [34, 53, 62], [62, 65, 69]),
    Bar(10, [36, 55, 64], [67, 69, 72]),
    Bar(11, [38, 57, 65], [74, 0, 72]),
    Bar(10, [38, 58, 65], [70, 69, 67]),
    Bar(12, [38, 58, 62], [0, 67, 70]),
    Bar(10, [33, 57, 64], [74, 73, 69]),
    Bar(13, [38, 57, 65], [65, 64, 62]),
    Bar(19, [38, 57, 0], [0, 0, 0]),
];

const HELD: &[u8] = &[
    38, 57, 65, 36, 64, 34, 62, 33, 55, 60, 41, 43, 58, 40, 61, 63, 53,
];
const LINE: &[u8] = &[
    77, 76, 74, 72, 69, 65, 64, 62, 67, 55, 57, 58, 60, 70, 73, 61,
];

struct Music {
    bar: usize,
    next: f64,
}

impl Music {
    fn advance(&mut self, seconds: f64, coming: &mut Vec<(f64, Cue<Voice>)>) {
        if seconds < self.next {
            return;
        }
        let Bar(length, mut parts, mut line) = BARS[self.bar % BARS.len()];
        let verse = self.bar / BARS.len();
        // Pass the tune down an octave on later statements, then answer
        // in the opposite direction. Let the inner player sit out some returns.
        let mut shape = Random::new(self.bar as u32 ^ 0x8af3);
        if verse > 0 {
            if parts[2] != 0 && shape.share() < 0.28 {
                parts[1] = 0;
            }
            if (verse + self.bar / 3) % 3 == 1 && line.iter().all(|&n| n == 0 || n >= 67) {
                for note in &mut line {
                    *note = note.saturating_sub(12);
                }
            }
            if (verse + self.bar / 2) % 3 == 2 {
                line.reverse();
            }
        }
        let arc = shape.range(0.80, 0.99);
        for (i, note) in parts.into_iter().enumerate() {
            if note != 0 {
                coming.push((
                    self.next + i as f64 * 0.37,
                    Cue {
                        voice: Voice::Bow(note),
                        volume: arc,
                    },
                ));
            }
        }
        let stretch = shape.range(0.27, 0.36) * length.min(12) as f32;
        for (i, note) in line.into_iter().enumerate() {
            if note != 0 {
                let offset = shape.range(0.85, 1.55) + i as f32 * stretch;
                coming.push((
                    self.next + offset as f64,
                    Cue {
                        voice: Voice::Solo(note),
                        volume: arc * [1., 0.73, 0.86][i],
                    },
                ));
            }
        }
        self.next += length as f64
            + if verse == 0 {
                0.
            } else {
                shape.range(-0.55, 1.25) as f64
            };
        self.bar += 1;
    }
}

impl Voiced for Voice {
    fn goes_round(self) -> bool {
        matches!(self, Voice::Roar | Voice::Sizzle)
    }
    async fn sound(self, rate: u32) -> Vec<u8> {
        crate::wav(&self.frames(rate as f32).await, rate)
    }
}

impl Voice {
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
                            if random.share() < 1.4 / rate {
                                tick[k] = random.range(0.2, 1.).powi(3);
                            }
                            tick[k] *= 1. - 100. / rate;
                            let (_, dry) = ticks[k].through(noise * tick[k], 740., 0.65, rate);
                            let (soft, _) = rings[k][0].through(dry, 1100., 0.7, rate);
                            *x = soft * if k == 0 { 1.15 } else { 0.9 };
                        }
                    }
                }
                meet(&mut frames, over);
                frames
            }
            Voice::Crack(which) | Voice::Echo(which) => {
                let far = matches!(self, Voice::Echo(_));
                let mut random = Random::new(100 + which as u32);
                let lasting = 0.35 + 0.1 * which as f32;
                let tail = if far { 3.6 } else { 0.5 };
                let mut frames = vec![[0.; 2]; ((lasting + tail) * rate) as usize];
                let snaps = 1 + which / 3;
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
                    let pitch = random.range(370., 830.);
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
                        let burst = random.range(-1., 1.) * ease(t / 0.006) * (-t * 95.).exp()
                            + 0.25 * (-t * 90.).exp() * (TAU * 170. * t).sin();
                        let (low, about) = ring.through(burst, pitch, 0.85, rate);
                        let end = 1. - t / 0.09;
                        for k in 0..2 {
                            frame[k] += (1.6 * about + 1.4 * low) * loud * sides[k] * end;
                        }
                    }
                }
                // Roll off the leading edge and fold in a close reflection off the lake.
                let mut air = [Band::default(); 2];
                let lag = (rate * 0.001) as usize;
                for i in 0..frames.len() {
                    for k in 0..2 {
                        let (soft, _) = air[k].through(frames[i][k], 980., 0.65, rate);
                        let reflection = if i >= lag { frames[i - lag][k] } else { 0. };
                        frames[i][k] = rounded(soft + 0.32 * reflection, CEILING);
                    }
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
            Voice::Bow(note) | Voice::Solo(note) => {
                let solo = matches!(self, Voice::Solo(_));
                let length = if solo { 6.2 } else { 14. };
                let mut frames = vec![[0.; 2]; (length * rate) as usize];
                let mut random = Random::new(note as u32 + if solo { 600 } else { 900 });
                let pitch = 440. * 2_f32.powf((note as f32 - 69.) / 12.);
                // Two players to a part, a little apart in pitch and place.
                for player in 0..2 {
                    let place = if solo {
                        0.32
                    } else if note < 50 {
                        -0.46
                    } else {
                        -0.1
                    };
                    let sides = ears(place + 0.24 * player as f32);
                    let tuned = pitch * (1. + random.range(-0.0016, 0.0016));
                    let [enter, vibrato, turn] = [
                        random.range(0., 0.28),
                        random.range(4.3, 5.4),
                        random.range(0., TAU),
                    ];
                    let loud = if solo {
                        0.047
                    } else if note < 50 {
                        0.076
                    } else {
                        0.050
                    };
                    let mut phase = random.share();
                    let mut held = [0_f32; 2];
                    for (i, frame) in frames.iter_mut().enumerate() {
                        if i % 2048 == 0 {
                            rest().await;
                        }
                        let t = i as f32 / rate - enter;
                        let left = length - 0.02 - i as f32 / rate;
                        if t < 0. || left < 0. {
                            continue;
                        }
                        let swell = if solo {
                            ease(t / 1.65) * ease(left / 4.4)
                        } else {
                            ease(t / 3.8) * ease(left / 5.6)
                        };
                        let shake =
                            1. + 0.0022 * ease((t - 1.5) / 3.) * (TAU * vibrato * t + turn).sin();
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
                frames
            }
        }
    }
}

/// What happens when: cracks leap from the fire at random, oftener the harder it burns.
pub struct Score {
    random: Random,
    crack: f64,
    lap: f64,
    music: Music,
    /// Delayed cracks and staggered string entrances.
    coming: Vec<(f64, Cue<Voice>)>,
}
impl Score {
    pub fn new(seed: u32) -> Self {
        Self {
            random: Random::new(seed),
            crack: 1.5,
            lap: 0.8,
            music: Music { bar: 0, next: 0. },
            coming: vec![],
        }
    }
    /// How hard the fire cracked, if it did, and what reaches the boat now.
    pub fn advance(&mut self, seconds: f64, blaze: f32) -> (Option<f32>, Vec<Cue<Voice>>) {
        let (mut leap, mut cues) = (None, vec![]);
        if seconds >= self.crack {
            let wait = self.random.range(0.25, 1.).powi(2) * 6.5 / blaze;
            self.crack = seconds + wait as f64;
            let which = (self.random.share() * CRACKS as f32) as usize;
            let volume = self.random.range(0.25, 1.) * (0.4 + 0.07 * which as f32);
            leap = Some(volume);
            // Keep the sparks and random stream intact. Only strong reports carry.
            if volume > 0.43 {
                self.coming.push((
                    seconds + delay(),
                    Cue {
                        voice: Voice::Crack(which),
                        volume: volume * 0.29,
                    },
                ));
            }
            if volume > 0.61 {
                let volume = volume * 0.094;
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
            let volume = self.random.range(0.18, 0.43);
            cues.push(Cue {
                voice: Voice::Lap(which),
                volume,
            });
        }
        self.music.advance(seconds, &mut self.coming);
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
        Voice::Roar => 0.19 * breath(seconds),
        _ => 0.24 * breath(seconds),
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
        let (mut leaps, mut cracks, mut echoes) = (vec![], vec![], 0);
        for i in 0..36000 {
            let t = i as f64 * 0.1;
            let (leap, cues) = score.advance(t, 1.);
            leaps.extend(leap.filter(|&v| v > 0.43).map(|_| t));
            for cue in cues {
                assert!(cue.volume > 0. && cue.volume <= 1.);
                match cue.voice {
                    Voice::Crack(_) => cracks.push(t),
                    Voice::Echo(_) => echoes += 1,

                    _ => {}
                }
            }
        }
        assert!((250..600).contains(&leaps.len()) && echoes > 60 && echoes < cracks.len());
        assert!(leaps.len().abs_diff(cracks.len()) <= 5);
        for (leap, crack) in leaps.iter().zip(&cracks) {
            assert!((crack - leap - delay()).abs() < 0.11);
        }
    }

    #[test]
    fn the_air_varies_and_stays_on_time_for_hours() {
        let mut music = Music { bar: 0, next: 0. };
        let mut coming = vec![];
        let mut phrases = std::collections::HashSet::new();
        let mut line = vec![];
        for tick in 0..6 * 3600 * 60 {
            let t = tick as f64 / 60.;
            music.advance(t, &mut coming);
            assert!(music.next > t && music.next <= t + 21.);
            coming.retain(|(at, cue)| {
                if *at > t {
                    return true;
                }
                assert!(t - at < 0.017 && voices().any(|v| v == cue.voice));
                if t < 1800. {
                    line.push((tick, cue.voice));
                    if line.len() >= 12 {
                        let passage: Vec<_> = line[line.len() - 12..]
                            .iter()
                            .map(|(when, v)| (tick - when, *v))
                            .collect();
                        assert!(phrases.insert(passage));
                    }
                }
                false
            });
        }
        assert!(phrases.len() > 700);
    }
}
