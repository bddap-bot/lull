//! The stream: its course, bed, ice and rocks, and how the water runs around them.
use super::{
    field, glsl, noise, smoothstep,
    snow::{outline, Stone, Terrain},
    Random, EYE, MOON, VIEW,
};
use crate::geometry::{self, Blend, Chunk, Drawing, Look, Painting, StaticGeometry, Texture, View};
use macroquad::prelude::*;
use miniquad::{TextureWrap, VertexAttribute, VertexFormat};
use std::f32::consts::{PI, TAU};

pub const WATER: f32 = -0.04;

/// Where the middle of the stream runs. It heads for the moon before the bend, to carry its light.
pub fn course(z: f32) -> f32 {
    let reach = (z - 3.) / 3.5;
    2.4 * (z * 0.085).sin() + 1.1 * (z * 0.19).sin() + 2.7 * (-reach * reach).exp()
}

/// How far the course moves across the view for each metre along it.
fn slant(z: f32) -> f32 {
    (course(z + 0.1) - course(z - 0.1)) / 0.2
}

/// How much wider the stream is in a row across the view than across its own course.
pub fn widening(z: f32) -> f32 {
    slant(z).hypot(1.)
}

/// The spot some way from the middle of the stream, in a row across the view.
pub fn place(across: f32, z: f32) -> Vec2 {
    vec2(course(z) + across * widening(z), z)
}

/// Distance from the middle of the stream, negative on the left: the inverse of `place`.
pub fn offshore(p: Vec2) -> f32 {
    (p.x - course(p.y)) / widening(p.y)
}

/// One bank, measured from the middle of the stream.
pub struct Edge {
    /// To the lip of the snow.
    pub lip: f32,
    /// How far the current has cut in beneath the lip.
    pub under: f32,
    /// How far the lip has broken down into the water, up to one.
    pub slumped: f32,
    /// Of the snow at the lip.
    pub thick: f32,
    /// How far ice reaches out from under the lip.
    ice: f32,
}

pub fn edge(z: f32, side: f32) -> Edge {
    let row = side * 50. + 100.;
    let vary = |length: f32, seed: u32| field(vec2(z / length, row), seed) - 0.5;
    let bend = (slant(z + 0.5) - slant(z - 0.5)) * 3.;
    // The current digs into the outer side of a bend.
    let outer = (-side * bend).clamp(-1., 1.);
    let slumped = smoothstep(0.13, 0.2, vary(2.1, 134) - 0.1 * outer);
    let held = 0.22 + 0.24 * vary(0.8, 42) + 0.1 * outer;
    let shelf = 0.13 + 0.85 * vary(1.2, 43) - 0.12 * outer + 0.1 * slumped;
    Edge {
        lip: 1.36 + 0.34 * vary(1.1, 44) + 0.5 * vary(3.8, 45) + 0.1 * vary(0.35, 46),
        under: held,
        slumped,
        thick: 0.19 + 0.12 * vary(0.9, 47),
        ice: shelf.min(0.5),
    }
}

impl Edge {
    /// To where water meets the bank.
    pub fn shore(&self) -> f32 {
        self.lip + self.under + (-0.3 - self.under) * self.slumped
    }
}

pub fn bed(across: f32, z: f32) -> f32 {
    let half = edge(z, across.signum()).shore();
    let out = (across / half).clamp(-1., 1.);
    // The channel wanders from side to side, leaving shallows.
    let out = out - 0.4 * (z * 0.6 + 2.2).sin() * (1. - out * out);
    let deep = 0.62 + 0.3 * field(vec2(z / 2.7, 3.), 48);
    let cobbles = 0.07 * field(vec2(across, z) / 0.33, 49);
    let open = WATER - 0.09 - deep * (1. - out * out).powf(1.5) + cobbles;
    // Gravel gathers about the rocks, which stand in it.
    ROCKS
        .iter()
        .fold(open, |bed, (rock, beside, radius, sunk)| {
            let away = vec2(across - beside, (z - rock) * widening(z)).length() / radius;
            let heaped = WATER - (sunk + 0.33) * radius;
            bed + (heaped - bed).max(0.) * (1. - smoothstep(0.7, 3., away))
        })
}

/// Rocks standing in the water: distance along the view, offset from the middle, radius, and how far
/// the middle of each lies below the surface, in radii.
const ROCKS: [(f32, f32, f32, f32); 16] = [
    (8.6, -0.95, 0.19, 0.2),
    (7.7, -0.42, 0.31, 0.35),
    (5.7, -0.72, 0.47, 0.12),
    (5.05, -1., 0.16, 0.),
    (4.7, 0.72, 0.15, 0.15),
    (2.0, 0.16, 0.62, 0.12),
    (1.3, 0.82, 0.25, 0.2),
    (-1.9, -0.55, 0.36, 0.12),
    (-6.2, 0.5, 0.45, 0.2),
    (-7.1, 0.9, 0.2, 0.),
    (-11.5, -0.35, 0.4, 0.12),
    (-19., 0.4, 0.5, 0.2),
    (7.2, 0.8, 0.1, 0.),
    (6.95, 0.62, 0.07, 0.1),
    (4.35, 0.88, 0.24, 0.3),
    (-3.4, 0.6, 0.2, 0.3),
];

pub fn rocks() -> Vec<Stone> {
    ROCKS
        .iter()
        .zip(9300..)
        .map(|(&(z, across, radius, sunk), seed)| Stone {
            at: place(across, z),
            level: WATER - sunk * radius,
            radius,
            seed,
        })
        .collect()
}

pub fn drowned(rocks: &[Stone]) -> Vec<Stone> {
    (0..46u32)
        .filter_map(|i| {
            let mut random = Random::new(i + 9500);
            let z = 11. - 30. * random.range(0., 1.).powf(1.4);
            let across = random.range(-1.15, 1.15);
            let radius = 0.09 + 0.2 * random.range(0., 1.).powi(2);
            let at = place(across, z);
            let crown = WATER - random.range(0.05, 0.2);
            let clear = |rock: &Stone| rock.at.distance(at) > rock.radius + radius;
            rocks.iter().all(clear).then_some(Stone {
                at,
                level: crown.min(bed(across, z) + 1.3 * radius) - radius,
                radius,
                seed: i + 9600,
            })
        })
        .collect()
}

/// A place in the stream, along its length and across it.
#[derive(Clone, Copy)]
struct Station {
    down: f32,
    across: f32,
}

/// Directions in which a rock's outline is known.
const WAYS: usize = 48;

struct Rock {
    at: Station,
    radius: f32,
    /// How far it reaches at the waterline.
    outline: [f32; WAYS],
    /// The way the current runs past it.
    way: Vec2,
}
impl Rock {
    /// Where a station lies from it, across and down the current, in reaches of its outline.
    fn from(&self, at: Station) -> Vec2 {
        let d = vec2(at.across - self.at.across, at.down - self.at.down);
        let world = vec2(self.way.y, -self.way.x) * d.x + self.way * d.y;
        let turn = world.y.atan2(world.x).rem_euclid(TAU) / TAU * WAYS as f32;
        let (i, part) = (turn as usize, turn.fract());
        let (a, b) = (self.outline[i % WAYS], self.outline[(i + 1) % WAYS]);
        d / (a + (b - a) * part)
    }
}

struct Current {
    /// Length of the course from its far end, at even steps along the view.
    lengths: Vec<f32>,
    rocks: Vec<Rock>,
}

fn way(z: f32) -> Vec2 {
    vec2(slant(z), 1.) / widening(z)
}

const FAR: f32 = EYE.z - super::snow::DEPTH - 1.;
const STEP: f32 = 0.05;

impl Current {
    fn new(rocks: &[Stone]) -> Self {
        let mut length = 0.;
        let steps = ((EYE.z - FAR) / STEP) as usize + 2;
        let lengths = (0..steps)
            .map(|i| {
                let here = length;
                length += STEP * widening(FAR + (i as f32 + 0.5) * STEP);
                here
            })
            .collect();
        let mut current = Self {
            lengths,
            rocks: vec![],
        };
        current.rocks = rocks
            .iter()
            .map(|rock| Rock {
                at: current.station(rock.at),
                radius: rock.radius,
                outline: outline(rock, WATER),
                way: way(rock.at.y),
            })
            .collect();
        current
    }
    fn station(&self, p: Vec2) -> Station {
        let step = ((p.y - FAR) / STEP).clamp(0., self.lengths.len() as f32 - 1.001);
        let i = step as usize;
        let down = self.lengths[i] + (self.lengths[i + 1] - self.lengths[i]) * step.fract();
        Station {
            down,
            across: offshore(p),
        }
    }
    /// Bends a station so that evenly moving water parts around the rocks, as an ideal flow does
    /// around a cylinder.
    fn parted(&self, at: Station) -> Station {
        let mut bent = at;
        for Rock {
            at: rock, radius, ..
        } in &self.rocks
        {
            let (down, across) = (at.down - rock.down, at.across - rock.across);
            let turn = radius * radius / (down * down + across * across).max(radius * radius);
            bent.down += down * turn;
            bent.across -= across * turn;
        }
        bent
    }
    /// Downstream of and beside the nearest rock, in reaches of its outline, and how much of its wake is felt.
    fn wake(&self, at: Station) -> [f32; 3] {
        let (mut nearest, mut next) = ((f32::MAX, Vec2::ZERO), f32::MAX);
        let mut size = 0.;
        for rock in &self.rocks {
            let from = rock.from(at);
            // Felt further downstream.
            let away = vec2(from.x, if from.y > 0. { from.y * 0.4 } else { from.y }).length();
            if away < nearest.0 {
                next = nearest.0;
                nearest = (away, from);
                size = rock.radius;
            } else {
                next = next.min(away);
            }
        }
        let (away, from) = nearest;
        // Nothing where two rocks are as near, since the vertices there disagree on which it is.
        let alone = smoothstep(0.1, 0.9, next - away);
        let felt = alone * (1. - smoothstep(2.4, 3.8, away)) * smoothstep(0.04, 0.24, size);
        [from.y, from.x, felt]
    }
    /// How far a spot lies inside the ice that clings to the banks and rocks.
    fn ice(&self, at: Station, z: f32) -> f32 {
        let edge = edge(z, at.across.signum());
        let shelf = at.across.abs() - (edge.lip - edge.ice);
        self.rocks.iter().fold(shelf, |ice, rock| {
            let d = rock.from(at);
            // It holds on in the slack water behind.
            let slack = d.y / d.length().max(0.01);
            let ragged = field(d.normalize_or_zero() * 1.6 + vec2(rock.at.down, 7.), 50) - 0.5;
            // And only where the shelf is near enough to join.
            let gap = edge.lip - edge.ice - rock.at.across.abs() - rock.radius;
            let reach = 0.16 * slack - 0.08 + 0.5 * ragged - gap.max(0.);
            ice.max(reach.min(0.22) - (d.length() - 1.) * rock.radius)
        })
    }
}

/// Moonlight that the banks let onto the water.
fn lit(terrain: &Terrain, p: Vec2) -> f32 {
    let level = vec2(MOON.x, MOON.z);
    [0.12, 0.25, 0.42, 0.65, 1., 1.5]
        .iter()
        .map(|climb| {
            let at = p + level * (climb / MOON.y);
            let across = offshore(at);
            if across.abs() < edge(at.y, across.signum()).lip {
                return 1.;
            }
            let clear = WATER + climb - terrain.height(at.x, at.y);
            smoothstep(-0.12, 0.06, clear)
        })
        .fold(1., f32::min)
}

const COLUMNS: usize = 57;
const FLOATS: usize = 14;

fn surface(terrain: &Terrain, rocks: &[Stone]) -> Vec<Chunk> {
    let current = Current::new(rocks);
    let mut vertices: Vec<[f32; FLOATS]> = vec![];
    for z in super::snow::rows() {
        // On beneath the snow, wherever that dips to the water.
        let sides = [-1., 1.].map(|side| edge(z, side));
        let [left, right] = [&sides[0], &sides[1]].map(|edge| edge.lip + edge.under + 0.1);
        let way = way(z);
        for column in 0..COLUMNS {
            let across = -left + (left + right) * column as f32 / (COLUMNS - 1) as f32;
            let p = place(across, z);
            let at = current.station(p);
            let run = current.parted(at);
            let [behind, beside, felt] = current.wake(at);
            let edge = &sides[usize::from(across > 0.)];
            let sheltered = (across.abs() - edge.lip) / edge.under * (1. - edge.slumped);
            vertices.push([
                p.x,
                WATER,
                p.y,
                run.across,
                run.down,
                WATER - bed(across, z),
                current.ice(at, z),
                way.x,
                way.y,
                lit(terrain, p),
                sheltered,
                behind,
                beside,
                felt,
            ]);
        }
    }
    let mut chunks = vec![];
    geometry::sheet(&mut chunks, &vertices, COLUMNS);
    chunks
}

const TEXELS: usize = 256;

/// Slopes of rippled water in red and green, across and along the current, and two sizes of smooth
/// noise in blue and alpha.
fn paint_ripples() -> Vec<u8> {
    let mut random = Random::new(4700);
    // Whole waves across the texture, so that it repeats.
    let waves: Vec<(Vec2, f32, f32)> = (0..46)
        .map(|i| {
            let count = 2.5 * 9f32.powf(i as f32 / 45.);
            // Crests lie mostly across the current.
            let heading = Vec2::from_angle(PI * 0.5 + random.range(-0.6, 0.6)) * count;
            let steep = 1. / (1. + (count / 11.).powi(2));
            (heading.round(), random.range(0., TAU), steep)
        })
        .collect();
    let slopes: Vec<Vec2> = (0..TEXELS * TEXELS)
        .map(|i| {
            let p = vec2((i % TEXELS) as f32, (i / TEXELS) as f32) / TEXELS as f32;
            waves
                .iter()
                .map(|(heading, phase, steep)| {
                    let turn = TAU * heading.dot(p) + phase;
                    heading.normalize_or_zero() * (*steep * turn.cos())
                })
                .sum()
        })
        .collect();
    let mean = slopes.iter().map(|s| s.length_squared()).sum::<f32>() / slopes.len() as f32;
    let scale = 0.25 / mean.sqrt();
    let byte = |v: f32| (v.clamp(0., 1.) * 255.).round() as u8;
    slopes
        .iter()
        .enumerate()
        .flat_map(|(i, slope)| {
            let p = vec2((i % TEXELS) as f32, (i / TEXELS) as f32) / TEXELS as f32;
            let tiled = |cells: i32, seed: u32| noise(p * cells as f32, cells, seed);
            [
                byte(slope.x * scale + 0.5),
                byte(slope.y * scale + 0.5),
                byte(0.6 * tiled(5, 51) + 0.4 * tiled(13, 52)),
                byte(0.55 * tiled(37, 53) + 0.45 * tiled(90, 54)),
            ]
        })
        .collect()
}

/// Sees, from below the water, what it mirrors to the eye. What is under water is cut away.
fn mirrored() -> View {
    let eye = vec3(EYE.x, 2. * WATER - EYE.y, EYE.z);
    let up = vec3(0., 1., 0.);
    let view = Mat4::look_at_rh(eye, eye - Vec3::Z, up);
    // As much as the stream can mirror, as slopes from straight ahead.
    let (left, right, bottom, top) = (-0.75, 1.25, -0.05, 1.45);
    let near = 0.5;
    let mut lens = Mat4::from_cols(
        vec4(2. / (right - left), 0., 0., 0.),
        vec4(0., 2. / (top - bottom), 0., 0.),
        vec4(
            (right + left) / (right - left),
            (top + bottom) / (top - bottom),
            -1.,
            -1.,
        ),
        vec4(0., 0., -2. * near, 0.),
    );
    // Tilts the near plane onto the water.
    let water = vec4(0., 1., 0., -WATER);
    let plane = view.inverse().transpose() * water;
    let corner = lens.inverse() * vec4(plane.x.signum(), plane.y.signum(), 1., 1.);
    let plane = plane * (2. / plane.dot(corner));
    let rows = lens.transpose();
    lens = Mat4::from_cols(rows.x_axis, rows.y_axis, plane - rows.w_axis, rows.w_axis).transpose();
    View {
        matrix: lens * view,
        eye,
        time: 0.,
        moon: Vec3::ZERO,
    }
}

pub fn mirror(scene: &[&StaticGeometry]) -> Drawing {
    geometry::picture(scene, &mirrored(), 1024)
}

pub fn upload(
    terrain: &Terrain,
    rocks: &[Stone],
    shadow: &Drawing,
    mirror: &Drawing,
) -> StaticGeometry {
    let constants = format!(
        "{}const mat4 MIRROR=mat4({});\nconst float HALF_VIEW={:?};\n",
        super::snow::constants(),
        glsl(&mirrored().matrix.to_cols_array()),
        (VIEW / 2.).tan(),
    );
    StaticGeometry::upload(
        &Look {
            vertex: &(constants.clone() + include_str!("water.vert")),
            fragment: &(constants + include_str!("water.frag")),
            attributes: &[
                VertexAttribute::new("position", VertexFormat::Float3),
                VertexAttribute::new("current", VertexFormat::Float4),
                VertexAttribute::new("way", VertexFormat::Float4),
                VertexAttribute::new("rock", VertexFormat::Float3),
            ],
            textures: &[
                (
                    "Ripples",
                    Texture::Painted(Painting {
                        texels: paint_ripples(),
                        size: TEXELS as u32,
                        wrap: TextureWrap::Repeat,
                    }),
                ),
                ("Shadow", Texture::Drawn(shadow)),
                ("Mirror", Texture::Drawn(mirror)),
            ],
            blend: Blend::Over,
        },
        surface(terrain, rocks),
    )
}

#[cfg(test)]
mod tests {
    use super::{super::snow::extent, *};

    #[test]
    fn the_moon_lays_its_path_on_the_water() {
        let moon = super::super::moon(16. / 9.);
        for i in 0..14 {
            let z = 10.5 - i as f32 * 0.5;
            let p = vec2(EYE.x + moon.x / -moon.z * (EYE.z - z), z);
            let across = offshore(p);
            let lip = edge(z, across.signum()).lip;
            assert!(across.abs() < lip, "{across} at {z}");
        }
    }

    #[test]
    fn rocks_stand_on_the_bed_and_break_the_surface() {
        for rock in rocks() {
            let foot = bed(offshore(rock.at), rock.at.y);
            let (lowest, highest) = extent(&rock);
            assert!(lowest < foot - 0.05 * rock.radius, "{lowest} over {foot}");
            assert!(lowest < WATER - 0.4 * rock.radius);
            assert!(highest > WATER + 0.2 * rock.radius, "{highest}");
        }
    }

    #[test]
    fn the_current_parts_around_a_rock() {
        let rock = &rocks()[5];
        let current = Current::new(std::slice::from_ref(rock));
        let middle = current.station(rock.at);
        for i in 0..12 {
            let way = Vec2::from_angle(i as f32 * TAU / 12.) * rock.radius;
            let edge = current.parted(Station {
                down: middle.down + way.y,
                across: middle.across + way.x,
            });
            // All of its edge is one streamline.
            assert!((edge.across - middle.across).abs() < 1e-3);
        }
        let far = Station {
            down: middle.down + 9.,
            across: middle.across + 0.5,
        };
        assert!((current.parted(far).across - far.across).abs() < 0.01);
    }

    #[test]
    fn the_mirror_shows_what_a_ray_off_the_water_meets() {
        let mirror = mirrored().matrix;
        let on = vec3(3., WATER, 6.);
        let ray = on - EYE;
        let bounced = vec3(ray.x, -ray.y, ray.z);
        let spot = mirror.project_point3(on);
        for run in [0.5, 2., 6.] {
            let met = mirror.project_point3(on + bounced * run);
            assert!((met - spot).truncate().length() < 1e-3);
            assert!(met.z > -1. && met.z < 1., "{met}");
        }
        let sunk = mirror * (on - Vec3::Y * 0.2).extend(1.);
        assert!(sunk.z < -sunk.w, "{sunk}");
    }
}
