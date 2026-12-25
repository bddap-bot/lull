use crate::geometry::{Chunk, Look, StaticGeometry};
use conifer::Tree;
use macroquad::prelude::*;
use miniquad::{VertexAttribute, VertexFormat};
use std::f32::consts::TAU;

mod atlas;
mod conifer;

/// Toward the moon.
const MOON: Vec3 = Vec3::new(0.299, 0.717, -0.629);
/// Where the scene is seen from, but for a slow drift.
const EYE: Vec3 = Vec3::new(0., 3.8, 14.);

pub struct Forest {
    ground: StaticGeometry,
    conifers: StaticGeometry,
    sky: Material,
    water: Material,
    water_mesh: Mesh,
}

fn hash(n: u32) -> f32 {
    let mut x = n.wrapping_mul(747796405).wrapping_add(2891336453);
    x = ((x >> ((x >> 28) + 4)) ^ x).wrapping_mul(277803737);
    ((x >> 22) ^ x) as f32 / u32::MAX as f32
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

pub fn stream(z: f32) -> f32 {
    2.4 * (z * 0.085).sin() + 1.1 * (z * 0.19).sin()
}

fn ground(x: f32, z: f32) -> f32 {
    let d = (x - stream(z)).abs();
    let hills = 1.15 * (x * 0.19 + z * 0.11).sin()
        + 0.65 * (z * 0.27 - x * 0.09).cos()
        + 0.18 * (x * 0.73 + z * 0.32).sin();
    -0.34 + (1.0 - (-((d / 3.0).powi(2))).exp()) * (1.65 + hills).max(0.9) + (d * 0.025).min(1.4)
}

fn trees() -> Vec<Tree> {
    let place = |i: u32, z: f32, spread: f32, height: f32| {
        let x = (hash(i * 9 + 2) - 0.5) * spread;
        let blocked = (x - stream(z)).abs() < 4.4 || (z > 0. && x.abs() < 7.);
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
    grown.chain(young).collect()
}

struct Builder {
    meshes: Vec<Mesh>,
    current: Mesh,
    trees: Vec<Tree>,
}
impl Builder {
    fn new() -> Self {
        Self {
            meshes: vec![],
            trees: vec![],
            current: Mesh {
                vertices: vec![],
                indices: vec![],
                texture: None,
            },
        }
    }
    fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, base: Vec3) {
        if self.current.vertices.len() > 60000 {
            self.flush();
        }
        let normal = (b - a).cross(c - a).normalize_or_zero();
        let light = 0.38 + 0.62 * normal.dot(MOON).abs();
        let offset = self.current.vertices.len() as u16;
        for p in [a, b, c] {
            let fog = (1.0 - (-((p.z - 12.0).abs() / 64.0).powi(2)).exp()).min(0.97);
            let col = (base * light).lerp(vec3(0.078, 0.125, 0.19), fog);
            self.current.vertices.push(Vertex::new(
                p.x,
                p.y,
                p.z,
                0.,
                0.,
                Color::new(col.x, col.y, col.z, 1.),
            ));
        }
        self.current
            .indices
            .extend([offset, offset + 1, offset + 2]);
    }
    fn snow_triangle(&mut self, a: Vec3, b: Vec3, c: Vec3) {
        self.tri(a, b, c, vec3(0.36, 0.46, 0.59));
        let n = self.current.vertices.len();
        for vertex in &mut self.current.vertices[n - 3..] {
            let p = vertex.position;
            let normal = vec3(
                ground(p.x - 0.1, p.z) - ground(p.x + 0.1, p.z),
                0.2,
                ground(p.x, p.z - 0.1) - ground(p.x, p.z + 0.1),
            )
            .normalize();
            let light = 0.30 + 0.70 * normal.dot(MOON).max(0.0);
            let mut shade: f32 = 1.0;
            let away = -vec2(MOON.x, MOON.z).normalize();
            for tree in &self.trees {
                let delta = vec2(p.x - tree.foot.x, p.z - tree.foot.z);
                let along = delta.dot(away);
                let across = delta.perp_dot(away).abs();
                let reach = tree.height * vec2(MOON.x, MOON.z).length() / MOON.y;
                if along > 0.0 && along < reach {
                    let width = (tree.radius * (1.0 - along / reach)).max(0.12);
                    let edge = ((across - width) / 0.65).clamp(0.0, 1.0);
                    shade = shade.min(0.48 + 0.52 * edge);
                }
            }
            let drift = 0.94 + 0.06 * (p.x * 2.1 + (p.z * 0.61).sin()).sin();
            let fog = 1.0 - (-((p.z - 12.0).abs() / 64.0).powi(2)).exp();
            let col = (vec3(0.53, 0.65, 0.76) * light * drift * shade)
                .lerp(vec3(0.078, 0.125, 0.19), fog);
            vertex.color = Color::new(col.x, col.y, col.z, 1.0).into();
        }
    }
    fn ellipsoid(&mut self, center: Vec3, size: Vec3, color: Vec3) {
        for row in 0..8 {
            for column in 0..14 {
                if self.current.vertices.len() > 59997 {
                    self.flush();
                }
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
                let len = self.current.vertices.len();
                for vertex in &mut self.current.vertices[len - 6..] {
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
    fn flush(&mut self) {
        if !self.current.vertices.is_empty() {
            self.meshes.push(std::mem::replace(
                &mut self.current,
                Mesh {
                    vertices: vec![],
                    indices: vec![],
                    texture: None,
                },
            ));
        }
    }
    fn finish(mut self) -> Vec<Mesh> {
        self.flush();
        self.meshes
    }
}

fn ground_chunk(mesh: Mesh) -> Chunk {
    let vertices = mesh.vertices.iter().flat_map(|v| {
        let color = v.color.map(|c| c as f32 / 255.);
        v.position.to_array().into_iter().chain(color)
    });
    Chunk {
        vertices: vertices.collect(),
        indices: mesh.indices,
    }
}

impl Forest {
    pub fn soundscape(&self) -> Vec<u8> {
        lull::forest_audio::forest_wav()
    }

    pub fn new() -> Self {
        let mut b = Builder::new();
        b.trees = trees();
        let conifers = conifer::upload(&b.trees);
        for iz in -224..40 {
            for ix in -128..128 {
                let x = ix as f32 * 0.5;
                let z = iz as f32 * 0.5;
                let a = vec3(x, ground(x, z), z);
                let c = vec3(x + 0.5, ground(x + 0.5, z + 0.5), z + 0.5);
                b.snow_triangle(a, vec3(x + 0.5, ground(x + 0.5, z), z), c);
                b.snow_triangle(a, c, vec3(x, ground(x, z + 0.5), z + 0.5));
            }
        }
        for i in 0..65u32 {
            let z = 10.0 - hash(i * 3 + 910) * 75.0;
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let x = stream(z) + side * (1.9 + hash(i + 820) * 0.8);
            let r = 0.18 + hash(i + 740) * 0.4;
            let center = vec3(x, ground(x, z) - r * 0.32, z);
            b.ellipsoid(center, vec3(r * 1.3, r * 0.7, r), vec3(0.12, 0.17, 0.22));
            b.ellipsoid(
                center + vec3(0.0, r * 0.30, 0.0),
                vec3(r * 1.25, r * 0.46, r * 0.96),
                vec3(0.37, 0.47, 0.59),
            );
        }
        let sky = load_material(
            ShaderSource::Glsl {
                vertex: include_str!("../../web/screen.vert"),
                fragment: include_str!("../../web/sky.frag"),
            },
            MaterialParams {
                uniforms: vec![
                    UniformDesc::new("Time", UniformType::Float1),
                    UniformDesc::new("Resolution", UniformType::Float2),
                ],
                ..Default::default()
            },
        )
        .unwrap();
        let water = load_material(
            ShaderSource::Glsl {
                vertex: include_str!("../../web/water.vert"),
                fragment: include_str!("../../web/water.frag"),
            },
            MaterialParams {
                pipeline_params: miniquad::PipelineParams {
                    depth_test: miniquad::Comparison::LessOrEqual,
                    depth_write: true,
                    ..Default::default()
                },
                uniforms: vec![UniformDesc::new("Time", UniformType::Float1)],
                ..Default::default()
            },
        )
        .unwrap();
        let mut water_mesh = Mesh {
            vertices: vec![],
            indices: vec![],
            texture: None,
        };
        for z in -112..20 {
            let z = z as f32;
            let n = water_mesh.vertices.len() as u16;
            for (x, zz) in [(-2.3, z), (2.3, z), (-2.3, z + 1.), (2.3, z + 1.)] {
                water_mesh
                    .vertices
                    .push(Vertex::new(stream(zz) + x, -0.04, zz, x, zz, WHITE));
            }
            water_mesh
                .indices
                .extend([n, n + 1, n + 2, n + 1, n + 3, n + 2]);
        }
        Self {
            ground: StaticGeometry::upload(
                Look {
                    vertex: include_str!("forest/ground.vert"),
                    fragment: include_str!("forest/ground.frag"),
                    attributes: &[
                        VertexAttribute::new("position", VertexFormat::Float3),
                        VertexAttribute::new("color", VertexFormat::Float4),
                    ],
                    cutout: None,
                },
                b.finish().into_iter().map(ground_chunk).collect(),
            ),
            conifers,
            sky,
            water,
            water_mesh,
        }
    }

    pub fn draw(&self, t: f32) {
        clear_background(Color::new(0.04, 0.07, 0.12, 1.));
        self.sky.set_uniform("Time", t);
        self.sky.set_uniform(
            "Resolution",
            vec2(screen_width(), screen_height()) * screen_dpi_scale(),
        );
        gl_use_material(&self.sky);
        draw_rectangle(0., 0., screen_width(), screen_height(), WHITE);
        gl_use_default_material();
        let camera = Camera3D {
            position: EYE + vec3(0.18 * (t * 0.022).sin(), 0.06 * (t * 0.018).sin(), 0.),
            target: vec3(0., 3.7, -24.),
            up: vec3(0., 1., 0.),
            fovy: 52.,
            z_near: 0.1,
            z_far: 170.,
            ..Default::default()
        };
        set_camera(&camera);
        let matrix = macroquad::camera::Camera::matrix(&camera);
        self.conifers.draw(matrix);
        self.ground.draw(matrix);
        self.water.set_uniform("Time", t);
        gl_use_material(&self.water);
        draw_mesh(&self.water_mesh);
        gl_use_default_material();
        if let Some(progress) = lull::elk_progress(t) {
            self.elk(progress, t);
        }
        set_default_camera();
        for i in 0..150u32 {
            let depth = 0.3 + hash(i * 5 + 1) * 0.7;
            let x = (hash(i * 5 + 2) * screen_width()
                + t * (5. + depth * 11.)
                + (t * 0.22 + i as f32).sin() * 16.)
                .rem_euclid(screen_width());
            let y = (hash(i * 5 + 3) * screen_height() + t * (10. + depth * 17.))
                .rem_euclid(screen_height());
            draw_circle(
                x,
                y,
                (0.5 + depth) * screen_height() / 1080.,
                Color::new(0.75, 0.87, 1., 0.20 + depth * 0.35),
            );
        }
    }
    fn elk(&self, p: f32, t: f32) {
        let x = -7. + 14. * p;
        let z = -37.;
        let y = ground(x, z).max(0.0);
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
        for mesh in animal.finish() {
            draw_mesh(&mesh);
        }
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
