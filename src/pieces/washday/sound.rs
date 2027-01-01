//! Plays what is heard in the yard, each thing at its own second of the epoch.
use super::super::soundscape::Soundscape;
use crate::audio::{
    load_sound_from_bytes, play_sound, set_sound_volume, stop_sound, PlaySoundParams,
};
use crate::slowly::slowly;
use lull::washday_music::{next, Take};
use lull::washday_state::Air;
use lull::washday_yard::{cues, loudness, voices, Voice};
use macroquad::experimental::coroutines::{start_coroutine, stop_coroutine, Coroutine};
use std::sync::{Arc, Mutex};

/// Seconds a take needs to come in when it is already under way, and how much of it is worth that.
const ENTERS: f64 = 1.5;
const WORTH: f64 = 5.;
/// Seconds by which one may come late.
const LATE: f64 = 0.25;
/// More seconds than a take lasts.
const LONGEST: f64 = 50.;
/// How many are kept ready ahead.
const AHEAD: usize = 2;

struct Part {
    begins: f64,
    starts: f64,
    ends: f64,
    sound: crate::audio::Sound,
    /// The epoch less the sound clock when it was played.
    apart: f64,
    volume: f32,
    leaves: bool,
}

pub struct Sound {
    rate: u32,
    yard: Soundscape<Voice>,
    making: Option<Coroutine>,
    made: Arc<Mutex<Vec<Part>>>,
    playing: Vec<Part>,
    /// When the last take that was taken up begins.
    after: f64,
    seen: f64,
}

impl Sound {
    pub fn new(rate: u32) -> Self {
        Self {
            rate,
            yard: Soundscape::new(rate, voices()),
            making: None,
            made: Arc::default(),
            playing: vec![],
            after: 0.,
            seen: 0.,
        }
    }

    /// Once a frame, with the seconds of the epoch and those the last frame took.
    pub fn frame(&mut self, epoch: f64, air: &Air, dt: f32, heard: bool) {
        if !heard {
            return;
        }
        let apart = epoch - crate::sound_clock();
        let mut slipped = (epoch - self.seen).abs() > 1.;
        self.playing.retain_mut(|part| {
            // The clock was set, or the device stood still.
            let slips = (part.apart - apart).abs() > 0.4;
            slipped |= slips && !part.leaves;
            part.leaves |= slips;
            if part.leaves {
                part.volume -= dt.clamp(0., 0.05) / 0.3;
                set_sound_volume(&part.sound, part.volume.max(0.));
                return part.volume > 0.;
            }
            part.ends > epoch
        });
        if slipped {
            self.unmake();
        }
        let struck = cues(self.seen.clamp(epoch - 0.25, epoch), epoch);
        self.yard.play(dt, |voice| loudness(voice, air), struck);
        self.seen = epoch;

        let mut made = self.made.lock().unwrap();
        while let Some(due) = made.iter().position(|part| part.starts <= epoch) {
            let mut part = made.remove(due);
            // Out of step with the gust it is worth nothing.
            if epoch - part.starts > LATE {
                continue;
            }
            let (looped, volume) = (false, part.volume);
            play_sound(&part.sound, PlaySoundParams { looped, volume });
            part.apart = apart;
            self.playing.push(part);
        }
        let wanting = made.len() < AHEAD;
        drop(made);
        if wanting && self.making.as_ref().is_none_or(|making| making.is_done()) {
            self.make_next(epoch);
        }
    }

    pub fn hush(&mut self) {
        self.yard.hush();
        for part in self.playing.drain(..) {
            stop_sound(&part.sound);
        }
        self.unmake();
    }

    /// Forgets what is not yet played, and goes on from what is.
    fn unmake(&mut self) {
        if let Some(making) = self.making.take().filter(|making| !making.is_done()) {
            stop_coroutine(making);
        }
        self.made.lock().unwrap().clear();
        let stay = self.playing.iter().filter(|part| !part.leaves);
        self.after = stay.map(|part| part.begins).fold(0., f64::max);
    }

    /// Starts on the first take that is still worth hearing, a little of it a frame.
    fn make_next(&mut self, epoch: f64) {
        self.after = self.after.max(epoch - LONGEST);
        let take = loop {
            let take = next(self.after);
            self.after = take.begins;
            if take.begins + take.lasting as f64 > epoch + WORTH {
                break take;
            }
        };
        let (rate, made) = (self.rate, self.made.clone());
        self.making = Some(start_coroutine(async move {
            if let Some(part) = ready(take, rate).await {
                made.lock().unwrap().push(part);
            }
        }));
    }
}

/// Makes a take. If it has begun meanwhile, what has gone by is left out.
async fn ready(take: Take, rate: u32) -> Option<Part> {
    let began = crate::wall_time();
    let mut frames = slowly(0.18, take.frames(rate as f32)).await;
    let mut starts = take.begins;
    // To write it down and load it takes a share of what it took to make.
    let now = crate::wall_time();
    let now = now + 0.25 + 0.6 * (now - began).clamp(0., 10.);
    if now > starts {
        let gone = ((now - starts) * rate as f64) as usize;
        frames.drain(..gone.min(frames.len()));
        starts = now;
        let enters = (ENTERS * rate as f64) as usize;
        for (i, frame) in frames.iter_mut().take(enters).enumerate() {
            let share = (i as f32 / enters as f32).powi(2);
            *frame = frame.map(|x| x * share);
        }
    }
    let file = slowly(0.18, lull::wav_slowly(&frames, rate)).await;
    Some(Part {
        begins: take.begins,
        starts,
        ends: take.begins + take.lasting as f64 + 1.,
        sound: load_sound_from_bytes(&file).await.ok()?,
        apart: 0.,
        volume: 1.,
        leaves: false,
    })
}
