use crate::slowly::slowly;
use lull::ember_audio::{delay, voices, Score, Voice};
use lull::ember_state::blaze;
use macroquad::audio::{
    load_sound_from_bytes, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound,
};
use macroquad::experimental::coroutines::start_coroutine;
use macroquad::prelude::next_frame;
use std::sync::{Arc, Mutex};

type Made = Arc<Mutex<Vec<(Voice, Sound)>>>;

pub struct Soundscape {
    made: Option<Made>,
    rate: u32,
    score: Score,
    level: f32,
}

impl Soundscape {
    pub fn new(rate: u32, seed: u32) -> Self {
        Self {
            made: None,
            rate,
            score: Score::new(seed),
            level: 0.,
        }
    }

    pub fn hush(&mut self) {
        self.level = 0.;
        for (voice, sound) in self
            .made
            .iter()
            .flat_map(|made| made.lock().unwrap().clone())
        {
            if matches!(voice, Voice::Roar | Voice::Sizzle) {
                // A browser keeps a loop it was told to stop.
                set_sound_volume(&sound, 0.);
            } else {
                stop_sound(&sound);
            }
        }
    }

    /// Follows the fire to a moment, and tells how hard it cracked if it did.
    pub fn play(&mut self, seconds: f64, dt: f32, heard: bool) -> Option<f32> {
        let (leap, cues) = self.score.advance(seconds, blaze(seconds));
        if heard {
            let rate = self.rate;
            let made = self.made.get_or_insert_with(|| {
                let made = Made::default();
                start_coroutine(make(rate, made.clone()));
                made
            });
            let made = made.lock().unwrap();
            let strength = blaze(seconds - delay());
            self.level = (self.level + dt / 4.).min(1.);
            for (voice, sound) in made.iter() {
                match voice {
                    Voice::Roar => set_sound_volume(sound, self.level * 0.64 * strength * strength),
                    Voice::Sizzle => set_sound_volume(sound, self.level * 0.68 * strength),
                    _ => {}
                }
            }
            for cue in cues {
                if let Some((_, sound)) = made.iter().find(|(voice, _)| *voice == cue.voice) {
                    let (looped, volume) = (false, cue.volume);
                    play_sound(sound, PlaySoundParams { looped, volume });
                }
            }
        }
        leap
    }
}

/// One after another while the piece runs, so that nothing waits for them.
async fn make(rate: u32, made: Made) {
    for voice in voices() {
        let file = slowly(0.003, voice.sound(rate)).await;
        if let Ok(sound) = load_sound_from_bytes(&file).await {
            if matches!(voice, Voice::Roar | Voice::Sizzle) {
                let (looped, volume) = (true, 0.);
                play_sound(&sound, PlaySoundParams { looped, volume });
            }
            made.lock().unwrap().push((voice, sound));
        }
        next_frame().await;
    }
}
