//! What is heard of the forest floor under the guitar: a creek a hand wide, air in the crowns, and
//! what drips and falls.
use crate::loam_state::{flow, gust, snow, Event, Happening};
use crate::rest::rest;
use crate::synth::{ears, ease, meet, Band, Random};
use crate::voice::{Cue, Voiced};
use std::f32::consts::TAU;

type Frame = [f32; 2];

pub const DRIPS: usize = 7;
pub const LEAVES: usize = 5;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Voice {
    /// These three go round without a seam.
    Creek,
    /// The same water under ice.
    Under,
    Air,
    Drip(usize),
    Leaf(usize),
}

pub fn voices() -> impl Iterator<Item = Voice> {
    [Voice::Creek, Voice::Under, Voice::Air]
        .into_iter()
        .chain((0..DRIPS).map(Voice::Drip))
        .chain((0..LEAVES).map(Voice::Leaf))
}

impl Voiced for Voice {
    fn goes_round(self) -> bool {
        matches!(self, Voice::Creek | Voice::Under | Voice::Air)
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
    for i in 0..count {
        let t = i as f32 / rate;
        phase += pitch * (1. + 0.3 * t / (5. * lasting)) / rate;
        let x = (TAU * phase).sin() * (-t / lasting).exp() * (t * 900.).min(1.) * loud;
        let frame = &mut frames[(at + i) % long];
        for k in 0..2 {
            frame[k] += x * sides[k];
        }
    }
}

impl Voice {
    pub async fn frames(self, rate: f32) -> Vec<Frame> {
        match self {
            Voice::Creek | Voice::Under => {
                let under = self == Voice::Under;
                let seconds = if under { 29. } else { 37. };
                let mut frames = vec![[0.; 2]; (seconds * rate) as usize];
                let mut random = Random::new(if under { 61 } else { 60 });
                // Each little fall has its own few pitches and comes in spells.
                let falls: Vec<[f32; 4]> = (0..if under { 5 } else { 11 })
                    .map(|_| {
                        [
                            if under {
                                random.range(230., 520.)
                            } else {
                                560. * random.range(0., 1.9).exp2()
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
                    at += random.range(0.2, 1.8) * if under { 0.050 } else { 0.0085 };
                    let [pitch, aside, turn, spells] = falls[random.count(0, falls.len() - 1)];
                    let spell = 0.5 + 0.5 * (TAU * spells * at / seconds + turn).sin();
                    let loud = 0.045 * random.share().powi(4) * (0.15 + spell);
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
                                swell = 0.0052 + 0.0011 * waver;
                            }
                            let noise = crate::noise::hash((i % long) as i32, ear) * 2. - 1.;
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
                let count = (31. * rate) as usize;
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
                        *x = 0.55 * low + 0.07 * hush;
                    }
                }
                meet(&mut frames, over);
                frames
            }
            Voice::Drip(which) => {
                let mut random = Random::new(70 + which as u32);
                let mut frames = vec![[0.; 2]; (0.7 * rate) as usize];
                let aside = random.range(-0.8, 0.8);
                let pitch = 700. * random.range(0., 1.6).exp2();
                bubble(&mut frames, 0, pitch * 1.9, 0.05, aside, rate);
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
                            loud * (-(t - at) * 60.).exp() * ((t - at) * 900.).min(1.)
                        })
                        .sum();
                    let grain = if random.share() < 0.06 {
                        random.noise()
                    } else {
                        0.
                    };
                    let (_, x) = band.through(grain * crackle, 3100., 0.7, rate);
                    let x = 0.5 * x * ease((lasting - t) / 0.05);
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
        Voice::Creek => (0.25 + 0.75 * flow(phase)) * (1. - 0.88 * snow(phase)),
        Voice::Under => 0.35 * snow(phase),
        Voice::Air => 0.10 + 0.16 * gust(epoch),
        _ => 0.,
    }
}

/// What is heard of a drop, or of a leaf.
pub fn cue(event: &Event) -> Option<Cue<Voice>> {
    let own = event.at.rem_euclid(1.) as f32;
    let near = 1. - 0.7 * event.away;
    let which = |count: usize| (own * 1000.) as usize % count;
    match event.what {
        Happening::Drip => Some(Cue {
            voice: Voice::Drip(which(DRIPS)),
            volume: 0.22 * near * (0.2 + 0.8 * own),
        }),
        Happening::LeafLands { afloat: false } => Some(Cue {
            voice: Voice::Leaf(which(LEAVES)),
            volume: 0.45 * near * (0.3 + 0.7 * own),
        }),
        _ => None,
    }
}
