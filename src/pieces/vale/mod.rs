use super::soundscape::Soundscape;
use crate::gpu::{self, uniforms, Canvas, Mesh, Program, Shader};
use crate::slowly::slowly;
use lull::vale_audio::{loudness, voices, Score, Voice};
use lull::vale_state::{country, gust, PEAK, RADIUS, REACH, SIDE, WALL, WATER, WIDE};
use macroquad::experimental::coroutines::start_coroutine;
use macroquad::miniquad::*;
use macroquad::prelude::vec3;
use std::sync::{Arc, Mutex};

/// The picture is developed three times, each finer than the last: the open sea of the ring, while
/// the land is not yet made, then the land. Of each, how much smaller it is than the window, and
/// in how many squares each way it is done.
const STEPS: [(u32, usize); 3] = [(16, 1), (4, 9), (1, 36)];
/// How thick the mist lies over each.
const VEILS: [f32; 3] = [1., 0.55, 0.];
const VIEW: [(&str, UniformType); 6] = [
    ("Eye", UniformType::Float3),
    ("Right", UniformType::Float3),
    ("Up", UniformType::Float3),
    ("Ahead", UniformType::Float3),
    ("Lens", UniformType::Float2),
    ("Pixel", UniformType::Float1),
];
const VIEW_FLOATS: usize = 15;
/// Seconds between two pictures of the clouds, and kilometres they drift in one.
const CLOUDS_EVERY: f64 = 5.;
const WIND: [f64; 2] = [0.020, 0.014];
/// Seconds the wind has blown before anyone looks, so that the first sky leaves the ring in sight.
const BLOWN_FOR: f64 = 1090.;
/// Bands each picture of the clouds is made in, spread over that time, and the most in a frame.
const BANDS: usize = 120;
const BANDS_AT_ONCE: usize = 4;
/// Seconds after which all that quivers in the picture is back where it was.
const ROUND: f64 = 2560.;
/// Where on the map the eye stands, and which way the map lies.
const HOME: [f32; 2] = [12.0, 13.4];
const LIE: f32 = 0.55;

fn blown(seconds: f64) -> [f32; 2] {
    WIND.map(|speed| ((seconds + BLOWN_FOR) * speed) as f32)
}

/// The still parts of the scene: what the sun lights, and what the sky does.
struct Plate {
    step: usize,
    lit: Canvas,
    dim: Canvas,
    done: usize,
}
impl Plate {
    fn new(step: usize, (w, h): (u32, u32)) -> Self {
        let size = (w.div_ceil(STEPS[step].0), h.div_ceil(STEPS[step].0));
        let canvas = || Canvas::new(size, FilterMode::Linear, false);
        Self {
            step,
            lit: canvas(),
            dim: canvas(),
            done: 0,
        }
    }
}

/// The longest frame, in seconds, that is not taken to be held up.
const SLOWEST: f32 = 0.05;

/// How many squares a frame has time for, told by how long the last ones took.
struct Pace {
    squares: f32,
    /// What a frame takes when nothing holds it up.
    usual: f32,
}
impl Pace {
    fn new() -> Self {
        Self {
            squares: 1.,
            usual: SLOWEST,
        }
    }
    fn after(&mut self, dt: f32) {
        // A page just shown may tell of no time at all.
        if dt > 0.004 {
            self.usual = dt.clamp(self.usual * 0.9, self.usual * 1.02).min(SLOWEST);
        }
        self.squares = if dt < self.usual * 1.35 {
            (self.squares * 1.04 + 0.1).min(10.)
        } else {
            (self.squares * 0.7).max(1.)
        };
    }
}

struct Clouds {
    /// As they were, as they will be, and as they are being drawn.
    pictures: [Canvas; 3],
    /// When each is of.
    of: [f64; 3],
    bands: usize,
    /// When the later of them began to show.
    since: f64,
}

struct Picture {
    size: (u32, u32),
    shown: Option<Plate>,
    next: Option<Plate>,
    pace: Pace,
    /// How far the next has come out over what is shown.
    risen: f32,
    veil: f32,
    dissolve: f32,
    clouds: Clouds,
}
impl Picture {
    fn new(size: (u32, u32), previous: Option<&Self>, now: f64) -> Self {
        let pictures = std::array::from_fn(|_| {
            let picture = Canvas::new(size, FilterMode::Linear, false);
            picture.begin(Some([0.; 4]));
            gpu::end();
            picture
        });
        Self {
            size,
            shown: None,
            next: Some(Plate::new(0, size)),
            pace: Pace::new(),
            risen: 0.,
            veil: previous.map_or(VEILS[0], |old| old.veil),
            // Keep the opening dissolve, but bring back detail quickly after a turn.
            dissolve: if previous.is_some() { 0.5 } else { 3. },
            clouds: Clouds {
                pictures,
                of: [now, now, now + CLOUDS_EVERY],
                bands: 0,
                since: now - CLOUDS_EVERY,
            },
        }
    }
}

pub struct Vale {
    land: Arc<Mutex<Option<Vec<u8>>>>,
    /// Water everywhere, and then the land.
    sea: TextureId,
    country: Option<TextureId>,
    grain: TextureId,
    square: Mesh,
    develop: Program,
    cloud: Program,
    show: Program,
    seconds: f64,
    picture: Option<Picture>,
    score: Score,
    sound: Soundscape<Voice>,
}

impl super::Place for Vale {
    async fn open() -> Self {
        Self::new(crate::device_rate(), crate::epoch() as u32)
    }
    fn frame(&mut self, _: f64, heard: bool) {
        self.draw(macroquad::prelude::get_frame_time(), heard);
    }
    fn hush(&mut self) {
        self.sound.hush();
    }
}

impl Vale {
    pub fn new(sound_rate: u32, seed: u32) -> Self {
        let (sin, cos) = LIE.sin_cos();
        let world = format!(
            "#version 100
precision highp float;
const float R={RADIUS:?};
const float WIDE={WIDE:?};
const float WALL={WALL:?};
const float PEAK={PEAK:?};
const float REACH={REACH:?};
const float SIDE={:?};
const float WATER={WATER:?};
const vec2 HOME=vec2({:?},{:?});
const mat2 LIE=mat2({cos:?},{sin:?},{:?},{cos:?});
{}",
            SIDE as f32,
            HOME[0],
            HOME[1],
            -sin,
            include_str!("world.glsl")
        );
        let sky = include_str!("sky.glsl");
        let square = [VertexAttribute::new("position", VertexFormat::Float2)];
        let alone = "#version 100\nprecision highp float;\n";
        let whole = format!("{alone}{}", include_str!("tile.vert"));
        let over = |fragment: &str,
                    uniforms: &[(&str, UniformType)],
                    textures: &[&str],
                    params: PipelineParams| {
            Program::new(Shader {
                vertex: &whole,
                fragment,
                attributes: &square,
                instanced: false,
                uniforms,
                textures,
                params,
            })
        };
        let mut told = VIEW.to_vec();
        told.extend([
            ("Tile", UniformType::Float4),
            ("Size", UniformType::Float2),
            ("Which", UniformType::Float1),
        ]);
        let mut clouded = VIEW.to_vec();
        clouded.extend([("Tile", UniformType::Float4), ("Wind", UniformType::Float2)]);
        let mut shown = clouded.clone();
        shown.extend([
            ("Since", UniformType::Float4),
            ("Between", UniformType::Float1),
            ("Moving", UniformType::Float4),
            ("Veil", UniformType::Float1),
            ("Risen", UniformType::Float1),
        ]);
        let land = Arc::new(Mutex::new(None));
        let made = land.clone();
        start_coroutine(async move {
            let texels = slowly(0.25, country()).await;
            *made.lock().unwrap() = Some(texels);
        });
        Self {
            land,
            sea: gpu::texture(
                (1, 1),
                &[0, 0, 0, 128],
                FilterMode::Nearest,
                TextureWrap::Repeat,
            ),
            country: None,
            grain: gpu::texture(
                (256, 256),
                &lull::noise::grain(),
                FilterMode::Linear,
                TextureWrap::Repeat,
            ),
            square: Mesh::square(),
            develop: over(
                &format!("{world}{}", include_str!("develop.frag")),
                &told,
                &["Country", "Grain"],
                Default::default(),
            ),
            show: over(
                &format!("{world}{sky}{}", include_str!("show.frag")),
                &shown,
                &["Lit", "Dim", "Sooner", "Later", "Grain"],
                PipelineParams {
                    color_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::Value(BlendValue::SourceAlpha),
                        BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                    )),
                    // The page shows through a canvas whose alpha is not whole.
                    alpha_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::Zero,
                        BlendFactor::One,
                    )),
                    ..Default::default()
                },
            ),
            cloud: over(
                &format!("{world}{sky}{}", include_str!("cloud.frag")),
                &clouded,
                &["Grain"],
                Default::default(),
            ),
            seconds: 0.,
            picture: None,
            score: Score::new(seed),
            sound: Soundscape::new(sound_rate, voices()),
        }
    }

    fn view(aspect: f32, tall: u32) -> [f32; VIEW_FLOATS] {
        let (yaw, pitch, roll) = (0.02_f32, 0.235_f32, 0.022_f32);
        let ahead = vec3(
            yaw.cos() * pitch.cos(),
            pitch.sin(),
            yaw.sin() * pitch.cos(),
        );
        let level = vec3(-yaw.sin(), 0., yaw.cos());
        let over = level.cross(ahead);
        let right = level * roll.cos() + over * roll.sin();
        let up = over * roll.cos() - level * roll.sin();
        let half = (0.5 * 62_f32.to_radians()).tan();
        uniforms(&[
            &[0., 0.62, 55.],
            &right.to_array(),
            &up.to_array(),
            &ahead.to_array(),
            &[1. / half / aspect, 1. / half],
            &[2. * half / tall as f32],
        ])
    }

    /// More squares of the next picture, as many as leave the frame its time.
    fn develop(&mut self, dt: f32, took: f32) {
        let picture = self.picture.as_mut().unwrap();
        if let Some(shown) = &picture.shown {
            let clear = VEILS[shown.step].min(picture.veil);
            picture.veil = (picture.veil - dt / 9.).max(clear);
            let step = shown.step + 1;
            if picture.next.is_none() && self.country.is_some() && step < STEPS.len() {
                picture.next = Some(Plate::new(step, picture.size));
                picture.pace = Pace::new();
            }
        }
        let Some(next) = &mut picture.next else {
            return;
        };
        let country = self.country.unwrap_or(self.sea);
        // A tile on a small canvas should still do a frame's worth of work
        // on a slow renderer. Keep the original upper bound on tile size at HD.
        let (w, h) = next.lit.size;
        let across = ((w as f32 * h as f32).sqrt() / 40.).ceil() as usize;
        let across = across.min(STEPS[next.step].1);
        let whole = across * across;
        let aspect = picture.size.0 as f32 / picture.size.1 as f32;
        if next.done > 0 && next.done < whole * 2 {
            picture.pace.after(took);
        }
        for _ in 0..picture.pace.squares as usize {
            if next.done == whole * 2 {
                break;
            }
            // Strewn over the picture, so that no part of it costs a row of slow frames.
            let at = next.done / 2 * 577 % whole;
            let side = 1. / across as f32;
            let tile = [
                (at % across) as f32 * side,
                (at / across) as f32 * side,
                side,
                side,
            ];
            for (which, to) in [&next.lit, &next.dim].into_iter().enumerate() {
                let view = Self::view(aspect, to.size.1);
                let size = [to.size.0 as f32, to.size.1 as f32, which as f32];
                let told: [f32; VIEW_FLOATS + 7] = uniforms(&[&view, &tile, &size]);
                to.begin(None);
                self.develop
                    .draw(&self.square, &[country, self.grain], &told, 1);
                gpu::end();
                next.done += 1;
            }
        }
        if next.done == whole * 2 {
            picture.risen += dt / picture.dissolve;
        }
        if picture.risen >= 1. || (picture.shown.is_none() && next.done == whole * 2) {
            picture.shown = picture.next.take();
            picture.risen = 0.;
        }
    }

    /// More bands of the next picture of the clouds.
    fn gather(&mut self) {
        let picture = self.picture.as_mut().unwrap();
        let (width, height) = picture.size;
        let clouds = &mut picture.clouds;
        let gone = (self.seconds - clouds.since) / CLOUDS_EVERY;
        if clouds.bands == BANDS && gone >= 1. {
            clouds.pictures.rotate_left(1);
            clouds.of.rotate_left(1);
            // The middle of the time it will be seen.
            clouds.of[2] = self.seconds + 2. * CLOUDS_EVERY;
            clouds.since = self.seconds;
            clouds.bands = 0;
            return;
        }
        let due = ((gone * 1.05 * BANDS as f64) as usize).min(BANDS);
        for _ in 0..due.saturating_sub(clouds.bands).min(BANDS_AT_ONCE) {
            let side = 1. / BANDS as f32;
            let view = Self::view(width as f32 / height as f32, height);
            let blown = blown(clouds.of[2]);
            let tile = [0., clouds.bands as f32 * side, 1., side];
            let told: [f32; VIEW_FLOATS + 6] = uniforms(&[&view, &tile, &blown]);
            clouds.pictures[2].begin(None);
            self.cloud.draw(&self.square, &[self.grain], &told, 1);
            gpu::end();
            clouds.bands += 1;
        }
    }

    pub fn draw(&mut self, took: f32, heard: bool) {
        let dt = took.clamp(0., 0.1);
        self.seconds += dt as f64;
        let blowing = gust(self.seconds);
        let cues = self.score.advance(self.seconds, blowing);
        if heard {
            self.sound.play(dt, |voice| loudness(voice, blowing), cues);
        }
        gpu::flush();
        if self.country.is_none() {
            if let Some(texels) = self.land.lock().unwrap().take() {
                let side = SIDE as u32;
                self.country = Some(gpu::texture(
                    (side, side),
                    &texels,
                    FilterMode::Nearest,
                    TextureWrap::Repeat,
                ));
            }
        }
        let previous = self.picture.as_ref().map(|picture| picture.size);
        let size = gpu::picture_size(previous);
        if previous != Some(size) {
            self.picture = Some(Picture::new(size, self.picture.as_ref(), self.seconds));
        }
        self.develop(dt, took);
        self.gather();

        gpu::begin_screen(size);
        let picture = self.picture.as_ref().unwrap();
        let clouds = &picture.clouds;
        let t = self.seconds;
        let view = Self::view(size.0 as f32 / size.1 as f32, size.1);
        let drift = |from: f64| WIND.map(|speed| ((t - from) * speed) as f32);
        let between = ((t - clouds.since) / CLOUDS_EVERY).clamp(0., 1.) as f32;
        let [x, z] = blown(t);
        let plates = [
            picture.shown.as_ref().map(|plate| (plate, 1.)),
            picture.next.as_ref().map(|plate| (plate, picture.risen)),
        ];
        for (plate, risen) in plates
            .into_iter()
            .flatten()
            .filter(|(_, risen)| *risen > 0.)
        {
            let seen = [
                &plate.lit,
                &plate.dim,
                &clouds.pictures[0],
                &clouds.pictures[1],
            ]
            .map(|canvas| canvas.texture);
            let told: [f32; VIEW_FLOATS + 17] = uniforms(&[
                &view,
                &[0., 0., 1., 1.],
                &[x, z],
                &drift(clouds.of[0]),
                &drift(clouds.of[1]),
                &[between],
                &[x, z, (t % ROUND) as f32, blowing],
                &[picture.veil, risen],
            ]);
            let seen = [&seen[..], &[self.grain]].concat();
            self.show.draw(&self.square, &seen, &told, 1);
        }
        gpu::end();
    }
}
