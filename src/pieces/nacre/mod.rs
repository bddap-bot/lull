use std::sync::{Arc, Mutex};

use crate::audio::{load_sound_from_bytes, play_sound, stop_sound, PlaySoundParams, Sound};
use lull::nacre_state::{grain_pixels, phases, swell, terrain_pixels, wash, Washes, RADIUS_METRES};
use macroquad::experimental::coroutines::start_coroutine;
use macroquad::prelude::*;

pub struct Nacre {
    material: Material,
    _terrain: Texture2D,
    _grain: Texture2D,
    sounds: Option<Arc<Mutex<Vec<Sound>>>>,
    washes: Washes,
    time: f64,
}

impl super::Place for Nacre {
    async fn open() -> Self {
        Self::new()
    }
    fn frame(&mut self, _: f64, heard: bool) {
        self.draw(macroquad::prelude::get_frame_time(), heard);
    }
    fn hush(&mut self) {
        Self::hush(self);
    }
}
impl Nacre {
    pub fn new() -> Self {
        let material = load_material(
            ShaderSource::Glsl {
                vertex: include_str!("vertex.glsl"),
                fragment: include_str!("fragment.glsl"),
            },
            MaterialParams {
                uniforms: vec![
                    UniformDesc::new("Resolution", UniformType::Float2),
                    UniformDesc::new("Phases", UniformType::Float4),
                    UniformDesc::new("Drift", UniformType::Float2),
                    UniformDesc::new("Swell", UniformType::Float1),
                    UniformDesc::new("R", UniformType::Float1),
                ],
                textures: vec!["Terrain".into(), "Grain".into()],
                ..Default::default()
            },
        )
        .unwrap();
        let terrain = Texture2D::from_rgba8(2048, 2048, &terrain_pixels());
        terrain.set_filter(FilterMode::Linear);
        unsafe { get_internal_gl() }.quad_context.texture_set_wrap(
            terrain.raw_miniquad_id(),
            miniquad::TextureWrap::Repeat,
            miniquad::TextureWrap::Clamp,
        );
        let grain = Texture2D::from_rgba8(256, 256, &grain_pixels());
        grain.set_filter(FilterMode::Linear);
        unsafe { get_internal_gl() }.quad_context.texture_set_wrap(
            grain.raw_miniquad_id(),
            miniquad::TextureWrap::Repeat,
            miniquad::TextureWrap::Repeat,
        );
        material.set_texture("Terrain", terrain.clone());
        material.set_texture("Grain", grain.clone());
        material.set_uniform("R", (RADIUS_METRES / 100.) as f32);
        Self {
            material,
            _terrain: terrain,
            _grain: grain,
            sounds: None,
            washes: Washes::default(),
            time: 0.,
        }
    }

    pub fn hush(&self) {
        if let Some(sounds) = &self.sounds {
            sounds.lock().unwrap().iter().for_each(stop_sound);
        }
    }

    pub fn draw(&mut self, dt: f32, heard: bool) {
        self.time += dt.clamp(0., 0.1) as f64;
        let sounds = self.sounds.get_or_insert_with(|| {
            let sounds = Arc::new(Mutex::new(Vec::new()));
            let loading = sounds.clone();
            start_coroutine(async move {
                for seed in 0..8 {
                    if let Ok(sound) = load_sound_from_bytes(&wash(seed)).await {
                        loading.lock().unwrap().push(sound);
                    }
                    next_frame().await;
                }
            });
            sounds
        });
        if let Some((index, strength)) = self.washes.advance(self.time) {
            let sounds = sounds.lock().unwrap();
            if let Some(sound) = sounds.get(index).filter(|_| heard) {
                play_sound(
                    sound,
                    PlaySoundParams {
                        looped: false,
                        volume: strength,
                    },
                );
            }
        }
        let (w, h) = (screen_width(), screen_height());
        self.material.set_uniform("Resolution", vec2(w, h));
        self.material
            .set_uniform("Phases", Vec4::from_array(phases(self.time)));
        self.material.set_uniform("Swell", swell(self.time) as f32);
        self.material.set_uniform(
            "Drift",
            vec2(
                (self.time * 0.017).sin() as f32,
                (self.time * 0.0131).sin() as f32,
            ),
        );
        gl_use_material(&self.material);
        draw_rectangle(0., 0., w, h, WHITE);
        gl_use_default_material();
    }
}
