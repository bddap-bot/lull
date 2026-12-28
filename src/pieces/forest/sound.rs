//! Plays the forest's soundscape, which follows the wind that moves the picture.
use lull::forest_audio::{Detail, Happenings, LAYERS};
use macroquad::audio::{
    load_sound_from_bytes, play_sound, set_sound_volume, PlaySoundParams, Sound,
};
use macroquad::experimental::coroutines::{start_coroutine, stop_coroutine, Coroutine};
use macroquad::miniquad::date;
use macroquad::prelude::{get_frame_time, next_frame};
use std::future::{poll_fn, Future};
use std::pin::pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Waker};

/// How far a layer may grow louder or quieter in a second. Gusts stay well within it, so it only
/// shows where the sound begins or comes back from a pause.
const SLEW: f64 = 0.8;

/// Makes something over as many frames as it needs, for so many seconds of each.
async fn slowly<T>(share: f64, making: impl Future<Output = T>) -> T {
    let mut making = pin!(making);
    poll_fn(|context| {
        let began = date::now();
        loop {
            let made = making.as_mut().poll(context);
            if made.is_ready() || date::now() - began > share {
                return made;
            }
        }
    })
    .await
}

type Playing = Arc<Mutex<[Option<Sound>; LAYERS.len()]>>;

pub struct Soundscape {
    rate: u32,
    layers: Playing,
    begun: bool,
    levels: [f32; LAYERS.len()],
    details: Vec<Coroutine>,
    happenings: Happenings,
    seconds: f64,
}

impl Soundscape {
    /// For a device that plays `rate` samples a second. Only then do the layers loop without a
    /// click.
    pub fn new(rate: u32, seed: u32) -> Self {
        let layers = Playing::default();
        let native = cfg!(not(target_arch = "wasm32"));
        if native {
            // Loading a layer there holds a frame up for long, so none waits for a frame.
            let mut making = pin!(begin(rate, layers.clone()));
            let mut context = Context::from_waker(Waker::noop());
            while making.as_mut().poll(&mut context).is_pending() {}
        }
        Self {
            rate,
            layers,
            begun: native,
            levels: [0.; LAYERS.len()],
            details: vec![],
            happenings: Happenings::new(seed),
            seconds: 0.,
        }
    }

    pub fn hush(&mut self) {
        // The layers go on unheard: a browser keeps a loop it was told to stop.
        self.levels = [0.; LAYERS.len()];
        self.follow(0.);
        for detail in self.details.drain(..).filter(|detail| !detail.is_done()) {
            stop_coroutine(detail);
        }
    }

    /// Follows the forest to a moment, at which `seen` can be heard too.
    pub fn play(&mut self, seconds: f64, seen: impl Iterator<Item = Detail>, heard: bool) {
        let rate = self.rate;
        // A browser makes the layers once the forest is first shown.
        if !std::mem::replace(&mut self.begun, true) {
            start_coroutine(begin(rate, self.layers.clone()));
        }
        let elapsed = (seconds - self.seconds).clamp(0., 0.1);
        self.seconds = seconds;
        let happening = self.happenings.advance(seconds);
        if !heard {
            return;
        }
        self.follow((SLEW * elapsed) as f32);

        self.details.retain(|detail| !detail.is_done());
        for detail in happening.into_iter().chain(seen) {
            let seed = self.happenings.next_seed();
            self.details.push(start_coroutine(async move {
                let (file, lasting) = slowly(0.002, detail.sound(seed, rate)).await;
                let Ok(sound) = load_sound_from_bytes(&file).await else {
                    return;
                };
                let (looped, volume) = (false, 1.);
                play_sound(&sound, PlaySoundParams { looped, volume });
                // Dropping it would end it, and it starts a little later than it is played. While
                // the page is hidden it may not go on, and the next frame is a long one.
                let mut left = lasting + 1.;
                while left > 0. {
                    next_frame().await;
                    left -= get_frame_time().min(0.1);
                }
            }));
        }
    }

    /// Brings each layer that plays nearer to how loud it should be, by at most `slew`.
    fn follow(&mut self, slew: f32) {
        let playing = self.layers.lock().unwrap();
        for ((sound, level), layer) in playing.iter().zip(&mut self.levels).zip(LAYERS) {
            if let Some(sound) = sound {
                *level += (layer.level(self.seconds) - *level).clamp(-slew, slew);
                set_sound_volume(sound, *level);
            }
        }
    }
}

/// Makes the layers one after another and starts each in silence.
async fn begin(rate: u32, layers: Playing) {
    for (i, layer) in LAYERS.into_iter().enumerate() {
        let file = slowly(0.004, layer.sound(rate)).await;
        if let Ok(sound) = load_sound_from_bytes(&file).await {
            let (looped, volume) = (true, 0.);
            play_sound(&sound, PlaySoundParams { looped, volume });
            layers.lock().unwrap()[i] = Some(sound);
        }
    }
}
