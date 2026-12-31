//! Plays what is heard on the forest floor.
use super::super::soundscape::Soundscape;
use crate::audio::{
    load_sound_from_bytes, play_sound, set_sound_volume, stop_sound, PlaySoundParams,
};
use crate::slowly::slowly;
use lull::loam_music::floor::{cues, loudness, voices, Voice};
use lull::loam_music::{next, Take};
use lull::loam_state::Year;
use macroquad::experimental::coroutines::{start_coroutine, stop_coroutine, Coroutine};
use std::sync::{Arc, Mutex};

/// Seconds a line takes to come in when it is already under way.
const ENTERS: f64 = 1.5;
/// Seconds of a line below which it is not worth coming in.
const WORTH: f64 = 6.;
/// More seconds than a line lasts.
const LONGEST: f64 = 45.;
/// Seconds in which a line that is out of step dies away.
const LEAVES: f32 = 0.3;

/// A line of music, and the seconds of the epoch it begins, is played from and is gone by.
struct Part {
    begins: f64,
    starts: f64,
    ends: f64,
    sound: crate::audio::Sound,
    /// The epoch less the sound clock when it was played.
    apart: f64,
    leaves: bool,
    volume: f32,
}

pub struct Sound {
    rate: u32,
    floor: Soundscape<Voice>,
    making: Option<Coroutine>,
    made: Arc<Mutex<Option<Part>>>,
    playing: Vec<Part>,
    /// When the last line that was taken up begins.
    after: f64,
    seen: f64,
}

impl Sound {
    pub fn new(rate: u32) -> Self {
        let epoch = crate::wall_time();
        let phase = Year::at(epoch).phase;
        // What is heard most at this time of year is made first.
        let mut voices: Vec<Voice> = voices().collect();
        voices.sort_by(|a, b| loudness(*b, phase, epoch).total_cmp(&loudness(*a, phase, epoch)));
        Self {
            rate,
            floor: Soundscape::new(rate, voices.into_iter()),
            making: None,
            made: Arc::default(),
            playing: vec![],
            after: 0.,
            seen: 0.,
        }
    }

    /// Once a frame, with the seconds of the epoch and those the last frame took.
    pub fn frame(&mut self, epoch: f64, dt: f32, heard: bool) {
        if !heard {
            return;
        }
        // The clock was set, or the device stood still, and what plays is out of step with it.
        let apart = epoch - crate::sound_clock();
        let slips = |part: &Part| (part.apart - apart).abs() > 0.5;
        let slipped = self.playing.iter().any(|part| !part.leaves && slips(part));
        self.playing.retain_mut(|part| {
            part.leaves |= slips(part);
            if part.leaves {
                part.volume -= dt.clamp(0., 0.05) / LEAVES;
                set_sound_volume(&part.sound, part.volume.max(0.));
                return part.volume > 0.;
            }
            part.ends > epoch
        });
        // Where only the page was hidden, what plays rings out.
        if slipped || (epoch - self.seen).abs() > 1. {
            self.unmake();
        }
        let phase = Year::at(epoch).passing();
        let cues = cues(self.seen.clamp(epoch - 0.25, epoch), epoch);
        let cues = cues.into_iter().map(|(_, cue)| cue).collect();
        self.floor
            .play(dt, |voice| loudness(voice, phase, epoch), cues);
        self.seen = epoch;

        if self.making.as_ref().is_none_or(|making| making.is_done()) {
            let mut made = self.made.lock().unwrap();
            if let Some(mut part) = made.take_if(|part| part.starts <= epoch) {
                let (looped, volume) = (false, part.volume);
                play_sound(&part.sound, PlaySoundParams { looped, volume });
                part.apart = apart;
                self.playing.push(part);
            }
            if made.is_none() {
                drop(made);
                self.make_next(epoch);
            }
        }
    }

    pub fn hush(&mut self) {
        self.floor.hush();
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
        *self.made.lock().unwrap() = None;
        let stay = self.playing.iter().filter(|part| !part.leaves);
        let begun = stay.map(|part| part.begins);
        self.after = begun.fold(0., f64::max);
    }

    /// Starts on the first line that is still worth hearing, a little of it a frame.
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
            *made.lock().unwrap() = ready(take, rate).await;
        }));
    }
}

/// Makes a line. If it has begun meanwhile, what has gone by is left out.
async fn ready(take: Take, rate: u32) -> Option<Part> {
    let mut frames = slowly(0.18, take.frames(rate as f32)).await;
    let mut starts = take.begins;
    // The rest takes a moment to load.
    let now = crate::wall_time() + 0.2;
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
        leaves: false,
        volume: 1.,
    })
}
