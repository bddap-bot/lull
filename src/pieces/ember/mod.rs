use super::soundscape::Soundscape;
use crate::gpu::{self, uniforms, Canvas, Mesh, Program, Shader};
use lull::ember_audio::{loudness, voices, Score, Voice};
use lull::ember_state::{
    self as state, blaze, ground, turned, Smoke, Sparks, Strewn, CELLS, FIRE, FLAMES, LENGTH,
    RADIUS, SPARKS, STAGES, STEPS,
};
use macroquad::miniquad::*;
use macroquad::prelude::{screen_dpi_scale, screen_height, screen_width, vec3, Vec3};
use std::f32::consts::PI;

/// Seconds the smoke has had to climb before anyone looks.
const LIT_FOR: f64 = 420.;
/// Strokes offered a second at each size, and their length in picture heights.
const BRUSHES: [(f32, f32); 6] = [
    (1200., 0.074),
    (5200., 0.050),
    (26000., 0.024),
    (60000., 0.0125),
    (110000., 0.0068),
    (110000., 0.0042),
];
/// What a stroke is told: its place, two chances, and its length.
const STROKE: usize = 5;
/// Seconds in which the bare canvas is first covered.
const LAYING_IN: f64 = 2.2;
const MOST: usize = 16000;

const VIEW: [(&str, UniformType); 8] = [
    ("Eye", UniformType::Float3),
    ("Right", UniformType::Float3),
    ("Up", UniformType::Float3),
    ("Ahead", UniformType::Float3),
    ("Lens", UniformType::Float2),
    ("Flow", UniformType::Float4),
    ("Blaze", UniformType::Float1),
    ("Turned", UniformType::Float1),
];
const VIEW_FLOATS: usize = 20;

struct Easel {
    /// The scene as light, and the picture wanted of it.
    ground: Canvas,
    air: Canvas,
    motif: Canvas,
    incident: Option<Canvas>,
    guide: Canvas,
    /// The motif blurred, for brushes too broad to see its details.
    soft: Canvas,
    before: Canvas,
    painting: Canvas,
    /// The motif as it was where each place was last painted, and that a frame ago.
    notes: Canvas,
    noted: Canvas,
    begun: f64,
}
impl Easel {
    fn new((w, h): (u32, u32), begun: f64) -> Self {
        let canvas =
            |by: u32, filter| Canvas::new(((w / by).max(1), (h / by).max(1)), filter, false);
        let half = h.div_ceil(1080).max(1) * 2;
        Self {
            ground: Canvas::new(
                ((w / half).max(1), (h / half).max(1)),
                FilterMode::Nearest,
                true,
            ),
            air: canvas(half, FilterMode::Linear),
            incident: None,
            motif: canvas(half, FilterMode::Linear),
            guide: canvas(half * 2, FilterMode::Linear),
            soft: canvas(half * 4, FilterMode::Linear),
            before: canvas(half * 2, FilterMode::Linear),
            // Texel for texel the motif's, so that what is still differs by nothing.
            notes: canvas(half, FilterMode::Linear),
            noted: canvas(half, FilterMode::Linear),
            painting: Canvas::new((w, h), FilterMode::Linear, false),
            begun,
        }
    }
}

pub struct Ember {
    seconds: f64,
    smoke: Smoke,
    smoked: f64,
    stage: usize,
    sparks: Sparks,
    flakes: Mesh,
    spark: Program,
    smoke_texture: TextureId,
    grain: TextureId,
    weave: TextureId,
    palette: TextureId,
    bristles: TextureId,
    land: Vec<Mesh>,
    pines: Vec<(Mesh, usize)>,
    square: Mesh,
    strokes: Mesh,
    grounds: Program,
    trees: Program,
    air: Program,
    water: Program,
    incident: Program,
    guide: Program,
    soft: Program,
    stroke: Program,
    note: Program,
    copy: Program,
    finish: Program,
    easel: Option<Easel>,
    strewn: Strewn,
    owed: [f64; BRUSHES.len()],
    score: Score,
    sound: Soundscape<Voice>,
}

fn land() -> Vec<Mesh> {
    let mut vertices: Vec<[f32; 7]> = vec![];
    const ACROSS: usize = 321;
    const ALONG: usize = 220;
    // Nearer than the lowest corner of a very wide window sees.
    const NEAREST: f32 = 9.;
    let around = |i: usize| {
        let s = i as f32 / (ACROSS - 1) as f32 * 2. - 1.;
        PI * RADIUS * (0.28 * s + 0.72 * s * s * s)
    };
    let along = |j: usize| NEAREST + (LENGTH - NEAREST) * (j as f32 / (ALONG - 1) as f32).powf(2.1);
    for j in 0..ALONG {
        for i in 0..ACROSS {
            let (u, z) = (around(i), along(j));
            let e = 1.5 + z * 0.006;
            let slope =
                |du: f32, dz: f32| (ground(u + du, z + dz) - ground(u - du, z - dz)) / (2. * e);
            let n = vec3(-slope(e, 0.), 1., -slope(0., e)).normalize();
            let wood = lull::noise::fractal(u / 130. + 70., z / 130., 3);
            vertices.push([u, ground(u, z), z, n.x, n.y, n.z, wood]);
        }
    }
    let mut chunks = vec![];
    crate::geometry::sheet(&mut chunks, &vertices, ACROSS);
    let water: Vec<[f32; 7]> = vertices
        .iter()
        .map(|v| [v[0], 0., v[2], 0., 1., 0., -1.])
        .collect();
    crate::geometry::sheet(&mut chunks, &water, ACROSS);
    // The end wall, from the foot of the cliffs in to the window.
    const RINGS: usize = 60;
    let mut wall: Vec<[f32; 7]> = vec![];
    for j in 0..RINGS {
        let height = 600. * j as f32 / (RINGS - 1) as f32;
        for i in 0..ACROSS {
            let u = (i as f32 / (ACROSS - 1) as f32 * 2. - 1.) * PI * RADIUS;
            let (s, c) = (u / RADIUS).sin_cos();
            let crag = lull::noise::fractal(s * 9. + 20., c * 9. + height / 190., 5);
            let scree = 620. * (-height / 170.).exp();
            let out = (scree + 260. * crag) * (1. - lull::noise::smoothstep(430., 575., height));
            wall.push([u, height, LENGTH - out, 0., 0.25, -0.97, -2.]);
        }
    }
    crate::geometry::sheet(&mut chunks, &wall, ACROSS);
    chunks
        .iter()
        .map(|chunk| Mesh::new(&chunk.vertices, &chunk.indices))
        .collect()
}

/// A pine a unit tall: a trunk and whorls of drooping boughs. A bare one has only the wood.
fn pine(whorls: usize, boughs: usize, bare: bool) -> (Vec<f32>, Vec<u16>) {
    let (mut vertices, mut indices) = (vec![], vec![]);
    let mut triangle = |corners: [Vec3; 3], out: Vec3| {
        for corner in corners {
            indices.push((vertices.len() / 6) as u16);
            vertices.extend(corner.to_array());
            vertices.extend(out.normalize().to_array());
        }
    };
    let trunk = if bare { 0.022 } else { 0.014 };
    for i in 0..3 {
        let at = |k: usize| {
            let a = k as f32 * PI * 2. / 3.;
            vec3(a.cos(), 0., a.sin())
        };
        let (a, b) = (at(i), at(i + 1));
        triangle([a * trunk, b * trunk, vec3(0., 0.97, 0.)], a + b);
    }
    for whorl in 0..whorls {
        let t = (whorl as f32 + 0.4) / whorls as f32;
        for bough in 0..boughs {
            let random = |k: i32| lull::noise::hash((whorl * 31 + bough) as i32, k);
            let a = (bough as f32 + random(1) * 0.8 + whorl as f32 * 0.5) / boughs as f32 * 2. * PI;
            let out = vec3(a.cos(), 0., a.sin());
            let side = vec3(-out.z, 0., out.x);
            let top = 0.12 + 0.86 * t + 0.035 * random(2);
            let long = (0.205 * (1. - t).powf(0.8) + 0.018) * (0.62 + 0.6 * random(3));
            let root = vec3(0., top, 0.);
            if bare {
                let tip = root + out * long * 0.8 + vec3(0., long * (random(4) - 0.2), 0.);
                triangle([root, root - vec3(0., 0.014, 0.), tip], side);
                continue;
            }
            let droop = long * (0.55 + 0.35 * random(4)) * (1.1 - 0.6 * t);
            let tip = root + out * long - vec3(0., droop, 0.);
            let middle = root + out * long * 0.62 - vec3(0., droop * 0.48, 0.);
            let wide = long * (0.30 + 0.16 * random(5));
            let (left, right) = (middle - side * wide, middle + side * wide);
            let hang = vec3(0., long * 0.20, 0.);
            let up = out * 0.6 + vec3(0., 0.8, 0.);
            triangle([root, left - hang, tip], up - side * 0.7);
            triangle([root, tip, right - hang], up + side * 0.7);
        }
    }
    (vertices, indices)
}

fn pines() -> Vec<(Mesh, usize)> {
    let all = state::pines();
    let far = |pine: &state::Pine| !pine.burnt && pine.at[1] > 1000.;
    let near = |pine: &state::Pine| !pine.burnt && pine.at[1] < 200.;
    let bare = |pine: &state::Pine| pine.burnt;
    type Kind<'a> = (&'a dyn Fn(&state::Pine) -> bool, (Vec<f32>, Vec<u16>));
    let kinds: [Kind; 4] = [
        (&near, pine(26, 11, false)),
        (
            &|pine| !far(pine) && !near(pine) && !bare(pine),
            pine(9, 6, false),
        ),
        (&far, pine(5, 5, false)),
        (&bare, pine(9, 4, true)),
    ];
    kinds
        .into_iter()
        .map(|(is, (vertices, indices))| {
            let stands: Vec<f32> = all
                .iter()
                .filter(|pine| is(pine))
                .flat_map(|pine| {
                    let burnt = if pine.burnt { 1. } else { 0. };
                    [
                        pine.at[0],
                        pine.foot - 0.4,
                        pine.at[1],
                        0.,
                        pine.height,
                        pine.seed,
                        burnt,
                    ]
                })
                .collect();
            let mesh = Mesh::new(&vertices, &indices).with_instances(stands.len());
            mesh.place(&stands);
            (mesh, stands.len() / 7)
        })
        .collect()
}

fn solid() -> PipelineParams {
    PipelineParams {
        depth_test: Comparison::LessOrEqual,
        depth_write: true,
        ..Default::default()
    }
}

impl super::Place for Ember {
    async fn open() -> Self {
        Self::new(crate::device_rate(), crate::epoch() as u32)
    }
    fn frame(&mut self, _: f64, heard: bool) {
        self.draw(macroquad::prelude::get_frame_time(), heard);
    }
    fn hush(&mut self) {
        Self::hush(self);
    }
}
impl Ember {
    /// Each seed strews the cracks differently.
    pub fn new(sound_rate: u32, seed: u32) -> Self {
        let common = include_str!("common.glsl");
        let (sin, cos) = (FIRE[0] / RADIUS).sin_cos();
        let fire = [RADIUS * sin, RADIUS - (RADIUS - FLAMES) * cos, FIRE[1]];
        let world = format!(
            "#version 100
precision highp float;
const float R={RADIUS:?};
const float LENGTH={LENGTH:?};
const vec3 FIRE=vec3({:?},{:?},{:?});
",
            fire[0], fire[1], fire[2]
        );
        let with = |source: &str| format!("{world}{common}{source}");
        let alone = |source: &str| format!("#version 100\n{source}");
        let whole = alone(include_str!("screen.vert"));
        let square = [VertexAttribute::new("position", VertexFormat::Float2)];
        let over = |fragment: &str, uniforms: &[(&str, UniformType)], textures: &[&str]| {
            Program::new(Shader {
                vertex: &whole,
                fragment,
                attributes: &square,
                instanced: false,
                uniforms,
                textures,
                params: Default::default(),
            })
        };
        let strokes = |fragment: &str, more: &[&str]| {
            Program::new(Shader {
                vertex: &alone(include_str!("stroke.vert")),
                fragment: &alone(fragment),
                attributes: &[
                    VertexAttribute::new("position", VertexFormat::Float2),
                    VertexAttribute::with_buffer("place", VertexFormat::Float4, 1),
                    VertexAttribute::with_buffer("brush", VertexFormat::Float1, 1),
                ],
                instanced: true,
                uniforms: &[
                    ("Shape", UniformType::Float2),
                    ("Fresh", UniformType::Float1),
                ],
                textures: &[&["Motif", "Guide", "Before", "Soft", "Noted"], more].concat(),
                params: Default::default(),
            })
        };
        let ground = with(include_str!("ground.frag"));
        let texture = |size, texels: &[u8], filter, wrap| gpu::texture(size, texels, filter, wrap);
        let steps = STEPS as u32;
        Self {
            seconds: 0.,
            smoke: Smoke::default(),
            smoked: -LIT_FOR,
            stage: 0,
            sparks: Sparks::default(),
            flakes: Mesh::square().with_instances(SPARKS * 4),
            spark: Program::new(Shader {
                vertex: &with(include_str!("spark.vert")),
                fragment: &with(include_str!("spark.frag")),
                attributes: &[
                    VertexAttribute::new("position", VertexFormat::Float2),
                    VertexAttribute::with_buffer("spark", VertexFormat::Float4, 1),
                ],
                instanced: true,
                uniforms: &VIEW,
                textures: &[],
                params: PipelineParams {
                    color_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::Value(BlendValue::SourceAlpha),
                        BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                    )),
                    // Alpha holds the way of the strokes.
                    color_write: (true, true, true, false),
                    ..Default::default()
                },
            }),
            smoke_texture: texture(
                (CELLS as u32, CELLS as u32),
                &Smoke::default().texels(),
                FilterMode::Linear,
                TextureWrap::Clamp,
            ),
            grain: texture(
                (256, 256),
                &lull::noise::grain(),
                FilterMode::Linear,
                TextureWrap::Repeat,
            ),
            weave: texture(
                (256, 256),
                &state::weave(),
                FilterMode::Linear,
                TextureWrap::Repeat,
            ),
            palette: texture(
                (steps * steps, steps),
                &state::palette(),
                FilterMode::Linear,
                TextureWrap::Clamp,
            ),
            bristles: texture(
                (256, 64),
                &state::bristles(),
                FilterMode::Linear,
                TextureWrap::Repeat,
            ),
            land: land(),
            pines: pines(),
            square: Mesh::square(),
            strokes: Mesh::square().with_instances(MOST * STROKE),
            grounds: Program::new(Shader {
                vertex: &with(include_str!("ground.vert")),
                fragment: &ground,
                attributes: &[
                    VertexAttribute::new("place", VertexFormat::Float3),
                    VertexAttribute::new("normal", VertexFormat::Float3),
                    VertexAttribute::new("wood", VertexFormat::Float1),
                ],
                instanced: false,
                uniforms: &VIEW,
                textures: &["Grain"],
                params: solid(),
            }),
            trees: Program::new(Shader {
                vertex: &with(include_str!("pine.vert")),
                fragment: &ground,
                attributes: &[
                    VertexAttribute::new("position", VertexFormat::Float3),
                    VertexAttribute::new("normal", VertexFormat::Float3),
                    VertexAttribute::with_buffer("stand", VertexFormat::Float4, 1),
                    VertexAttribute::with_buffer("kind", VertexFormat::Float3, 1),
                ],
                instanced: true,
                uniforms: &VIEW,
                textures: &["Grain"],
                params: solid(),
            }),
            air: over(
                &with(include_str!("air.frag")),
                &[&VIEW[..], &[("Halo", UniformType::Float1)]].concat(),
                &["Ground", "Smoke", "Grain"],
            ),
            incident: over(
                &with(concat!("#define INCIDENT\n", include_str!("water.frag"))),
                &VIEW,
                &["Ground", "Air", "Palette", "Grain"],
            ),
            water: over(
                &with(include_str!("water.frag")),
                &VIEW,
                &["Ground", "Air", "Palette", "Grain"],
            ),
            guide: over(
                &format!(
                    "#version 100\nprecision highp float;\n{}",
                    include_str!("guide.frag")
                ),
                &[
                    ("Texel", UniformType::Float2),
                    ("Grid", UniformType::Float2),
                ],
                &["Motif"],
            ),
            soft: over(
                &alone(include_str!("soft.frag")),
                &[("Texel", UniformType::Float2)],
                &["Motif"],
            ),
            stroke: strokes(include_str!("stroke.frag"), &["Bristles", "Weave"]),
            note: strokes(include_str!("note.frag"), &[]),
            copy: over(&alone(include_str!("copy.frag")), &[], &["From"]),
            finish: over(
                &alone(include_str!("finish.frag")),
                &[("Texel", UniformType::Float2), ("HDR", UniformType::Float1)],
                &["Painting", "Incident"],
            ),
            easel: None,
            strewn: Strewn::default(),
            owed: [0.; BRUSHES.len()],
            score: Score::new(seed),
            sound: Soundscape::new(sound_rate, voices()),
        }
    }

    pub fn hush(&mut self) {
        self.sound.hush();
    }

    /// Lets the smoke catch up with the clock, by a little of the past each frame at first.
    fn burn(&mut self) {
        const STEP: f64 = 1. / 12.;
        // Showing it is the last part of a step.
        const PARTS: usize = STAGES + 1;
        if self.smoked < 0. {
            for _ in 0..4 {
                self.smoked += 0.9;
                self.smoke.step(0.9, self.smoked, blaze(self.smoked));
            }
            gpu::update(self.smoke_texture, &self.smoke.texels());
            return;
        }
        // Enough parts to keep up at ten frames a second.
        for _ in 0..PARTS + 1 {
            if self.seconds - self.smoked < STEP * (self.stage + 1) as f64 / PARTS as f64 {
                return;
            }
            if self.stage < STAGES {
                self.smoke
                    .stage(self.stage, STEP as f32, self.smoked, blaze(self.smoked));
                self.stage += 1;
            } else {
                self.stage = 0;
                self.smoked += STEP;
                gpu::update(self.smoke_texture, &self.smoke.texels());
            }
        }
    }

    fn view(&self, aspect: f32) -> [f32; VIEW_FLOATS] {
        let t = self.seconds;
        // The eye holds still, or every edge would move and be painted over.
        let eye = vec3(0., 5.6, 0.);
        let (yaw, pitch, roll) = (-0.155_f32, 0.150_f32, 0.030_f32);
        let ahead = vec3(
            yaw.sin() * pitch.cos(),
            pitch.sin(),
            yaw.cos() * pitch.cos(),
        );
        let level = vec3(0., 1., 0.).cross(ahead).normalize();
        let over = ahead.cross(level);
        let right = level * roll.cos() + over * roll.sin();
        let up = over * roll.cos() - level * roll.sin();
        // A tall window sees farther up and down, and still the fire and the moon.
        let tall = 1. / (0.5 * 52_f32.to_radians()).tan().max(0.38 / aspect);
        let flow = [0.95, 0.042, 0.061, 0.043].map(|speed| (t * speed).rem_euclid(25600.) as f32);
        uniforms(&[
            &eye.to_array(),
            &right.to_array(),
            &up.to_array(),
            &ahead.to_array(),
            &[tall / aspect, tall],
            &flow,
            &[blaze(t), turned(t)],
        ])
    }

    pub fn draw(&mut self, dt: f32, heard: bool) {
        let dt = dt.clamp(0., 0.1) as f64;
        self.seconds += dt;
        let seconds = self.seconds;
        let (leap, cues) = self.score.advance(seconds, blaze(seconds));
        if heard {
            self.sound
                .play(dt as f32, |voice| loudness(voice, seconds), cues);
        }
        if let Some(strength) = leap {
            self.sparks.leap(strength);
        }
        self.burn();
        gpu::flush();
        let scale = screen_dpi_scale();
        let size = [screen_width(), screen_height()].map(|side| (side * scale) as u32);
        let size = (size[0].max(16), size[1].max(16));
        if self
            .easel
            .as_ref()
            .is_none_or(|easel| easel.painting.size != size)
        {
            let easel = Easel::new(size, self.seconds);
            easel.painting.begin(Some([0.23, 0.17, 0.115, 0.2]));
            gpu::end();
            self.easel = Some(easel);
        }
        #[cfg(target_arch = "wasm32")]
        let hdr = unsafe { crate::hdr_output() != 0 };
        #[cfg(not(target_arch = "wasm32"))]
        let hdr = false;
        let aspect = size.0 as f32 / size.1 as f32;
        let view = self.view(aspect);
        let easel = self.easel.as_mut().unwrap();

        easel.ground.begin(Some([0., 0., 0., 1.]));
        for mesh in &self.land {
            self.grounds.draw(mesh, &[self.grain], &view, 1);
        }
        for (mesh, count) in &self.pines {
            self.trees.draw(mesh, &[self.grain], &view, *count);
        }
        gpu::end();

        easel.air.begin(None);
        let seen = [easel.ground.texture, self.smoke_texture, self.grain];
        let sky: [f32; VIEW_FLOATS + 1] = uniforms(&[&view, &[if hdr { 0.52 } else { 1. }]]);
        self.air.draw(&self.square, &seen, &sky, 1);
        gpu::end();

        easel.motif.begin(None);
        let seen = [
            easel.ground.texture,
            easel.air.texture,
            self.palette,
            self.grain,
        ];
        self.water.draw(&self.square, &seen, &view, 1);
        self.sparks
            .step(dt as f32, blaze(self.seconds), &self.smoke);
        let flying = self.sparks.flying.iter();
        let flakes: Vec<f32> = flying
            .flat_map(|spark| spark.at.into_iter().chain([spark.glow()]))
            .collect();
        self.flakes.place(&flakes);
        self.spark.draw(&self.flakes, &[], &view, SPARKS);
        gpu::end();

        let light = if hdr {
            let incident = easel
                .incident
                .get_or_insert_with(|| Canvas::new(easel.motif.size, FilterMode::Linear, false));
            incident.begin(None);
            self.incident.draw(&self.square, &seen, &view, 1);
            self.spark.draw(&self.flakes, &[], &view, SPARKS);
            gpu::end();
            incident.texture
        } else {
            easel.motif.texture
        };

        easel.guide.begin(None);
        let (w, h) = easel.guide.size;
        let (across, up) = easel.motif.size;
        let sizes = [1. / w as f32, 1. / h as f32, across as f32, up as f32];
        self.guide
            .draw(&self.square, &[easel.motif.texture], &sizes, 1);
        gpu::end();

        easel.soft.begin(None);
        let (w, h) = easel.soft.size;
        let texel = [1. / w as f32, 1. / h as f32];
        self.soft
            .draw(&self.square, &[easel.motif.texture], &texel, 1);
        gpu::end();

        easel.before.begin(None);
        self.copy
            .draw(&self.square, &[easel.painting.texture], &[], 1);
        gpu::end();

        easel.noted.begin(None);
        self.copy.draw(&self.square, &[easel.notes.texture], &[], 1);
        gpu::end();

        let age = self.seconds - easel.begun;
        let fresh = age < LAYING_IN;
        let mut places = vec![];
        for (owed, (rate, long)) in self.owed.iter_mut().zip(BRUSHES) {
            // Broad brushes begin, and finer ones follow.
            let haste = if fresh { 3. } else { 1. };
            *owed += dt * rate as f64 * haste;
            let count = (*owed as usize).min(MOST - places.len() / STROKE);
            *owed = (*owed - count as f64).min(1.);
            for _ in 0..count {
                places.extend(self.strewn.next_place());
                places.push(long);
            }
        }
        let count = places.len() / STROKE;
        if count > 0 {
            self.strokes.place(&places);
            let seen = [
                &easel.motif,
                &easel.guide,
                &easel.before,
                &easel.soft,
                &easel.noted,
            ]
            .map(|canvas| canvas.texture);
            let shape = [1. / aspect, 1., if fresh { 0.6 } else { 0. }];
            easel.painting.begin(None);
            let brush = [&seen[..], &[self.bristles, self.weave]].concat();
            self.stroke.draw(&self.strokes, &brush, &shape, count);
            gpu::end();
            easel.notes.begin(None);
            self.note.draw(&self.strokes, &seen, &shape, count);
            gpu::end();
        }

        gpu::begin_screen();
        let texel = [1. / size.0 as f32, 1. / size.1 as f32, f32::from(hdr)];
        self.finish
            .draw(&self.square, &[easel.painting.texture, light], &texel, 1);
        gpu::end();
    }
}
