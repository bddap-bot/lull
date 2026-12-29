use crate::geometry::{Drawing, StaticGeometry, View};
use conifer::{Stand, Tree};
use lull::forest_audio::Detail;
use macroquad::prelude::*;

mod air;
mod atlas;
mod conifer;
mod elk;
mod snow;
mod sound;
mod stream;
mod wind;

/// Toward the moon. The sky shows it lower than this, or it would hang above the view.
const MOON: Vec3 = Vec3::new(0.299, 0.717, -0.629);
/// Where the prevailing wind blows, leaning leaders, loading the side it meets and drifting snow.
const WIND: Vec3 = Vec3::new(0.97, 0., -0.24);
/// Where the scene is seen from, but for a slow drift.
const EYE: Vec3 = Vec3::new(0., 3.8, 14.);
/// Seconds shortly before the elk first comes.
pub const ELK_SOON: f64 = elk::FIRST - 5.;
/// Height of the view, in radians.
const VIEW: f32 = 1.38;

pub struct Forest {
    offset: f64,
    ground: StaticGeometry,
    conifers: Stand,
    water: StaticGeometry,
    /// Sampled by the water for as long as it is drawn.
    _mirror: Drawing,
    mist: StaticGeometry,
    /// Beyond the mist, and before it.
    snowfall: [StaticGeometry; 2],
    elk: elk::Elk,
    sky: Material,
    sound: sound::Soundscape,
}

fn hash(n: u32) -> f32 {
    let mut x = n.wrapping_mul(747796405).wrapping_add(2891336453);
    x = ((x >> ((x >> 28) + 4)) ^ x).wrapping_mul(277803737);
    ((x >> 22) ^ x) as f32 / u32::MAX as f32
}

/// Smooth noise in 0..1 that repeats every `period` cells.
fn noise(p: Vec2, period: i32, seed: u32) -> f32 {
    let cell = p.floor();
    let f = p - cell;
    let f = f * f * (3. - 2. * f);
    let wrap = |v: f32| {
        let low = (v as i32).rem_euclid(period);
        [
            low as u32,
            if low + 1 == period { 0 } else { low as u32 + 1 },
        ]
    };
    let (xs, ys) = (wrap(cell.x), wrap(cell.y));
    let seed = seed.wrapping_mul(1_640_531_527);
    let at =
        |x: usize, y: usize| hash(xs[x].wrapping_mul(7349) ^ ys[y].wrapping_mul(91_813) ^ seed);
    let top = at(0, 0) + (at(1, 0) - at(0, 0)) * f.x;
    let bottom = at(0, 1) + (at(1, 1) - at(0, 1)) * f.x;
    top + (bottom - top) * f.y
}

fn smoothstep(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn field(p: Vec2, seed: u32) -> f32 {
    noise(p, 4096, seed)
}

/// Numbers as a shader writes them.
fn glsl(v: &[f32]) -> String {
    let list: Vec<String> = v.iter().map(|x| format!("{x:?}")).collect();
    list.join(",")
}

/// A repeatable stream of random numbers.
struct Random(u32);
impl Random {
    fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(2654435769))
    }
    fn range(&mut self, low: f32, high: f32) -> f32 {
        self.0 = self.0.wrapping_add(1);
        low + (high - low) * hash(self.0)
    }
    fn index(&mut self, count: usize) -> usize {
        (self.range(0., count as f32) as usize).min(count - 1)
    }
}

fn ground(x: f32, z: f32) -> f32 {
    let hills = 1.15 * (x * 0.19 + z * 0.11).sin()
        + 0.65 * (z * 0.27 - x * 0.09).cos()
        + 0.18 * (x * 0.73 + z * 0.32).sin();
    // Hollows level out gently, since a fall away from the eye is seen edge on.
    let above = 0.45 + hills;
    let rise = 1.2 + 0.5 * (above + (above * above + 0.3).sqrt());
    let d = stream::offshore(vec2(x, z)).abs();
    let ashore = (d - 1.3).max(0.) / 2.6;
    0.34 + (1. - (-ashore * ashore).exp()) * (rise - 0.68) + (d * 0.025).min(1.4)
}

/// Toward the moon where the sky's shader hangs it, in a view of some width to its height.
fn moon(aspect: f32) -> Vec3 {
    let height = (VIEW / 2.).tan();
    vec3(0.32 * height * aspect, 0.54 * height, -1.).normalize()
}

/// How far the eye wanders from where it stands, either way.
const WANDER: Vec3 = vec3(0.42, 0.07, 0.30);

/// How far the eye has wandered, along three slow swings that seldom meet.
fn drift(seconds: f64) -> Vec3 {
    let swing = |period: f64, phase: f64| (seconds / period * std::f64::consts::TAU + phase).sin();
    WANDER
        * vec3(
            swing(97., 0.) as f32,
            swing(71., 1.) as f32,
            swing(131., 2.) as f32,
        )
}

fn trees() -> Vec<Tree> {
    let place = |i: u32, z: f32, spread: f32, height: f32| {
        let x = (hash(i * 9 + 2) - 0.5) * spread;
        let blocked = stream::offshore(vec2(x, z)).abs() < 4.4 || (z > 0. && x.abs() < 7.);
        (!blocked).then(|| Tree::new(i, vec3(x, ground(x, z), z), height))
    };
    let grown = (0..235u32).filter_map(|i| {
        let z = 9.0 - hash(i * 9 + 1) * 112.0;
        place(i, z, 110., 5.0 + hash(i * 9 + 3) * 10.0)
    });
    let young = (235..290u32).filter_map(|i| {
        let z = 4.0 - hash(i * 9 + 1) * 62.0;
        place(i, z, 56., 1.1 + hash(i * 9 + 3) * 2.3)
    });
    // Seen down to the foot across open snow.
    let old = [(11.3, 1.9, 11.), (-6.4, -3.2, 12.), (-8.3, -5.4, 9.5)];
    let old = (290..)
        .zip(old)
        .map(|(i, (x, z, height))| Tree::old(i, vec3(x, ground(x, z), z), height));
    grown.chain(young).chain(old).collect()
}

impl super::Place for Forest {
    async fn open() -> Self {
        Self::new(crate::device_rate(), crate::epoch() as u32)
    }
    fn frame(&mut self, elapsed: f64, heard: bool) {
        self.draw(elapsed + self.offset, heard);
    }
    fn hush(&mut self) {
        Self::hush(self);
    }
}
impl Forest {
    /// `sound_rate` is the device's own, or the sound clicks where it loops. Each seed strews the
    /// small sounds differently.
    pub fn new(sound_rate: u32, seed: u32) -> Self {
        let trees = trees();
        let conifers = conifer::upload(&trees, snow::from_moon());
        let (stones, rocks) = (snow::stones(), stream::rocks());
        let terrain = snow::Terrain::new(&trees, &stones);
        let ground = snow::upload(&terrain, &rocks, &conifers.shadow);
        let mirror = stream::mirror(&[&conifers.trees, &ground]);
        let water = stream::upload(&terrain, &rocks, &conifers.shadow, &mirror);
        let mist = air::mist(&conifers.shadow);
        let snowfall = air::snowfall(&conifers.shadow);
        let elk = elk::Elk::new(&terrain, &conifers.shadow);
        let sky = load_material(
            ShaderSource::Glsl {
                vertex: include_str!("../../web/screen.vert"),
                fragment: include_str!("../../web/sky.frag"),
            },
            MaterialParams {
                #[cfg(target_arch = "wasm32")]
                pipeline_params: miniquad::PipelineParams {
                    depth_test: miniquad::Comparison::LessOrEqual,
                    // The GL backend enables depth testing only with depth writes.
                    depth_write: true,
                    ..Default::default()
                },
                uniforms: vec![
                    UniformDesc::new("Time", UniformType::Float1),
                    UniformDesc::new("Resolution", UniformType::Float2),
                ],
                ..Default::default()
            },
        )
        .unwrap();
        Self {
            offset: if std::env::args().any(|arg| arg == "--elk-preview") {
                ELK_SOON
            } else {
                0.
            },
            ground,
            conifers,
            water,
            _mirror: mirror,
            mist,
            snowfall,
            elk,
            sky,
            sound: sound::Soundscape::new(sound_rate, seed),
        }
    }

    pub fn hush(&mut self) {
        self.sound.hush();
    }

    pub fn draw(&mut self, seconds: f64, heard: bool) {
        let hooves = self.elk.hooves(seconds).into_iter().map(|hoof| {
            let to = hoof.at - vec2(EYE.x, EYE.z);
            Detail::Hoof {
                aside: to.x / to.length(),
                wet: hoof.wet,
            }
        });
        self.sound.play(seconds, hooves, heard);
        let t = seconds as f32;
        // Geometry masks alpha writes; the canvas must still clear to opaque.
        #[cfg(target_arch = "wasm32")]
        unsafe {
            miniquad::gl::glColorMask(1, 1, 1, 1);
        }
        clear_background(Color::new(0.04, 0.07, 0.12, 1.));
        // Restore the mask used by the geometry that is drawn next.
        #[cfg(target_arch = "wasm32")]
        unsafe {
            miniquad::gl::glColorMask(1, 1, 1, 0);
        }
        // The depth-first sky saves browser fill but can regress on native GL.
        if !cfg!(target_arch = "wasm32") {
            self.draw_sky(t);
        }
        let eye = EYE + drift(seconds);
        let camera = Camera3D {
            position: eye,
            // Never turned, so that the moon keeps its place over the farthest trees.
            target: eye + vec3(0., -0.1, -38.),
            up: vec3(0., 1., 0.),
            fovy: VIEW,
            z_near: 0.1,
            z_far: 170.,
            ..Default::default()
        };
        set_camera(&camera);
        let view = View {
            matrix: macroquad::camera::Camera::matrix(&camera),
            eye: camera.position,
            time: (seconds % 3600.) as f32,
            moon: moon(screen_width() / screen_height()),
        };
        self.conifers.trees.draw(&view);
        self.ground.draw(&view);
        if cfg!(target_arch = "wasm32") {
            set_default_camera();
            self.draw_sky(t);
            set_camera(&camera);
        }
        self.water.draw(&view);
        self.elk.draw(seconds, &view);
        let [beyond, near] = &self.snowfall;
        beyond.draw(&view);
        self.mist.draw(&view);
        near.draw(&view);
        set_default_camera();
    }
    fn draw_sky(&self, t: f32) {
        self.sky.set_uniform("Time", t);
        self.sky.set_uniform(
            "Resolution",
            vec2(screen_width(), screen_height()) * screen_dpi_scale(),
        );
        gl_use_material(&self.sky);
        draw_rectangle(0., 0., screen_width(), screen_height(), WHITE);
        gl_use_default_material();
    }
}
