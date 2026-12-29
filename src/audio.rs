//! Keep the playback handles that Macroquad discards. Two strikes of the same
//! string can still be ringing at different levels when the hour turns.
pub use quad_snd::PlaySoundParams;
use quad_snd::{AudioContext, Playback};
use std::{
    cell::RefCell,
    sync::{Arc, Weak},
};

thread_local! {
    static DEVICE: AudioContext = AudioContext::new();
    static MIX: RefCell<Mix> = const { RefCell::new(Mix { gain: 1., voices: Vec::new() }) };
}

struct Mix {
    gain: f32,
    voices: Vec<Voice>,
}

struct Voice {
    source: Weak<Sample>,
    playback: Playback,
    volume: f32,
    until: f64,
}

pub struct Sample {
    buffer: quad_snd::Sound,
    seconds: f64,
}
pub type Sound = Arc<Sample>;

impl Drop for Sample {
    fn drop(&mut self) {
        DEVICE.with(|device| self.buffer.delete(device));
    }
}

pub fn init() {
    DEVICE.with(|_| {});
}

pub async fn load_sound_from_bytes(wav: &[u8]) -> Result<Sound, ()> {
    // All pieces use the stereo PCM header from wav.rs.
    if wav.len() <= 44 || &wav[..4] != b"RIFF" {
        return Err(());
    }
    let bytes_per_second = u32::from_le_bytes(wav[28..32].try_into().unwrap());
    if bytes_per_second == 0 {
        return Err(());
    }
    let seconds = (wav.len() - 44) as f64 / bytes_per_second as f64;
    let buffer = DEVICE.with(|device| quad_snd::Sound::load(device, wav));
    // Held from here on, so that whoever stops waiting for it gives it back.
    let sample = Sample { buffer, seconds };
    #[cfg(target_arch = "wasm32")]
    while !sample.buffer.is_loaded() {
        macroquad::prelude::next_frame().await;
    }
    Ok(Arc::new(sample))
}

pub fn play_sound(sound: &Sound, mut params: PlaySoundParams) {
    let now = crate::sound_clock();
    MIX.with_borrow_mut(|mix| {
        mix.voices
            .retain(|v| v.until > now && v.source.strong_count() > 0);
        let volume = params.volume;
        params.volume *= mix.gain;
        let until = if params.looped {
            f64::INFINITY
        } else {
            now + sound.seconds + 1.
        };
        let playback = DEVICE.with(|device| sound.buffer.play(device, params));
        mix.voices.push(Voice {
            source: Arc::downgrade(sound),
            playback,
            volume,
            until,
        });
    });
}

pub fn stop_sound(sound: &Sound) {
    DEVICE.with(|device| sound.buffer.stop(device));
    MIX.with_borrow_mut(|mix| {
        mix.voices
            .retain(|v| v.source.as_ptr() != Arc::as_ptr(sound))
    });
}

pub fn set_sound_volume(sound: &Sound, volume: f32) {
    MIX.with_borrow_mut(|mix| {
        for voice in &mut mix.voices {
            if voice.source.as_ptr() == Arc::as_ptr(sound) {
                voice.volume = volume;
            }
        }
        DEVICE.with(|device| sound.buffer.set_volume(device, volume * mix.gain));
    });
}

pub fn fade(gain: f32) {
    MIX.with_borrow_mut(|mix| {
        if mix.gain != gain {
            mix.gain = gain;
            DEVICE.with(|device| {
                for voice in &mix.voices {
                    voice.playback.set_volume(device, voice.volume * gain);
                }
            });
        }
    });
}
