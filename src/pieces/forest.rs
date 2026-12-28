use crate::geometry::{Drawing, StaticGeometry, View};
use conifer::{Stand, Tree};
use macroquad::prelude::*;
use std::f32::consts::TAU;

mod air;
mod atlas;
mod conifer;
mod snow;
mod stream;
mod wind;

/// Toward the moon. The sky shows it lower than this, or it would hang above the view.
const MOON: Vec3 = Vec3::new(0.299, 0.717, -0.629);
/// Where the prevailing wind blows, leaning leaders, loading the side it meets and drifting snow.
const WIND: Vec3 = Vec3::new(0.97, 0., -0.24);
/// Where the scene is seen from, but for a slow drift.
const EYE: Vec3 = Vec3::new(0., 3.8, 14.);
/// Height of the view, in radians.
const VIEW: f32 = 1.38;

pub struct Forest {
    ground: StaticGeometry,
    conifers: Stand,
    water: StaticGeometry,
    /// Sampled by the water for as long as it is drawn.
    _mirror: Drawing,
    mist: StaticGeometry,
    /// Beyond the mist, and before it.
    snowfall: [StaticGeometry; 2],
    sky: Material,
    wind: wind::Wind,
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

/// Loose triangles, for what moves.
struct Builder {
    mesh: Mesh,
}
impl Builder {
    fn new() -> Self {
        Self {
            mesh: Mesh {
                vertices: vec![],
                indices: vec![],
                texture: None,
            },
        }
    }
    fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, base: Vec3) {
        let normal = (b - a).cross(c - a).normalize_or_zero();
        let light = 0.38 + 0.62 * normal.dot(MOON).abs();
        let offset = self.mesh.vertices.len() as u16;
        for p in [a, b, c] {
            let fog = (1.0 - (-((p.z - 12.0).abs() / 64.0).powi(2)).exp()).min(0.97);
            let col = (base * light).lerp(vec3(0.078, 0.125, 0.19), fog);
            self.mesh.vertices.push(Vertex::new(
                p.x,
                p.y,
                p.z,
                0.,
                0.,
                Color::new(col.x, col.y, col.z, 1.),
            ));
        }
        self.mesh.indices.extend([offset, offset + 1, offset + 2]);
    }
    fn ellipsoid(&mut self, center: Vec3, size: Vec3, color: Vec3) {
        for row in 0..8 {
            for column in 0..14 {
                let point = |r: u32, c: u32| {
                    let latitude = r as f32 / 8.0 * std::f32::consts::PI;
                    let longitude = c as f32 / 14.0 * TAU;
                    center
                        + size
                            * vec3(
                                latitude.sin() * longitude.cos(),
                                latitude.cos(),
                                latitude.sin() * longitude.sin(),
                            )
                };
                self.tri(
                    point(row, column),
                    point(row + 1, column),
                    point(row + 1, column + 1),
                    color,
                );
                self.tri(
                    point(row, column),
                    point(row + 1, column + 1),
                    point(row, column + 1),
                    color,
                );
                let len = self.mesh.vertices.len();
                for vertex in &mut self.mesh.vertices[len - 6..] {
                    let p = vertex.position;
                    let normal = ((p - center) / (size * size)).normalize_or_zero();
                    let light = 0.35 + 0.65 * normal.dot(MOON).max(0.0);
                    let fog = (1.0 - (-((p.z - 12.0).abs() / 64.0).powi(2)).exp()).min(0.97);
                    let col = (color * light).lerp(vec3(0.078, 0.125, 0.19), fog);
                    vertex.color = Color::new(col.x, col.y, col.z, 1.0).into();
                }
            }
        }
    }
    fn branch(&mut self, a: Vec3, b: Vec3, r: f32, col: Vec3) {
        let dir = (b - a).normalize();
        let side = dir.cross(vec3(0.1, 1., 0.1)).normalize() * r;
        let up = dir.cross(side).normalize() * r;
        self.tri(a - side, a + side, b, col);
        self.tri(a - up, a + up, b, col);
    }
}

impl Forest {
    pub fn soundscape(&self) -> Vec<u8> {
        lull::forest_audio::forest_wav()
    }

    pub fn new() -> Self {
        let trees = trees();
        let conifers = conifer::upload(&trees, snow::from_moon());
        let (stones, rocks) = (snow::stones(), stream::rocks());
        let terrain = snow::Terrain::new(&trees, &stones);
        let ground = snow::upload(&terrain, &rocks, &conifers.shadow);
        let mirror = stream::mirror(&[&conifers.trees, &ground]);
        let water = stream::upload(&terrain, &rocks, &conifers.shadow, &mirror);
        let mist = air::mist(&conifers.shadow);
        let snowfall = air::snowfall(&conifers.shadow);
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
            ground,
            conifers,
            water,
            _mirror: mirror,
            mist,
            snowfall,
            sky,
            wind: Default::default(),
        }
    }

    /// `heard` is how much of the soundscape has played, if it is.
    pub fn draw(&mut self, seconds: f64, heard: Option<f64>) {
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
            wind: self.wind.blow(seconds, heard),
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
        gl_use_default_material();
        if let Some(progress) = lull::elk_progress(t) {
            self.elk(progress, t);
        }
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

    fn elk(&self, p: f32, t: f32) {
        let x = -7. + 14. * p;
        let z = -37.;
        // It wades where it crosses the stream.
        let wading = 1. - smoothstep(1., 2.4, stream::offshore(vec2(x, z)).abs());
        let y = ground(x, z) * (1. - wading) + (stream::WATER - 0.12) * wading;
        let col = Color::new(0.075, 0.11, 0.15, 1.);
        let mut animal = Builder::new();
        let fur = vec3(0.045, 0.055, 0.065);
        animal.ellipsoid(vec3(x, y + 1.0, z), vec3(0.70, 0.34, 0.23), fur);
        animal.ellipsoid(vec3(x + 0.49, y + 1.37, z), vec3(0.22, 0.54, 0.19), fur);
        animal.ellipsoid(vec3(x + 0.76, y + 1.78, z), vec3(0.31, 0.15, 0.15), fur);
        for side in [-1.0, 1.0] {
            animal.branch(
                vec3(x + 0.59, y + 1.85, z + side * 0.1),
                vec3(x + 0.46, y + 2.04, z + side * 0.25),
                0.10,
                fur,
            );
            for leg in [-1.0, 1.0] {
                let sway = (t * 2.4 + side * leg * 1.6).sin() * 0.16;
                let top = vec3(x + leg * 0.43, y + 0.9, z + side * 0.14);
                let knee = vec3(x + leg * 0.43 + sway * 0.5, y + 0.48, z + side * 0.14);
                let hoof = vec3(x + leg * 0.43 + sway, y + 0.06, z + side * 0.14);
                animal.branch(top, knee, 0.055, fur);
                animal.branch(knee, hoof, 0.035, fur);
            }
        }
        draw_mesh(&animal.mesh);
        for side in [-1., 1.] {
            for leg in [-1., 1.] {
                let sway = (t * 2.4 + side * leg * 1.6).sin() * 0.16;
                draw_line_3d(
                    vec3(x + leg * 0.43, y + 0.85, z + side * 0.14),
                    vec3(x + leg * 0.43 + sway, y + 0.1, z + side * 0.14),
                    col,
                );
            }
            let base = vec3(x + 0.62, y + 1.9, z + side * 0.1);
            let tip = base + vec3(-0.32, 0.55, side * 0.25);
            draw_line_3d(base, tip, col);
            for k in 1..4 {
                let a = base.lerp(tip, k as f32 / 4.);
                draw_line_3d(a, a + vec3(0.16, 0.20, 0.), col);
            }
        }
    }
}
