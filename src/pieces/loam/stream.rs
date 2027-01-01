//! The creek, which runs live: how fast it goes where, the waves on it, and its skin as it is seen.
use super::ground::{half_width, height, level, place_of, FALLS, REACH};
use super::light::{LIGHT, LIGHT_FLOATS};
use super::shape::Shape;
use super::Plate;
use crate::gpu::{self, uniforms, Canvas, Mesh, Numbers, Program, Shader};
use lull::noise::{mix, noise, smoothstep};
use lull::rest;
use macroquad::miniquad::*;
use macroquad::prelude::Vec3;

/// Cells across the creek and along it.
pub const CELLS: (usize, usize) = (128, 1024);
/// Decimetres per second squared.
const GRAVITY: f32 = 98.;
/// Turns to a frame: one carries the water on, and in the others its waves run, which need shorter
/// steps than a frame.
const STEPS: usize = 4;
pub const DROPS: usize = 4;

/// A stone in or by the water: where its middle is and how big it is.
pub type Stone = (Vec3, f32);

/// How the water runs when the creek carries so much of it: across, along, how deep it is, and
/// how much it is stirred. Along is told toward the eye.
pub async fn run(stones: Vec<Stone>, full: f32) -> Vec<f32> {
    let (n, m) = (CELLS.0 / 2, CELLS.1 / 2);
    let (from, to) = REACH;
    let long = (to - from) / m as f32;
    let away = |j: usize| from + (j as f32 + 0.5) * long;
    let wide = |j: usize| 2. * half_width(away(j)) / n as f32;
    let mut deep = vec![0_f32; n * m];
    for j in 0..m {
        if j % 16 == 0 {
            rest().await;
        }
        let a = away(j);
        let surface = level(a);
        for i in 0..n {
            let (x, _) = place_of((i as f32 + 0.5) / n as f32, (j as f32 + 0.5) / m as f32);
            deep[j * n + i] = surface - height(x, a);
        }
    }
    for (at, size) in stones {
        let reach = 0.85 * size;
        for j in 0..m {
            let dz = away(j) + at.z;
            if dz.abs() > reach {
                continue;
            }
            for i in 0..n {
                let (x, _) = place_of((i as f32 + 0.5) / n as f32, (j as f32 + 0.5) / m as f32);
                let r = ((x - at.x).powi(2) + dz * dz).sqrt() / reach;
                if r < 1. {
                    let top = at.y + 0.58 * size * (1. - r * r).sqrt();
                    let cell = &mut deep[j * n + i];
                    *cell = cell.min(level(away(j)) - top);
                }
            }
        }
    }
    rest().await;
    // What flows between a point and the bank, which is least hindered where it is deep.
    let across = n + 1;
    let mut between: Vec<f32> = (0..across * (m + 1))
        .map(|k| (k % across) as f32 / n as f32)
        .collect();
    let hindered: Vec<f32> = deep
        .iter()
        .map(|deep| 1. / deep.max(0.012).powf(1.6))
        .collect();
    let hinder = |i: usize, j: usize| hindered[j.min(m - 1) * n + i.min(n - 1)];
    for turn in 0..260 {
        for j in 0..=m {
            for i in 1..n {
                if (i + j + turn) % 2 == 0 {
                    continue;
                }
                let k = j * across + i;
                let w = wide(j.min(m - 1));
                let (below, above) = (j.saturating_sub(1), j.min(m - 1));
                let left = (hinder(i - 1, below) + hinder(i - 1, above)) / (w * w);
                let right = (hinder(i, below) + hinder(i, above)) / (w * w);
                let down = (hinder(i - 1, below) + hinder(i, below)) / (long * long);
                let up = (hinder(i - 1, above) + hinder(i, above)) / (long * long);
                let nearer = between[if j == 0 { k + across } else { k - across }];
                let farther = between[if j == m { k - across } else { k + across }];
                let sum =
                    left * between[k - 1] + right * between[k + 1] + down * nearer + up * farther;
                between[k] += 1.75 * (sum / (left + right + down + up) - between[k]);
            }
        }
        rest().await;
    }
    let carried = 0.35 + 1.25 * full;
    let mut cells = Vec::with_capacity(CELLS.0 * CELLS.1 * 4);
    let speeds: Vec<[f32; 2]> = (0..n * m)
        .map(|k| {
            let (i, j) = (k % n, k / n);
            let at = |i: usize, j: usize| between[j * across + i];
            let depth = deep[k].max(0.05);
            let along = (at(i + 1, j) + at(i + 1, j + 1) - at(i, j) - at(i, j + 1)) * 0.5 / wide(j);
            let over = (at(i, j + 1) + at(i + 1, j + 1) - at(i, j) - at(i + 1, j)) * 0.5 / long;
            let wet = smoothstep(-0.02, 0.05, deep[k]);
            [over, along].map(|v| (v * carried / depth).clamp(-7., 7.) * wet)
        })
        .collect();
    for j in 0..CELLS.1 {
        for i in 0..CELLS.0 {
            // Between four of the coarser cells it was worked out in.
            let between = |i: usize, most: usize| {
                let at = ((i as f32 + 0.5) / 2. - 0.5).clamp(0., most as f32 - 1.);
                (at as usize, (at as usize + 1).min(most - 1), at.fract())
            };
            let ((l, r, u), (near, far, v)) = (between(i, n), between(j, m));
            let smooth = |of: &dyn Fn(usize) -> f32| {
                let row = |j: usize| mix(of(j * n + l), of(j * n + r), u);
                mix(row(near), row(far), v)
            };
            let a = from + (j as f32 + 0.5) * long / 2.;
            let [over, along] = [0, 1].map(|way| smooth(&|k| speeds[k][way]));
            let deep = smooth(&|k| deep[k]);
            let speed = over.hypot(along);
            // Where it lands from a fall, and where it hurries over what is just beneath it.
            let falls: f32 = FALLS
                .iter()
                .map(|(at, _, _)| (-((a - (at - 0.22)) / 0.30).powi(2)).exp())
                .sum();
            let hurried = smoothstep(1.6, 5., speed) * smoothstep(0.30, 0.05, deep);
            let stirred = (falls * smoothstep(0.02, 0.10, deep)
                + 0.45 * hurried
                + 0.03 * noise(i as f32 * 0.2, j as f32 * 0.2))
            .min(1.);
            cells.extend([over, along, deep, stirred]);
        }
        if j % 16 == 0 {
            rest().await;
        }
    }
    cells
}

/// A drop, or whatever else strikes the water: where in the cells, in 0..1 each, and how hard.
pub type Struck = [f32; 3];

pub struct Stream {
    skin: Mesh,
    square: Mesh,
    told: Numbers,
    /// Across, along, depth and stir, smooth between cells: as it is, and one to draw on.
    flows: [Canvas; 2],
    states: [Canvas; 2],
    step: Program,
    skin_program: Program,
    sunned: Program,
    lens: Program,
    mix: Program,
    /// The stop whose cells were told last.
    told_of: Option<u64>,
    turns: u32,
}

/// A canvas for its skin and one for the sun.
pub type Waters = [Canvas; 2];

/// What the skin's shader is told besides the view.
pub const TOLD: usize = super::VIEW_FLOATS + LIGHT_FLOATS + 6;

impl Stream {
    pub fn new(water: &Shape, common: &str) -> Self {
        let cells = (CELLS.0 as u32, CELLS.1 as u32);
        let mut vertices = Vec::new();
        for point in &water.points {
            vertices.extend(point.at.to_array());
            vertices.extend(point.normal.to_array());
            vertices.extend([point.on[0], point.on[1], half_width(-point.at.z)]);
        }
        // Nearest last, over what is behind it.
        let indices: Vec<u16> = water
            .faces
            .iter()
            .rev()
            .flat_map(|(face, _)| face.map(|i| i as u16))
            .collect();
        let square = [VertexAttribute::new("position", VertexFormat::Float2)];
        let still = PipelineParams::default();
        let across = include_str!("square.vert");
        let step = format!(
            "#version 100\nprecision highp float;\nconst vec2 CELLS=vec2({:?},{:?});\nconst float LONG={:?};\nconst float GRAVITY={GRAVITY:?};\nconst float STEP={:?};\n{}",
            CELLS.0 as f32, CELLS.1 as f32, REACH.1 - REACH.0, 1. / 60. / (STEPS - 1) as f32, include_str!("waves.frag")
        );
        let fallen: Vec<_> = FALLS
            .iter()
            .map(|(at, run, _)| {
                format!(
                    "clamp((away-{at:?})/{run:?},0.0,1.0)*step(away,{:?})",
                    at + 2. * run
                )
            })
            .collect();
        let fallen = fallen.join("+");
        let plunges: Vec<_> = FALLS
            .iter()
            .map(|(at, ..)| {
                format!(
                    "smoothstep({:?},{:?},away)*step(away,{:?})",
                    at - 1.,
                    at - 0.05,
                    at + 0.12
                )
            })
            .collect();
        let plunges = plunges.join("+");
        let skin = format!(
            "#version 100\nprecision highp float;\nconst vec2 CELLS=vec2({:?},{:?});\nconst float LONG={:?};\nconst float GRAVITY={GRAVITY:?};\n{common}// From 0 at the foot of a fall to 1 at its lip, by how far away it is.\nfloat fallen(float away) {{ return {}; }}\n// How near before the foot of one.\nfloat plunge(float away) {{ return {}; }}\n{}",
            CELLS.0 as f32, CELLS.1 as f32, REACH.1 - REACH.0, fallen, plunges, include_str!("stream.frag")
        );
        let mut told = super::VIEW.to_vec();
        told.extend(LIGHT);
        told.extend([
            ("Sway", UniformType::Float4),
            ("Time", UniformType::Float1),
            ("Ice", UniformType::Float1),
        ]);
        Self {
            skin: Mesh::new(&vertices, &indices),
            square: Mesh::square(),
            told: Numbers::new(cells.0, cells.1),
            flows: std::array::from_fn(|_| Canvas::of_light(cells)),
            states: std::array::from_fn(|_| {
                let canvas = Canvas::of_light(cells);
                canvas.begin(Some([0.; 4]));
                gpu::end();
                canvas
            }),
            step: Program::new(Shader {
                vertex: across,
                fragment: &step,
                attributes: &square,
                instanced: false,
                uniforms: &[
                    ("Drops", UniformType::Float4),
                    ("Drops1", UniformType::Float4),
                    ("Drops2", UniformType::Float4),
                    ("Drops3", UniformType::Float4),
                    ("Jump", UniformType::Float4),
                    ("Wide", UniformType::Float1),
                ],
                textures: &["State", "Flow", "Grain"],
                params: still,
            }),
            skin_program: Program::new(Shader {
                vertex: include_str!("stream.vert"),
                fragment: &skin,
                attributes: &[
                    VertexAttribute::new("position", VertexFormat::Float3),
                    VertexAttribute::new("normal", VertexFormat::Float3),
                    VertexAttribute::new("on", VertexFormat::Float3),
                ],
                instanced: false,
                uniforms: &told,
                textures: &["State", "Flow", "BedSky", "BedLit", "Mirror", "Dapples", "Grain"],
                params: PipelineParams {
                    color_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::One,
                        BlendFactor::Zero,
                    )),
                    alpha_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::Zero,
                        BlendFactor::One,
                    )),
                    ..Default::default()
                },
            }),
            sunned: Program::new(Shader {
                vertex: across,
                fragment: &format!(
                    "#version 100\nprecision highp float;\n{common}{}",
                    include_str!("sunned.frag")
                ),
                attributes: &square,
                instanced: false,
                uniforms: &told,
                textures: &["Lit", "Dapples", "Grain"],
                params: still,
            }),
            lens: Program::new(Shader {
                vertex: across,
                fragment: &format!(
                    "#version 100\nprecision highp float;\n{}{}",
                    include_str!("depth.glsl"),
                    include_str!("lens.frag")
                ),
                attributes: &square,
                instanced: false,
                uniforms: &super::VIEW,
                textures: &["Lit", "Stream"],
                params: still,
            }),
            mix: Program::new(Shader {
                vertex: across,
                fragment: "#version 100\nprecision highp float;\nvarying vec2 At;\nuniform highp sampler2D From;\nuniform highp sampler2D Was;\nuniform float Share;\nvoid main() { gl_FragColor=mix(texture2D(Was,At),texture2D(From,At),Share); }",
                attributes: &square,
                instanced: false,
                uniforms: &[("Share", UniformType::Float1)],
                textures: &["From", "Was"],
                params: still,
            }),
            told_of: None,
            turns: 0,
        }
    }

    /// Lets it change little by little into another run of water.
    pub fn turn(&mut self, to: &Plate, share: f32) {
        if self.told_of != Some(to.stop) {
            self.told.fill(0, &to.cells);
            self.told_of = Some(to.stop);
        }
        self.flows[1].begin(None);
        let both = [self.told.texture, self.flows[0].texture];
        self.mix.draw(&self.square, &both, &[share.min(1.)], 1);
        gpu::end();
        self.flows.swap(0, 1);
    }

    /// Carries the waves on by a sixtieth of a second so many times.
    pub fn flow_on(&mut self, times: usize, drops: &[Struck], grain: TextureId) {
        for turn in 0..times * STEPS {
            self.turns = (self.turns + 1) % 100_003;
            let mut struck = [[0_f32; 4]; DROPS];
            if turn == 0 {
                for (place, [u, v, hard]) in struck.iter_mut().zip(drops) {
                    *place = [*u, *v, *hard, 0.];
                }
            }
            let chance = |k| lull::loam_state::chance(self.turns as u64, k);
            let carries = (turn % STEPS == 0) as u32 as f32;
            let told: [f32; 21] = uniforms(&[
                &struck.concat(),
                &[chance(1), chance(2), carries, chance(3)],
                &[2. * half_width(14.)],
            ]);
            self.states[1].begin(None);
            self.step.draw(
                &self.square,
                &[self.states[0].texture, self.flows[0].texture, grain],
                &told,
                1,
            );
            gpu::end();
            self.states.swap(0, 1);
        }
    }

    /// Its skin, as light, on a canvas the size of the picture, with the sun on all else in its alpha,
    /// and on another that sun as the lens shows it.
    pub fn draw(
        &self,
        [to, lens]: &Waters,
        [lit, bed_sky, bed_lit, mirror]: [TextureId; 4],
        [dapples, grain]: [TextureId; 2],
        told: &[f32; TOLD],
    ) {
        to.begin(None);
        self.sunned
            .draw(&self.square, &[lit, dapples, grain], told, 1);
        let seen = [
            self.states[0].texture,
            self.flows[0].texture,
            bed_sky,
            bed_lit,
            mirror,
            dapples,
            grain,
        ];
        self.skin_program.draw(&self.skin, &seen, told, 1);
        gpu::end();
        lens.begin(None);
        self.lens.draw(
            &self.square,
            &[lit, to.texture],
            &uniforms::<{ super::VIEW_FLOATS }>(&[&told[..super::VIEW_FLOATS]]),
            1,
        );
        gpu::end();
    }
}
