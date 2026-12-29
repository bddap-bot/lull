//! What is heard on a hillside over the lake: wind in the open and in the trees, birds answered by
//! the hills, and a slow chord now and then.
use crate::rest::rest;
use crate::synth::{ears, ease, Band, Random};
use crate::voice::{Cue, Voiced};
use std::f32::consts::{PI, TAU};

type Frame = [f32; 2];

pub const SONGS: usize = 9;
pub const CHORDS: usize = 5;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Voice {
    /// Goes round without a seam, as does the next.
    Air,
    Trees,
    /// A thrush, each song with phrases of its own.
    Song(usize),
    Cuckoo,
    Chord(usize),
}

pub fn voices() -> impl Iterator<Item = Voice> {
    [Voice::Air, Voice::Trees, Voice::Cuckoo]
        .into_iter()
        .chain((0..CHORDS).map(Voice::Chord))
        .chain((0..SONGS).map(Voice::Song))
}

/// Open chords over a low root, each a step or a held note from the one before.
const HARMONY: [[i32; 4]; CHORDS] = [
    [38, 57, 62, 66], // D
    [43, 55, 62, 69], // G with its ninth
    [35, 57, 62, 66], // B minor
    [40, 55, 59, 66], // E minor with its ninth
    [45, 57, 61, 64], // A
];
const CHORD: f32 = 17.;

fn pitch(note: i32) -> f32 {
    440. * ((note - 69) as f32 / 12.).exp2()
}

/// A whistled note that may glide, and swells and dies without a click.
struct Note {
    at: f32,
    lasting: f32,
    from: f32,
    to: f32,
    loud: f32,
}

async fn whistled(notes: &[Note], lasting: f32, rate: f32) -> Vec<f32> {
    let mut heard = vec![0.; (lasting * rate) as usize];
    for note in notes {
        rest().await;
        let mut phase = 0_f32;
        let count = (note.lasting * rate) as usize;
        let begin = (note.at * rate) as usize;
        for (i, x) in heard.iter_mut().skip(begin).take(count).enumerate() {
            let t = i as f32 / count as f32;
            let tone = note.from + (note.to - note.from) * ease(t);
            phase = (phase + tone / rate).fract();
            let body = (PI * t.powf(0.6)).sin().powi(2);
            let turn = TAU * phase;
            *x += note.loud * body * (turn.sin() + 0.10 * (2. * turn).sin());
        }
    }
    heard
}

/// The sound from where it is made, and from the hills after.
async fn among_hills(
    dry: &[f32],
    aside: f32,
    wet: f32,
    rate: f32,
    random: &mut Random,
) -> Vec<Frame> {
    let sides = ears(aside);
    let mut frames: Vec<Frame> = dry.iter().map(|x| sides.map(|side| x * side)).collect();
    let mut dull = 0.;
    let away: Vec<f32> = dry
        .iter()
        .map(|x| {
            dull += (x - dull) * (TAU * 2300. / rate).min(1.);
            dull
        })
        .collect();
    for _ in 0..34 {
        rest().await;
        let late = random.range(0.09, 2.6);
        let loud = wet * (-late * 1.5).exp() * random.range(0.5, 1.);
        let sides = ears(random.range(-1., 1.));
        let begin = (late * rate) as usize;
        for (frame, x) in frames.iter_mut().skip(begin).zip(&away) {
            for k in 0..2 {
                frame[k] += x * loud * sides[k];
            }
        }
    }
    frames
}

impl Voiced for Voice {
    fn goes_round(self) -> bool {
        matches!(self, Voice::Air | Voice::Trees)
    }
    async fn sound(self, rate: u32) -> Vec<u8> {
        crate::wav(&self.frames(rate as f32).await, rate)
    }
}

impl Voice {
    async fn frames(self, rate: f32) -> Vec<Frame> {
        match self {
            Voice::Air | Voice::Trees => {
                let air = self == Voice::Air;
                let count = (if air { 23. } else { 19. } * rate) as usize;
                let over = (3. * rate) as usize;
                let mut random = Random::new(if air { 11 } else { 12 });
                let mut frames = vec![[0.; 2]; count + over];
                let mut rings = [[Band::default(); 2]; 2];
                for (i, frame) in frames.iter_mut().enumerate() {
                    if i % 4096 == 0 {
                        rest().await;
                    }
                    for (x, rings) in frame.iter_mut().zip(&mut rings) {
                        let noise = random.noise();
                        *x = if air {
                            let (low, _) = rings[0].through(noise, 150., 0.5, rate);
                            let (_, body) = rings[1].through(noise, 330., 0.45, rate);
                            0.9 * low + 0.22 * body
                        } else {
                            let (_, hush) = rings[0].through(noise, 900., 0.4, rate);
                            let (_, hiss) = rings[1].through(noise, 2600., 0.4, rate);
                            0.16 * hush + 0.07 * hiss
                        };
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
            Voice::Song(which) => {
                let mut random = Random::new(200 + which as u32);
                let mut notes = vec![];
                let mut at = 0.02;
                // A phrase or two of clear notes from one scale, each ending in a low flourish.
                for _ in 0..random.count(1, 2) {
                    let home = random.count(0, 4) as i32;
                    for step in 0..random.count(3, 5) {
                        let scale = [0, 2, 4, 7, 9, 12, 14];
                        let degree = (home + random.count(0, 3) as i32 + step as i32 % 2) as usize;
                        let tone = pitch(93 + scale[degree % scale.len()]);
                        let lasting = random.range(0.11, 0.30);
                        notes.push(Note {
                            at,
                            lasting,
                            from: tone * random.range(0.94, 1.03),
                            to: tone,
                            loud: random.range(0.10, 0.17),
                        });
                        at += lasting + random.range(0.03, 0.12);
                    }
                    let low = pitch(random.count(86, 91) as i32);
                    notes.push(Note {
                        at,
                        lasting: 0.24,
                        from: low * 1.12,
                        to: low * 0.94,
                        loud: 0.07,
                    });
                    at += random.range(0.9, 1.6);
                }
                let dry = whistled(&notes, at + 3.6, rate).await;
                let aside = random.range(-0.85, 0.85);
                faded(
                    among_hills(&dry, aside, 0.30, rate, &mut random).await,
                    rate,
                )
            }
            Voice::Cuckoo => {
                let mut random = Random::new(300);
                let notes: Vec<Note> = (0..4)
                    .flat_map(|call| {
                        let at = 0.05 + 1.28 * call as f32;
                        [(0., 0.20, 78), (0.42, 0.30, 74)].map(|(after, lasting, note)| Note {
                            at: at + after,
                            lasting,
                            from: pitch(note) * 1.012,
                            to: pitch(note),
                            loud: 0.12,
                        })
                    })
                    .collect();
                let dry = whistled(&notes, 9., rate).await;
                faded(
                    among_hills(&dry, -0.55, 0.55, rate, &mut random).await,
                    rate,
                )
            }
            Voice::Chord(which) => {
                let mut random = Random::new(400 + which as u32);
                let mut frames = vec![[0.; 2]; (CHORD * rate) as usize];
                for (voice, note) in HARMONY[which].into_iter().enumerate() {
                    let tone = pitch(note);
                    let loud = if voice == 0 { 0.10 } else { 0.055 };
                    let sides = ears((voice as f32 - 1.5) * 0.42);
                    // Two players to a part, never quite in tune.
                    for _ in 0..2 {
                        let enter = random.range(0., 1.6);
                        let tone = tone * (1. + random.range(-0.0014, 0.0014));
                        let turn = random.share();
                        for (i, frame) in frames.iter_mut().enumerate() {
                            if i % 4096 == 0 {
                                rest().await;
                            }
                            let now = i as f32 / rate;
                            let swell = ease((now - enter) / 5.) * ease((CHORD - 0.05 - now) / 7.);
                            if swell <= 0. {
                                continue;
                            }
                            let phase = TAU * (tone * now + turn).fract();
                            let x = phase.sin()
                                + 0.34 * swell * (2. * phase).sin()
                                + 0.13 * swell * swell * (3. * phase).sin();
                            for k in 0..2 {
                                frame[k] += x * swell * loud * sides[k];
                            }
                        }
                    }
                }
                frames
            }
        }
    }
}

/// Ends in silence.
fn faded(mut frames: Vec<Frame>, rate: f32) -> Vec<Frame> {
    let last = frames.len();
    let over = rate as usize;
    for (i, frame) in frames.iter_mut().enumerate().skip(last - over) {
        let left = ease((last - 1 - i) as f32 / over as f32);
        *frame = frame.map(|x| x * left);
    }
    frames
}

/// How loud a sound that goes round is, as hard as the wind blows.
pub fn loudness(voice: Voice, gust: f32) -> f32 {
    match voice {
        Voice::Air => 0.35 + 0.35 * gust,
        _ => 0.12 + 0.55 * gust * gust,
    }
}

/// Who calls when. Birds keep quieter the harder it blows.
pub struct Score {
    random: Random,
    song: f64,
    cuckoo: f64,
    chord: (f64, usize),
}
impl Score {
    pub fn new(seed: u32) -> Self {
        Self {
            random: Random::new(seed),
            song: 3.,
            cuckoo: 31.,
            chord: (1., 0),
        }
    }
    pub fn advance(&mut self, seconds: f64, gust: f32) -> Vec<Cue<Voice>> {
        let mut cues = vec![];
        let random = &mut self.random;
        if seconds >= self.song {
            self.song = seconds + (random.range(3.5, 15.) * (0.7 + 0.8 * gust)) as f64;
            cues.push(Cue {
                voice: Voice::Song(random.count(0, SONGS - 1)),
                volume: random.range(0.3, 1.0) * (1.15 - 0.6 * gust).clamp(0.3, 1.),
            });
        }
        if seconds >= self.cuckoo {
            self.cuckoo = seconds + random.range(55., 170.) as f64;
            cues.push(Cue {
                voice: Voice::Cuckoo,
                volume: random.range(0.2, 0.45),
            });
        }
        if seconds >= self.chord.0 {
            let (_, which) = self.chord;
            cues.push(Cue {
                voice: Voice::Chord(which),
                volume: 0.72,
            });
            self.chord = (
                seconds + random.range(13., 22.) as f64,
                (which + 1) % CHORDS,
            );
        }
        cues
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::Future;
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    const RATE: f32 = 22050.;
    fn made(voice: Voice) -> Vec<Frame> {
        let mut making = pin!(voice.frames(RATE));
        let mut context = Context::from_waker(Waker::noop());
        loop {
            if let Poll::Ready(frames) = making.as_mut().poll(&mut context) {
                return frames;
            }
        }
    }

    #[test]
    fn every_voice_has_headroom_and_no_click() {
        for voice in voices() {
            let frames = made(voice);
            let peak = frames
                .iter()
                .flatten()
                .fold(0_f32, |most, x| most.max(x.abs()));
            assert!((0.02..0.8).contains(&peak), "{voice:?} {peak}");
            let (first, last) = (frames[0], frames[frames.len() - 1]);
            for k in 0..2 {
                if voice.goes_round() {
                    let steps = frames
                        .windows(2)
                        .map(|pair| (pair[1][k] - pair[0][k]).powi(2));
                    let usual = (steps.sum::<f32>() / frames.len() as f32).sqrt();
                    assert!((first[k] - last[k]).abs() < 5. * usual, "{voice:?}");
                } else {
                    assert!(first[k].abs().max(last[k].abs()) < 0.002, "{voice:?}");
                }
            }
        }
    }

    #[test]
    fn an_hour_has_birds_and_chords_throughout_and_fewer_birds_in_wind() {
        let hour = |gust: f32| {
            let mut score = Score::new(1);
            let mut heard = [0; 3];
            let (mut quiet, mut last) = (0_f64, 0_f64);
            for i in 0..36000 {
                let t = i as f64 * 0.1;
                for cue in score.advance(t, gust) {
                    assert!(cue.volume > 0. && cue.volume <= 1.);
                    heard[match cue.voice {
                        Voice::Song(_) => {
                            (quiet, last) = (quiet.max(t - last), t);
                            0
                        }
                        Voice::Cuckoo => 1,
                        _ => 2,
                    }] += 1;
                }
            }
            assert!(quiet < 22.7, "{quiet}");
            heard
        };
        let [songs, cuckoos, chords] = hour(0.);
        assert!(songs > 400 && cuckoos > 18 && chords > 160);
        assert!(hour(1.)[0] * 3 < songs * 2);
    }
}
