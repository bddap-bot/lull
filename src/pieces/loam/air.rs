//! What moves over the floor: leaves coming down, drops, and what drifts in the air.
use super::flutter::{self, Butterfly};
use super::ground::{self, cell_of, half_width, height, level, on_log, place_of, EYE, REACH};
use super::grow::{self, TREES};
use super::light::{Light, LIGHT, LIGHT_FLOATS};
use super::shape::Shape;
use super::stream::{Struck, CELLS, DROPS};
use super::{view, Plate, TURNING, VIEW, VIEW_FLOATS};
use crate::gpu::{self, uniforms, Canvas, Mesh, Program, Shader};
use lull::loam_state::{chance, events, Event, Happening, Year};
use lull::noise::{mix, smoothstep};
use macroquad::miniquad::*;
use macroquad::prelude::{vec3, Mat4, Quat, Vec3};
use std::f32::consts::TAU;

/// Seconds before it lands that a leaf is on its way.
const FALLING: f64 = 9.;
const AT_ONCE: usize = 24;
/// How many moments of one frame a leaf or a wing is drawn at, which blurs it as a shutter does.
const MOMENTS: usize = 16;
/// The same for one that lies still, of which there can be many.
const STILL: usize = 8;
/// And for one on the creek, whose thin rims are seen from the side.
const AFLOAT: usize = 32;
/// The most of them, for one that is far from where the lens is sharp.
const SOFTEST: usize = 96;
const FLOATING: usize = 420;

/// Where in a pixel, or in the lens, it is drawn at such a moment: spread evenly, to either side.
fn within(moment: usize) -> [f32; 2] {
    [0.754_877_7, 0.569_840_3].map(|step| (0.5 + moment as f32 * step).fract() - 0.5)
}

/// How many moments what is there needs, if it is in so many at least: the more the lens blurs it
/// (`blur` in `depth.glsl`), the more, or they would be seen one by one.
fn moments(least: usize, at: Vec3, eye: &[f32; VIEW_FLOATS], tall: u32) -> usize {
    let [_, half, lens, sharp] = [0, 1, 2, 3].map(|i| eye[i]);
    let far = (at - EYE).dot(Vec3::from_slice(&eye[15..])).max(1.);
    let soft = lens * (far - sharp).abs() / sharp / far / half * 0.5 * tall as f32;
    least.max((soft * soft * 0.35) as usize).min(SOFTEST)
}

struct Leaf {
    event: Event,
    shape: usize,
    seed: [f32; 3],
    /// How far the ground has turned to that of the next stop when it starts to go with the old, and
    /// whether that is what it lies on.
    turns: f32,
    old: bool,
    spin: f32,
    size: f32,
    /// Where it touches down, and how it lies there.
    lands: Vec3,
    /// How surely no part of it is over the creek.
    inland: f32,
    lies: Quat,
    /// Where it has got to on the creek, across and along the cells, and how it is turned.
    adrift: Option<[f32; 3]>,
}

impl Leaf {
    fn new(event: Event) -> Self {
        let slot = event.at.to_bits();
        let c = |k: u64| chance(slot, k);
        let afloat = matches!(event.what, Happening::LeafLands { afloat: true });
        let (away, x);
        if afloat {
            away = 7. + 22. * event.away;
            x = ground::course(away) + 0.55 * event.across * ground::breadth(away);
        } else {
            away = 7.5 + 24. * event.away * event.away;
            x = event.across * (0.66 * away + 2.);
        }
        let beside = (x - ground::course(away)).abs() - ground::breadth(away);
        let wet = beside < 0.;
        let floor = if wet {
            level(away) + 0.02
        } else {
            on_log(x, away).unwrap_or_else(|| height(x, away)) + 0.16
        };
        let tilt = if wet { 0.03 } else { 0.35 };
        Self {
            event,
            shape: (c(1).powf(1.3) * TREES.len() as f32) as usize * 2 + (c(2) * 2.) as usize,
            seed: [c(3), 0.02, c(4)],
            turns: (1. - TURNING) * c(10),
            old: false,
            spin: c(5) * TAU,
            size: 0.85 + 0.3 * c(6),
            lands: vec3(x, floor, -away),
            inland: smoothstep(0.3, 1., beside),
            lies: Quat::from_rotation_y(c(7) * TAU)
                * Quat::from_rotation_x((c(8) - 0.5) * 2. * tilt)
                * Quat::from_rotation_z((c(9) - 0.5) * 2. * tilt),
            adrift: wet.then(|| {
                let [u, v] = cell_of(x, away);
                [u, v, 0.]
            }),
        }
    }

    /// Where it is at a moment, and how it is turned.
    fn at(&self, now: f64) -> (Vec3, Quat) {
        let left = (self.event.at - now) as f32;
        if left > 0. {
            // It rocks from side to side and slides the way it leans, a little lower each time.
            let settle = (left / 0.35).min(1.);
            let rock = 2.6 + 1.2 * (self.spin * 3.).sin();
            let swing = (left * rock + self.spin).sin();
            let speed = 5.2 + 1.6 * (self.spin * 5.).sin();
            let wide = 1.1 + 0.6 * (self.spin * 7.).cos();
            let (sin, cos) = self.spin.sin_cos();
            let drift = 0.8 * left;
            let aside = settle * wide * (swing - self.spin.sin()) + drift;
            let up = left * speed + 0.35 * settle * (left * rock * 2. + self.spin).cos().abs();
            let at = self.lands + vec3(aside * cos, up, aside * sin);
            let lean = Quat::from_axis_angle(vec3(-sin, 0., cos), 0.95 * swing * settle);
            let turn = Quat::from_rotation_y(left * (0.9 + 0.8 * (self.spin * 11.).sin()));
            return (at, lean * turn * self.lies);
        }
        match self.adrift {
            None => (self.lands, self.lies),
            Some([u, v, turn]) => {
                let (x, away) = place_of(u, v);
                let tip = level(away + 0.12) - level(away - 0.12);
                let slope = Quat::from_rotation_x((tip / 0.24).atan());
                (
                    vec3(x, level(away) + 0.02, -away),
                    slope * Quat::from_rotation_y(turn) * self.lies,
                )
            }
        }
    }

    fn float(&mut self, cells: &[f32], dt: f32) {
        let Some([u, v, turn]) = &mut self.adrift else {
            return;
        };
        let away = REACH.0 + *v * (REACH.1 - REACH.0);
        let cell = |u: f32, v: f32| {
            let i = ((u * CELLS.0 as f32) as usize).min(CELLS.0 - 1);
            let j = ((v * CELLS.1 as f32) as usize).min(CELLS.1 - 1);
            let k = (j * CELLS.0 + i) * 4;
            [cells[k], cells[k + 1], cells[k + 2]]
        };
        let [over, along, _] = cell(*u, *v);
        let wide = 2. * half_width(away);
        let e = 0.10;
        let shear =
            (cell((*u + e).min(1.), *v)[1] - cell((*u - e).max(0.), *v)[1]) / (2. * e * wide);
        *u = (*u + over * dt / wide).clamp(0.02, 0.98);
        *v -= along * dt / (REACH.1 - REACH.0);
        *turn += shear.clamp(-3., 3.) * 0.5 * dt;
    }
}

pub struct Air {
    leaves: Vec<Leaf>,
    shapes: Vec<Mesh>,
    motes: Mesh,
    canvas: Option<Canvas>,
    /// The wings of one side of a butterfly, and its body.
    butterfly: [Mesh; 2],
    leaf: Program,
    wing: Program,
    mote: Program,
    /// Up to when what happens has been taken up, and whose picture was seen.
    known: f64,
    stop: u64,
}

fn mesh(shape: &Shape) -> Mesh {
    let mut vertices = Vec::new();
    for point in &shape.points {
        vertices.extend(point.at.to_array());
        vertices.extend(point.normal.to_array());
        vertices.extend(point.on);
    }
    let indices: Vec<u16> = shape
        .faces
        .iter()
        .flat_map(|(face, _)| face.map(|i| i as u16))
        .collect();
    Mesh::new(&vertices, &indices)
}

const COMMON: usize = VIEW_FLOATS + LIGHT_FLOATS + 4;
const LEAF: usize = COMMON + 16 + 4 + 4;
const MOTE: usize = COMMON + 4 + 4;

impl Air {
    pub fn new(air: &str) -> Self {
        let add = Some(BlendState::new(
            Equation::Add,
            BlendFactor::One,
            BlendFactor::One,
        ));
        let over = Some(BlendState::new(
            Equation::Add,
            BlendFactor::One,
            BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
        ));
        let mut told = VIEW.to_vec();
        told.extend(LIGHT);
        told.push(("Sway", UniformType::Float4));
        let mut leaf = told.clone();
        leaf.extend([
            ("Placed", UniformType::Mat4),
            ("Seed", UniformType::Float4),
            ("Lies", UniformType::Float4),
        ]);
        told.extend([
            ("Kind", UniformType::Float4),
            ("Times", UniformType::Float4),
        ]);
        let start = "#version 100\nprecision highp float;\n";
        let mut seeds = Vec::new();
        for i in 0..FLOATING as u64 {
            seeds.extend((0..4).map(|k| chance(i, k + 500)));
        }
        let motes = Mesh::square().with_instances(seeds.len());
        motes.place(&seeds);
        let solid = |fragment: &str| {
            Program::new(Shader {
                vertex: include_str!("leaf.vert"),
                fragment: &format!("{start}{air}{fragment}"),
                attributes: &[
                    VertexAttribute::new("position", VertexFormat::Float3),
                    VertexAttribute::new("normal", VertexFormat::Float3),
                    VertexAttribute::new("on", VertexFormat::Float2),
                ],
                instanced: false,
                uniforms: &leaf,
                textures: &["Lit", "Dapples", "Grain", "Ground"],
                params: PipelineParams {
                    color_blend: add,
                    alpha_blend: add,
                    ..Default::default()
                },
            })
        };
        Self {
            leaves: Vec::new(),
            shapes: (0..TREES.len() * 2)
                .map(|i| {
                    mesh(&grow::leaf(
                        TREES[i / 2],
                        i as u64 * 7 + 3,
                        0.35 + 0.4 * (i % 2) as f32,
                    ))
                })
                .collect(),
            motes,
            canvas: None,
            butterfly: flutter::shapes().map(|(vertices, faces)| Mesh::new(&vertices, &faces)),
            leaf: solid(include_str!("leaf.frag")),
            wing: solid(include_str!("wing.frag")),
            mote: Program::new(Shader {
                vertex: include_str!("mote.vert"),
                fragment: &format!("{start}{air}{}", include_str!("mote.frag")),
                attributes: &[
                    VertexAttribute::with_buffer("position", VertexFormat::Float2, 0),
                    VertexAttribute::with_buffer("seed", VertexFormat::Float4, 1),
                ],
                instanced: true,
                uniforms: &told,
                textures: &["Lit", "Dapples", "Grain"],
                params: PipelineParams {
                    color_blend: over,
                    alpha_blend: over,
                    ..Default::default()
                },
            }),
            known: 0.,
            stop: 0,
        }
    }

    /// Draws nothing, so that the card has ready what it may not need for hours.
    pub fn practice(&self, grain: TextureId) {
        for (program, mesh) in [
            (&self.leaf, &self.shapes[0]),
            (&self.wing, &self.butterfly[0]),
        ] {
            program.draw(mesh, &[grain; 4], &[0.; LEAF], 1);
        }
    }

    /// Takes up what happens until now, and says what strikes the water.
    pub fn advance(&mut self, now: f64, dt: f32, seen: &Plate, turned: Option<f32>) -> Vec<Struck> {
        let year = Year::at(now);
        if (now - self.known).abs() > 30. {
            // What lies here since the jump, and has not been carried off yet.
            self.known = now - year.since.min(40.);
            self.leaves.clear();
        }
        if self.stop != seen.stop {
            self.stop = seen.stop;
            // The next picture has its own.
            if turned.is_none() {
                self.leaves.retain(|leaf| leaf.event.at > now);
            }
        }
        if let Some(turned) = turned {
            // Each goes in its own moment.
            for leaf in self.leaves.iter_mut().filter(|leaf| leaf.event.at <= now) {
                leaf.old |= turned < leaf.turns;
            }
            self.leaves
                .retain(|leaf| !leaf.old || turned < leaf.turns + TURNING);
        } else {
            self.leaves.retain(|leaf| !leaf.old);
        }
        let landing = |event: &Event| matches!(event.what, Happening::LeafLands { .. });
        self.leaves.extend(
            events(self.known + FALLING, now + FALLING)
                .into_iter()
                .filter(landing)
                .map(Leaf::new),
        );
        let mut struck: Vec<Struck> = Vec::new();
        for event in events(self.known, now) {
            match event.what {
                Happening::Drip => {
                    let away = 7. + 20. * event.away;
                    let x = ground::course(away) + 0.6 * event.across * ground::breadth(away);
                    let [u, v] = cell_of(x, away);
                    struck.push([u, v, 0.55]);
                }
                Happening::LeafLands { afloat: true } => {
                    if let Some(leaf) = self.leaves.iter().find(|leaf| leaf.event == event) {
                        let [u, v] = cell_of(leaf.lands.x, -leaf.lands.z);
                        struck.push([u, v, 0.10]);
                    }
                }
                _ => {}
            }
        }
        self.known = now;
        for leaf in self.leaves.iter_mut().filter(|leaf| leaf.event.at <= now) {
            leaf.float(&seen.cells, dt);
        }
        self.leaves
            .retain(|leaf| leaf.adrift.is_none_or(|[_, v, _]| v > 0.004));
        let spare = self.leaves.len().saturating_sub(AT_ONCE * 3);
        self.leaves.drain(..spare);
        struck.truncate(DROPS);
        struck
    }

    /// All of it, each color scaled by how much of a pixel it covers, under what `last` draws. It is
    /// over the picture before and its depth, or over that of now.
    pub fn draw(
        &mut self,
        (before, after): (Option<(&Plate, &Canvas)>, (&Plate, &Canvas)),
        (day, turned): (f32, Option<f32>),
        [dapples, grain]: [TextureId; 2],
        sway: [f32; 4],
        (now, dt): (f64, f32),
        last: impl FnOnce(),
    ) -> TextureId {
        let size = after.0.size;
        if self
            .canvas
            .as_ref()
            .is_none_or(|canvas| canvas.size != size)
        {
            self.canvas = Some(Canvas::of_light(size));
        }
        let canvas = self.canvas.as_ref().unwrap();
        canvas.begin(Some([0.; 4]));
        let eye = view(size);
        let under = |now: bool| {
            let (plate, lit) = before.filter(|_| !now).unwrap_or(after);
            let common: [f32; COMMON] = uniforms(&[&eye, &plate.light.told(), &sway]);
            (common, [lit.texture, plate.layers[3].texture])
        };
        let shutter = (dt * 0.5).min(0.012) as f64;
        // By night one in the air has no more light than the ground under it; one that lies there has
        // less over it already.
        let dim = mix(0.3, 1., smoothstep(0., 0.7, day));
        for leaf in &self.leaves {
            let landed = leaf.event.at <= now;
            let lain = smoothstep(0., 2., (now - leaf.event.at) as f32);
            let (at, _) = leaf.at(now);
            if at.y - EYE.y > 1. - at.z * 0.12 {
                continue;
            }
            let (common, [lit, bed]) =
                under(!leaf.old && turned.is_none_or(|turned| leaf.turns < turned));
            let left = match turned {
                Some(turned) if leaf.old => 1. - smoothstep(0., TURNING, turned - leaf.turns),
                _ => 1.,
            };
            let least = match leaf.adrift {
                Some(_) if landed => AFLOAT,
                None if landed => STILL,
                _ => MOMENTS,
            };
            let moments = moments(least, at, &eye, size.1);
            let lies = smoothstep(-0.4, 0.4, (now - leaf.event.at) as f32);
            let (sky, grounded) = match leaf.adrift {
                Some(_) => (1. - lies * 0.5, lies),
                // By the creek it may reach over water, which has no sun of its own to tell.
                None => (1. - lies * 0.45, lies * leaf.inland),
            };
            // On the creek it is the bed that tells where the sun comes.
            let told_by = leaf.adrift.map_or(lit, |_| bed);
            for moment in 0..moments {
                let t = now - shutter * moment as f64 / moments as f64;
                let (at, turned) = leaf.at(if landed { now } else { t });
                let placed =
                    Mat4::from_scale_rotation_translation(Vec3::splat(leaf.size), turned, at);
                let jitter = within(moment);
                let told: [f32; LEAF] = uniforms(&[
                    &common,
                    &placed.to_cols_array(),
                    &[leaf.seed[0], leaf.seed[2], jitter[0], jitter[1]],
                    &[
                        left / moments as f32,
                        sky,
                        mix(dim, dim.sqrt(), lain),
                        grounded,
                    ],
                ]);
                self.leaf.draw(
                    &self.shapes[leaf.shape],
                    &[lit, dapples, grain, told_by],
                    &told,
                    1,
                );
            }
        }
        let half = turned.is_none_or(|turned| turned >= 0.5);
        let (common, [lit, _]) = under(half);
        if let Some(one) = Butterfly::at(now) {
            let at = one.parts(now)[0].w_axis.truncate();
            let moments = moments(MOMENTS, at, &eye, size.1);
            for moment in 0..moments {
                let parts = one.parts(now - shutter * moment as f64 / moments as f64);
                let jitter = within(moment);
                for (i, placed) in parts.iter().enumerate() {
                    let told: [f32; LEAF] = uniforms(&[
                        &common,
                        &placed.to_cols_array(),
                        &[one.kind as f32, 0.3, jitter[0], jitter[1]],
                        &[1. / moments as f32, 1., dim, 0.],
                    ]);
                    self.wing.draw(
                        &self.butterfly[i / 2],
                        &[lit, dapples, grain, lit],
                        &told,
                        1,
                    );
                }
            }
        }
        let t = (now % 8192.) as f32;
        // What drifts is of one stop or of the next, so it fades between them.
        let shown = turned.map_or(1., |turned| smoothstep(0., 0.08, (turned - 0.5).abs()));
        let (plate, _) = before.filter(|_| !half).unwrap_or(after);
        for (kind, glow) in kinds(&plate.light, Year::of(plate.stop).phase, day) {
            let told: [f32; MOTE] = uniforms(&[&common, &kind, &[t, shutter as f32, glow, shown]]);
            self.mote
                .draw(&self.motes, &[lit, dapples, grain], &told, FLOATING);
        }
        last();
        gpu::end();
        canvas.texture
    }
}

/// What drifts: how big, how fast it falls, how much it wanders, and what share of the motes are it;
/// and how brightly it glows.
fn kinds(light: &Light, phase: f32, day: f32) -> Vec<([f32; 4], f32)> {
    let mut kinds = Vec::new();
    let near = |at: f32| (phase - at).abs() < 0.03;
    if near(0.75) {
        kinds.push(([0.034, 7.5, 0.6, 0.3], 0.));
    } else if near(8. / 12.) || near(10. / 12.) {
        kinds.push(([0.030, 2.2, 0.8, 0.25], 0.));
    }
    if light.weather[1] < 0.2 {
        // Dust, pollen and spores, and gnats where it is warm.
        kinds.push(([0.007, 0.10, 0.5, 0.45], 0.));
        if (0.1..0.5).contains(&phase) {
            kinds.push(([0.014, 0., 1.6, 0.07], 0.));
        }
        // Fireflies, whose light is told against that of the hour.
        if (0.2..0.45).contains(&phase) && day < 0.5 {
            kinds.push((
                [0.030, 0., 1.3, 0.30],
                0.6 * smoothstep(0.5, 0.27, day) / day,
            ));
        }
    }
    kinds
}
