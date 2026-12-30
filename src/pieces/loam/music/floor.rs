//! What is heard of the forest floor under the guitar: a creek a hand wide, air in the crowns, and
//! what drips, falls and calls.
use super::round_the_year;
use crate::loam_state::{chance, events, flow, gust, leaf_fall, snow, Event, Happening, Year};
use crate::rest::rest;
use crate::synth::{ears, ease, meet, Band, Random};
use crate::voice::{Cue, Voiced};
use std::f32::consts::TAU;

type Frame = [f32; 2];

pub const DRIPS: usize = 19;
pub const LEAVES: usize = 5;
pub const BIRDS: usize = 14;
/// The creek is two loops that drift against each other, so that it does not repeat.
const CREEKS: [f32; 2] = [29., 21.];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Voice {
    /// These go round without a seam.
    Creek(usize),
    /// The same water under ice.
    Under,
    Air,
    Crickets,
    /// Dry leaves that the wind stirs.
    Rustle,
    Drip(usize),
    Leaf(usize),
    /// One phrase of a bird some way off.
    Bird(usize),
}

pub fn voices() -> impl Iterator<Item = Voice> {
    use Voice::*;
    [Creek(0), Creek(1), Under, Air, Crickets, Rustle]
        .into_iter()
        .chain((0..DRIPS).map(Drip))
        .chain((0..LEAVES).map(Leaf))
        .chain((0..BIRDS).map(Bird))
}

impl Voiced for Voice {
    fn goes_round(self) -> bool {
        !matches!(self, Voice::Drip(_) | Voice::Leaf(_) | Voice::Bird(_))
    }
    async fn sound(self, rate: u32) -> Vec<u8> {
        crate::wav_slowly(&self.frames(rate as f32).await, rate).await
    }
}

/// A bubble closes and rings, a little higher as it nears the air.
fn bubble(frames: &mut [Frame], at: usize, pitch: f32, loud: f32, aside: f32, rate: f32) {
    let lasting = 5.5 / pitch.powf(0.85) + 0.002;
    let sides = ears(aside);
    let count = (5. * lasting * rate) as usize;
    let long = frames.len();
    let mut phase = 0.;
    let (mut rings, dies) = (loud, (-1. / (lasting * rate)).exp());
    for i in 0..count {
        let t = i as f32 / rate;
        phase += pitch * (1. + 0.1 * t / (5. * lasting)) / rate;
        let x = (TAU * phase).sin() * rings * (t * 900.).min(1.);
        rings *= dies;
        let frame = &mut frames[(at + i) % long];
        for k in 0..2 {
            frame[k] += x * sides[k];
        }
    }
}

impl Voice {
    pub async fn frames(self, rate: f32) -> Vec<Frame> {
        match self {
            Voice::Creek(_) | Voice::Under => {
                let under = self == Voice::Under;
                let which = if let Voice::Creek(which) = self {
                    which
                } else {
                    0
                };
                let seconds = if under { 19. } else { CREEKS[which] };
                let mut frames = vec![[0.; 2]; (seconds * rate) as usize];
                let mut random = Random::new(if under { 61 } else { 60 + 5 * which as u32 });
                // Each little fall has its own few pitches and comes in spells.
                let falls: Vec<[f32; 4]> = (0..if under { 5 } else { 11 })
                    .map(|_| {
                        [
                            if under {
                                random.range(230., 520.)
                            } else {
                                330. * random.range(0., 1.6).exp2()
                            },
                            random.range(-0.8, 0.8),
                            random.range(0., TAU),
                            random.count(2, 6) as f32,
                        ]
                    })
                    .collect();
                let mut at = 0.;
                while at < seconds {
                    rest().await;
                    at += random.range(0.2, 1.8) * if under { 0.050 } else { 0.0055 };
                    let [pitch, aside, turn, spells] = falls[random.count(0, falls.len() - 1)];
                    let spell = 0.5 + 0.5 * (TAU * spells * at / seconds + turn).sin();
                    // Many small ones, and none that stands out.
                    let loud = 0.010 * random.share().powi(2) * (0.4 + spell);
                    let pitch = pitch * random.range(-0.35, 0.5).exp2();
                    let begin = (at * rate) as usize % frames.len();
                    bubble(&mut frames, begin, pitch, loud, aside, rate);
                }
                if !under {
                    // Water over a lip of stone, too fine to tell one bubble from another.
                    for ear in 0..2 {
                        let mut band = Band::default();
                        let mut swell = 0.;
                        let long = frames.len();
                        // The filter first hears the end, so that the end runs into the beginning.
                        for i in 0..long + 8192 {
                            if i % 4096 == 0 {
                                rest().await;
                            }
                            let turn = TAU * (i % long) as f32 / long as f32;
                            if i % 64 == 0 {
                                let waver = (5. * turn + ear as f32).sin() + (13. * turn).sin();
                                swell = 0.0085 + 0.0016 * waver;
                            }
                            let noise =
                                crate::noise::hash((i % long) as i32, ear + 2 * which as i32) * 2.
                                    - 1.;
                            let (_, x) = band.through(noise, 1900., 0.5, rate);
                            if i >= 8192 {
                                frames[i % long][ear as usize] += swell * x;
                            }
                        }
                    }
                }
                frames
            }
            Voice::Air => {
                let count = (21. * rate) as usize;
                let over = (4. * rate) as usize;
                let mut random = Random::new(62);
                let mut frames = vec![[0.; 2]; count + over];
                let mut rings = [[Band::default(); 2]; 2];
                for (i, frame) in frames.iter_mut().enumerate() {
                    if i % 4096 == 0 {
                        rest().await;
                    }
                    for (x, rings) in frame.iter_mut().zip(&mut rings) {
                        let noise = random.noise();
                        let (_, low) = rings[0].through(noise, 210., 0.5, rate);
                        let (_, hush) = rings[1].through(noise, 620., 0.35, rate);
                        *x = 0.55 * low + 0.04 * hush;
                    }
                }
                meet(&mut frames, over);
                frames
            }
            Voice::Crickets => {
                let seconds = 23.;
                let mut frames = vec![[0.; 2]; (seconds * rate) as usize];
                let long = frames.len();
                let mut random = Random::new(63);
                for _ in 0..13 {
                    let pitch = random.range(4000., 5400.);
                    let sides =
                        ears(random.range(-1., 1.)).map(|side| side * random.range(0.002, 0.011));
                    let chirps = random.count(30, 53);
                    // Each sings for a while, and then listens.
                    let (first, sings) = (random.count(0, 52), random.range(0.3, 0.75));
                    let pulses = random.count(3, 5);
                    for chirp in 0..chirps {
                        rest().await;
                        let early = random.range(-0.09, 0.09);
                        if ((chirp + first) % chirps) as f32 > sings * chirps as f32 {
                            continue;
                        }
                        let begin = (chirp as f32 + 0.5 + early) / chirps as f32 * seconds;
                        for pulse in 0..pulses {
                            let at = ((begin + 0.034 * pulse as f32) * rate) as usize;
                            let count = (0.021 * rate) as usize;
                            for i in 0..count {
                                let swell = (std::f32::consts::PI * i as f32 / count as f32).sin();
                                let x = swell * swell * (TAU * pitch * i as f32 / rate).sin();
                                for (x_heard, side) in frames[(at + i) % long].iter_mut().zip(sides)
                                {
                                    *x_heard += x * side;
                                }
                            }
                        }
                    }
                }
                frames
            }
            Voice::Rustle => {
                let seconds = 17.;
                let mut frames = vec![[0.; 2]; (seconds * rate) as usize];
                let long = frames.len();
                let mut random = Random::new(64);
                let mut at = 0.;
                while at < seconds {
                    rest().await;
                    // They stir in little runs.
                    at += random.share().powi(4) * 0.22;
                    let lasting = random.range(0.004, 0.018);
                    let loud = 0.10 * random.share().powi(2);
                    let pitch = 1700. * random.range(0., 1.6).exp2();
                    let sides = ears(random.range(-1., 1.));
                    let mut band = Band::default();
                    let mut grit = random.fork();
                    for i in 0..(6. * lasting * rate) as usize {
                        let fades = (-(i as f32) / (lasting * rate)).exp();
                        let (_, x) = band.through(grit.noise() * fades, pitch, 0.7, rate);
                        let frame = &mut frames[((at * rate) as usize + i) % long];
                        for k in 0..2 {
                            frame[k] += loud * x * sides[k];
                        }
                    }
                }
                frames
            }
            Voice::Bird(which) => {
                let mut random = Random::new(110 + which as u32);
                let mut frames = vec![[0.; 2]; (2.7 * rate) as usize];
                let side = random.range(-0.9, 0.9);
                let middle = 1900. * random.range(0., 0.7).exp2();
                // The trunks give it back many times over.
                let mut echoes = vec![(0., 1., side)];
                for _ in 0..14 {
                    let late: f32 = random.range(0.02, 0.6);
                    let loud = random.range(0.15, 0.5) * (-late * 4.5).exp();
                    echoes.push((late, loud, random.range(-1., 1.)));
                }
                let mut at = 0.02;
                for _ in 0..random.count(2, 5) {
                    rest().await;
                    let lasting = random.range(0.07, 0.30);
                    let pitch = middle * random.range(-0.28, 0.28).exp2();
                    let slope = random.range(-0.20, 0.16);
                    let flutter = random.range(0., 0.03) * random.range(0., 1.).round();
                    let loud = random.range(0.03, 0.07);
                    let mut phase = 0.;
                    for i in 0..(lasting * rate) as usize {
                        let t = i as f32 / rate / lasting;
                        let shake = flutter * (TAU * 27. * t * lasting).sin();
                        phase += pitch * (slope * t + shake).exp2() / rate;
                        let x =
                            loud * (std::f32::consts::PI * t).sin().powi(2) * (TAU * phase).sin();
                        for (late, share, aside) in &echoes {
                            let sides = ears(*aside);
                            let frame = &mut frames[((at + late) * rate) as usize + i];
                            for k in 0..2 {
                                frame[k] += share * x * sides[k];
                            }
                        }
                    }
                    at += lasting + random.range(0.03, 0.14);
                }
                frames
            }
            Voice::Drip(which) => {
                let mut random = Random::new(70 + which as u32);
                let mut frames = vec![[0.; 2]; (0.7 * rate) as usize];
                let aside = random.range(-0.8, 0.8);
                let pitch = 420. * random.range(0., 1.9).exp2();
                let splash = random.range(1.5, 2.6);
                bubble(&mut frames, 0, pitch * splash, 0.05, aside, rate);
                let late = (random.range(0.012, 0.05) * rate) as usize;
                bubble(&mut frames, late, pitch, 0.16, aside, rate);
                frames
            }
            Voice::Leaf(which) => {
                // It touches down, tips over, and is still.
                let mut random = Random::new(90 + which as u32);
                let lasting = random.range(0.5, 1.1);
                let mut frames = vec![[0.; 2]; (lasting * rate) as usize];
                let sides = ears(random.range(-0.7, 0.7));
                let mut band = Band::default();
                let touches: Vec<(f32, f32)> = (0..random.count(3, 7))
                    .map(|_| (lasting * random.range(0.02, 0.8), random.range(0.2, 1.)))
                    .collect();
                for (i, frame) in frames.iter_mut().enumerate() {
                    if i % 4096 == 0 {
                        rest().await;
                    }
                    let t = i as f32 / rate;
                    let crackle: f32 = touches
                        .iter()
                        .filter(|(at, _)| t >= *at)
                        .map(|(at, loud)| {
                            loud * (-(t - at) * 24.).exp() * ((t - at) * 120.).min(1.)
                        })
                        .sum();
                    let grain = if random.share() < 0.3 {
                        random.noise()
                    } else {
                        0.
                    };
                    let (_, x) = band.through(grain * crackle, 2300., 0.9, rate);
                    let x = 0.3 * x * ease((lasting - t) / 0.05);
                    *frame = sides.map(|side| x * side);
                }
                frames
            }
        }
    }
}

/// How loud a sound that goes round is at a moment and a time of year.
pub fn loudness(voice: Voice, phase: f32, epoch: f64) -> f32 {
    match voice {
        Voice::Creek(which) => {
            let turn = epoch.rem_euclid(86400.) / [48., 67.5][which] * std::f64::consts::TAU;
            let drifts = 0.52 + 0.18 * turn.sin() as f32;
            drifts * (0.25 + 0.75 * flow(phase)) * (1. - 0.88 * snow(phase))
        }
        Voice::Under => 0.55 * snow(phase),
        Voice::Air => (0.04 + 0.05 * gust(epoch)) * (1. - 0.4 * snow(phase)),
        Voice::Crickets => {
            // They fall silent when the wind comes.
            let sing = round_the_year(phase, [0., 0., 0.9, 1., 0.12, 0., 0., 0.]);
            // Now and then they rest of themselves, too.
            let turn = epoch.rem_euclid(86400.) / 54. * std::f64::consts::TAU;
            let rests = (0.55 + 0.6 * turn.sin() as f32).clamp(0., 1.);
            0.27 * sing * rests * (1. - gust(epoch)).powi(2)
        }
        Voice::Rustle => 0.20 * leaf_fall(phase).sqrt() * (0.12 + 0.88 * gust(epoch)),
        _ => 0.,
    }
}

/// What is heard once between two moments, and when.
pub fn cues(from: f64, to: f64) -> Vec<(f64, Cue<Voice>)> {
    const EVERY: f64 = 7.;
    let falls = events(from, to);
    let falls = falls
        .iter()
        .filter_map(|event| Some((event.at, cue(event)?)));
    let slots = (from / EVERY) as u64..=(to / EVERY) as u64;
    let calls = slots.filter_map(|slot| {
        let own = |which: u64| chance(slot, 60 + which);
        let at = (slot as f64 + own(0) as f64) * EVERY;
        let sings = round_the_year(Year::at(at).phase, [0.62, 0.70, 0., 0., 0., 0., 0., 0.]);
        let cue = Cue {
            voice: Voice::Bird((own(1) * BIRDS as f32) as usize),
            volume: 0.06 + 0.16 * own(2).powi(2),
        };
        (own(3) < sings && (from..to).contains(&at)).then_some((at, cue))
    });
    falls.chain(calls).collect()
}

/// What is heard of a drop, or of a leaf.
fn cue(event: &Event) -> Option<Cue<Voice>> {
    let own = event.at.rem_euclid(1.) as f32;
    let near = 1. - 0.7 * event.away;
    let which = |count: usize| (own * 1000.) as usize % count;
    match event.what {
        Happening::Drip => Some(Cue {
            voice: Voice::Drip(which(DRIPS)),
            volume: 0.13 * near * (0.2 + 0.8 * own),
        }),
        Happening::LeafLands { afloat: false } => Some(Cue {
            voice: Voice::Leaf(which(LEAVES)),
            volume: 0.09 * near * (0.3 + 0.7 * own),
        }),
        _ => None,
    }
}
