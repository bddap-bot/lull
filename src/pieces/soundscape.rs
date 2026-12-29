use crate::audio::{
    load_sound_from_bytes, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound,
};
use crate::slowly::slowly;
use lull::voice::{Cue, Voiced};
use macroquad::experimental::coroutines::start_coroutine;
use macroquad::prelude::next_frame;
use std::sync::{Arc, Mutex};

type Made<V> = Arc<Mutex<Vec<(V, Sound)>>>;

/// Plays a piece's voices, each once it is made.
pub struct Soundscape<V> {
    voices: Vec<V>,
    made: Option<Made<V>>,
    rate: u32,
    level: f32,
}

impl<V: Voiced> Soundscape<V> {
    pub fn new(rate: u32, voices: impl Iterator<Item = V>) -> Self {
        Self {
            voices: voices.collect(),
            made: None,
            rate,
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
            if voice.goes_round() {
                // A browser keeps a loop it was told to stop.
                set_sound_volume(&sound, 0.);
            } else {
                stop_sound(&sound);
            }
        }
    }

    /// What goes round is as loud as told, and the cues are struck.
    pub fn play(&mut self, dt: f32, loudness: impl Fn(V) -> f32, cues: Vec<Cue<V>>) {
        let (rate, voices) = (self.rate, &self.voices);
        let made = self.made.get_or_insert_with(|| {
            let made = Made::default();
            start_coroutine(make(rate, voices.clone(), made.clone()));
            made
        });
        let made = made.lock().unwrap();
        self.level = (self.level + dt / 4.).min(1.);
        for (voice, sound) in made.iter().filter(|(voice, _)| voice.goes_round()) {
            set_sound_volume(sound, self.level * loudness(*voice));
        }
        for cue in cues {
            if let Some((_, sound)) = made.iter().find(|(voice, _)| *voice == cue.voice) {
                let (looped, volume) = (false, cue.volume);
                play_sound(sound, PlaySoundParams { looped, volume });
            }
        }
    }
}

/// One after another while the piece runs, so that nothing waits for them.
async fn make<V: Voiced>(rate: u32, voices: Vec<V>, made: Made<V>) {
    for voice in voices {
        let file = slowly(0.18, voice.sound(rate)).await;
        if let Ok(sound) = load_sound_from_bytes(&file).await {
            if voice.goes_round() {
                let (looped, volume) = (true, 0.);
                play_sound(&sound, PlaySoundParams { looped, volume });
            }
            made.lock().unwrap().push((voice, sound));
        }
        next_frame().await;
    }
}
