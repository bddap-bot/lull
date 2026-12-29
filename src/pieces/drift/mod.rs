use crate::audio::{self, Sound};
use macroquad::prelude::*;

pub struct Drift {
    sky: Material,
    // Material stores only the GPU id. Keep the texture alive while it draws.
    _cloud: Texture2D,
    sound: Option<Sound>,
}

impl super::Place for Drift {
    async fn open() -> Self {
        let sky = load_material(
            ShaderSource::Glsl {
                vertex: "#version 100
attribute vec3 position;
uniform mat4 Projection, Model;
varying vec2 pixel;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.);
    pixel = position.xy;
}",
                fragment: include_str!("valley.glsl"),
            },
            MaterialParams {
                textures: vec!["Cloud".into()],
                uniforms: vec![UniformDesc::new("View", UniformType::Float3)],
                ..Default::default()
            },
        )
        .unwrap();
        let cloud = cloud();
        sky.set_texture("Cloud", cloud.clone());
        let sound = audio::load_sound_from_bytes(&updraft()).await.ok();
        Self {
            sky,
            sound,
            _cloud: cloud,
        }
    }

    fn frame(&mut self, elapsed: f64, _: bool) {
        let (w, h) = (screen_width(), screen_height());
        self.sky.set_uniform("View", vec3(w, h, elapsed as f32));
        gl_use_material(&self.sky);
        draw_rectangle(0., 0., w, h, WHITE);
        gl_use_default_material();
    }

    fn start(&self) {
        if let Some(sound) = &self.sound {
            audio::play_sound(
                sound,
                audio::PlaySoundParams {
                    looped: true,
                    volume: 0.52,
                },
            );
        }
    }

    fn hush(&mut self) {
        if let Some(sound) = &self.sound {
            audio::stop_sound(sound);
        }
    }

    fn audio_available(&self) -> bool {
        self.sound.is_some()
    }
}

fn white(seed: &mut u32) -> f32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    *seed as f32 * (2. / u32::MAX as f32) - 1.
}

// Tile a folded noise field. Opposite edges match even with clamped sampling.
fn cloud() -> Texture2D {
    const N: usize = 512;
    let mut seed = 6373;
    let mut field = vec![0.; N * N];
    for level in 0..8 {
        let n = 4 << level;
        let knots: Vec<_> = (0..n * n).map(|_| white(&mut seed)).collect();
        let sample = |x: usize, y: usize| knots[(y % n) * n + x % n];
        let scale = n as f32 / (N - 1) as f32;
        let weight = 0.62_f32.powi(level);
        let blend = |a, b, t: f32| a + (b - a) * t * t * (3. - 2. * t);
        for (i, v) in field.iter_mut().enumerate() {
            let x = (i % N) as f32 * scale;
            let y = (i / N) as f32 * scale;
            let (u, w) = (x as usize, y as usize);
            let row = |j| blend(sample(u, j), sample(u + 1, j), x.fract());
            *v += weight * blend(row(w), row(w + 1), y.fract());
        }
    }
    let pixels: Vec<_> = field
        .into_iter()
        .flat_map(|v| [(128. + v * 66.) as u8, 0, 0, 255])
        .collect();
    Texture2D::from_rgba8(N as u16, N as u16, &pixels)
}

fn updraft() -> Vec<u8> {
    const RATE: usize = 24000;
    const LEN: usize = RATE * 72;
    let mut seed = 983758;
    let mut wind = [[0.; 4]; 2];
    let mut frames = vec![[0.; 2]; LEN];
    // Repaint the first second with filters warmed by the end of the loop.
    for i in 0..LEN + RATE {
        if i == LEN {
            seed = 983758;
        }
        let t = (i % LEN) as f32 * std::f32::consts::TAU / LEN as f32;
        let mut pair = [0.; 2];
        for (side, bands) in wind.iter_mut().enumerate() {
            let x = white(&mut seed);
            for (low, k) in bands.iter_mut().zip([0.012, 0.055, 0.19, 0.43]) {
                *low += k * (x - *low);
            }
            let p = t + side as f32 * 0.045;
            let gust = 0.5 + 0.22 * (p * 7.).sin() + 0.16 * (p * 11.).cos() + 0.12 * (p * 3.).sin();
            let [base, air, leaf, tip] = *bands;
            pair[side] = (air - base) * (0.68 + 0.7 * gust)
                + (leaf - air) * 0.13
                + (tip - leaf) * 0.14 * gust * gust;
        }
        frames[i % LEN] = pair;
    }
    lull::wav(&frames, RATE as u32)
}
