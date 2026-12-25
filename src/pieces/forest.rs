use macroquad::prelude::*;
use std::f32::consts::TAU;

pub struct Forest {
    geometry: crate::geometry::StaticGeometry,
    sky: Material,
    water: Material,
    water_mesh: Mesh,
}

fn hash(n: u32) -> f32 {
    let mut x = n.wrapping_mul(747796405).wrapping_add(2891336453);
    x = ((x >> ((x >> 28) + 4)) ^ x).wrapping_mul(277803737);
    ((x >> 22) ^ x) as f32 / u32::MAX as f32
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

fn trees() -> impl Iterator<Item = (u32, Vec3, f32)> {
    (0..235u32).filter_map(|i| {
        let z = 9.0 - hash(i * 9 + 1) * 112.0;
        let x = (hash(i * 9 + 2) - 0.5) * 110.0;
        if (x - stream(z)).abs() < 4.4 || (z > 0. && x.abs() < 7.) {
            None
        } else {
            Some((i, vec3(x, ground(x, z), z), 5.0 + hash(i * 9 + 3) * 10.0))
        }
    })
}

struct Builder {
    meshes: Vec<Mesh>,
    current: Mesh,
    trees: Vec<(u32, Vec3, f32)>,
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
        let light = 0.38 + 0.62 * normal.dot(vec3(0.3, 0.72, -0.63)).abs();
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
            let light = 0.30 + 0.70 * normal.dot(vec3(0.3, 0.72, -0.63)).max(0.0);
            let mut shade: f32 = 1.0;
            for &(_, tree, height) in &self.trees {
                let delta = p - tree;
                let along = delta.x * -0.43 + delta.z * 0.90;
                let across = (delta.x * 0.90 + delta.z * 0.43).abs();
                let reach = height * 0.96;
                if along > 0.0 && along < reach {
                    let width = (height * 0.22 * (1.0 - along / reach)).max(0.12);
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
                    let light = 0.35 + 0.65 * normal.dot(vec3(0.3, 0.72, -0.63)).max(0.0);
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

impl Forest {
    pub fn soundscape(&self) -> Vec<u8> {
        lull::forest_audio::forest_wav()
    }

    pub fn new() -> Self {
        let mut b = Builder::new();
        b.trees = trees().collect();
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
        for (i, origin, height) in trees() {
            let z = origin.z;
            for side in 0..7 {
                let angle = side as f32 * TAU / 7.0;
                let next = (side + 1) as f32 * TAU / 7.0;
                let radius = 0.12 + height * 0.008;
                let a = origin + vec3(angle.cos(), 0., angle.sin()) * radius;
                let b0 = origin + vec3(next.cos(), 0., next.sin()) * radius;
                let top = origin + vec3(0., height, 0.);
                b.tri(a, b0, top, vec3(0.10, 0.13, 0.16));
            }
            let tiers = if z < -35. { 8 } else { 12 };
            let twigs = if z < -35. { 3 } else { 6 };
            for tier in 0..tiers {
                let frac = tier as f32 / tiers as f32;
                let y =
                    height * (0.14 + frac * 0.84) + (hash(i * 37 + tier) - 0.5) * height * 0.045;
                let crown = 0.14 + hash(i + 71) * 0.15;
                let radius = height * crown * (1. - frac).powf(0.65 + hash(i + 56) * 0.65);
                for arm in 0..7 {
                    if hash(i * 117 + tier * 7 + arm) < 0.19 {
                        continue;
                    }
                    let angle = arm as f32 / 7. * TAU + tier as f32 * 1.71 + hash(i + 13) * TAU;
                    let angle = angle + (hash(i * 19 + tier * 7 + arm) - 0.5) * 0.35;
                    let radius = radius * (0.75 + hash(i * 31 + tier * 11 + arm) * 0.45);
                    let radial = vec3(angle.cos(), 0., angle.sin());
                    let side = vec3(-angle.sin(), 0., angle.cos());
                    let root = origin + vec3(0., y, 0.);
                    let tip = root
                        + radial * radius
                        + vec3(0., -(0.18 + hash(i + tier) * 0.3) * radius, 0.);
                    b.branch(root, tip, 0.07, vec3(0.08, 0.12, 0.15));
                    for twig in 0..twigs {
                        let q = (twig as f32 + 0.4) / twigs as f32;
                        let center = root.lerp(tip, q) + vec3(0., 0.10 * (q * 3.).sin(), 0.);
                        let width = radius * 0.27 * (1. - q) + 0.04;
                        for sign in [-1., 1.] {
                            let end = center
                                + side * width * sign
                                + radial * radius * 0.22
                                + vec3(0., -0.1, 0.);
                            let foliage =
                                vec3(0.055, 0.12, 0.14) * (0.8 + hash(i + tier * 7 + twig) * 0.4);
                            b.branch(center, end, 0.035, foliage);
                            let needles = if z > -15.0 { 5 } else { 2 };
                            for needle in 0..needles {
                                let along = (needle as f32 + 0.3) / needles as f32;
                                let stem = center.lerp(end, along);
                                let length = 0.12 + 0.08 * hash(i + needle + twig * 13);
                                for fan in 0..2 {
                                    let angle = fan as f32 * 2.1 + twig as f32;
                                    let tip = stem
                                        + radial * length
                                        + vec3(0., angle.sin() * length, 0.)
                                        + side * angle.cos() * length;
                                    b.tri(
                                        stem - radial * 0.012,
                                        tip,
                                        stem + radial * 0.028,
                                        foliage * 1.35,
                                    );
                                }
                            }
                            if (twig + tier + arm) % 3 != 0 {
                                let snow = vec3(0.56, 0.67, 0.77) * (0.75 + 0.25 * hash(i + twig));
                                let a = center + vec3(0., 0.09, 0.);
                                let tip = end.lerp(center, 0.18) + vec3(0., 0.06, 0.);
                                let mid = a.lerp(tip, 0.45) + vec3(0., 0.07, 0.);
                                let width = radial * (0.055 + 0.05 * (1.0 - q));
                                b.tri(a, mid - width, tip, snow);
                                b.tri(a, tip, mid + width, snow);
                                b.tri(a, mid + width, mid + vec3(0., 0.07, 0.), snow);
                                b.tri(mid + width, tip, mid + vec3(0., 0.07, 0.), snow);
                            }
                        }
                    }
                }
            }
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
            geometry: crate::geometry::StaticGeometry::upload(b.finish()),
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
            position: vec3(
                0.18 * (t * 0.022).sin(),
                3.8 + 0.06 * (t * 0.018).sin(),
                14.,
            ),
            target: vec3(0., 3.7, -24.),
            up: vec3(0., 1., 0.),
            fovy: 52.,
            z_near: 0.1,
            z_far: 170.,
            ..Default::default()
        };
        set_camera(&camera);
        self.geometry
            .draw(macroquad::camera::Camera::matrix(&camera));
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
