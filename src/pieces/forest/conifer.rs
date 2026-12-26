//! Conifers grown bough by bough from bent cards that sample the painted atlas.
use super::{
    atlas::{self, Tile},
    smoothstep, wind, Random, EYE, MOON, VIEW, WIND,
};
use crate::geometry::{Blend, Chunk, Drawing, Look, Painting, StaticGeometry, Texture};
use macroquad::prelude::*;
use miniquad::{TextureWrap, VertexAttribute, VertexFormat};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq)]
enum Form {
    /// Long sweeping arms with hanging sprays.
    Spruce,
    /// A narrow, dense spire.
    Fir,
    /// Weather-damaged: crooked, with missing limbs.
    Worn,
    /// A short, broad, bushy young tree.
    Sapling,
}

/// How finely a tree is built, by its distance.
struct Detail {
    /// Bends along each bough.
    steps: usize,
    spray: (usize, usize),
    curtain: usize,
    fan: (usize, usize),
    /// Mounds of snow along the stem and out on its side twigs.
    clumps: (usize, usize),
    trunk: (usize, usize),
    /// Curtains, by their offset from the stem in half widths.
    hanging: &'static [f32],
    /// Fans, by their place along the stem.
    ends: &'static [f32],
    /// Loose twigs breaking the outline.
    feathers: bool,
    /// Dead stubs under the skirt.
    stubs: usize,
    /// Boughs on a spruce, a fir, a worn tree and a sapling.
    boughs: [usize; 4],
}

const NEAR: Detail = Detail {
    steps: 7,
    spray: (9, 4),
    curtain: 2,
    fan: (4, 2),
    clumps: (4, 5),
    trunk: (9, 12),
    hanging: &[0., -0.52, 0.52],
    ends: &[0.2, 0.4, 0.62, 0.8],
    feathers: true,
    stubs: 7,
    boughs: [150, 170, 96, 75],
};
const MIDDLE: Detail = Detail {
    steps: 3,
    spray: (4, 2),
    curtain: 1,
    fan: (2, 1),
    clumps: (2, 2),
    trunk: (5, 7),
    hanging: &[-0.34, 0.3],
    ends: &[0.3, 0.58, 0.86],
    feathers: true,
    stubs: 0,
    boughs: [130, 176, 92, 61],
};
const FAR: Detail = Detail {
    steps: 2,
    spray: (2, 2),
    curtain: 1,
    fan: (2, 1),
    clumps: (1, 0),
    trunk: (3, 5),
    hanging: &[0.],
    ends: &[0.4, 0.78],
    feathers: false,
    stubs: 0,
    boughs: [84, 112, 60, 36],
};

/// Metres the top of the tallest crown gives to a full wind.
pub const FURTHEST: f32 = 0.5;

/// Even angles that never line up.
const GOLDEN_ANGLE: f32 = TAU * 0.381_966;

#[derive(Clone, Copy)]
pub struct Tree {
    pub seed: u32,
    pub foot: Vec3,
    pub height: f32,
    form: Form,
    /// Widest reach of the crown.
    pub radius: f32,
    /// Height of the lowest living bough, as a fraction.
    skirt: f32,
    /// Above one, the crown narrows early into a spire; below, it stays full.
    taper: f32,
    /// Extra angle of every bough: below zero, the tree weeps.
    pitch: f32,
}

fn between(table: &[(f32, f32)], t: f32) -> f32 {
    let last = table[table.len() - 1].1;
    table.windows(2).find(|w| t <= w[1].0).map_or(last, |w| {
        let s = ((t - w[0].0) / (w[1].0 - w[0].0)).max(0.);
        w[0].1 + (w[1].1 - w[0].1) * s
    })
}

impl Tree {
    pub fn new(seed: u32, foot: Vec3, height: f32) -> Self {
        let mut random = Random::new(seed * 977 + 7);
        let pick = random.range(0., 1.);
        let (form, slender, skirt) = if height < 4. {
            (Form::Sapling, (0.25, 0.32), (0.03, 0.11))
        } else if pick < 0.62 {
            (Form::Spruce, (0.17, 0.225), (0.03, 0.11))
        } else if pick < 0.84 {
            (Form::Fir, (0.1, 0.21), (0.03, 0.10))
        } else {
            (Form::Worn, (0.14, 0.19), (0.14, 0.27))
        };
        let slender = random.range(slender.0, slender.1);
        let skirt = random.range(skirt.0, skirt.1);
        Self {
            seed,
            foot,
            height,
            form,
            radius: height * slender,
            skirt,
            taper: random.range(0.55, 1.6),
            pitch: random.range(-0.34, 0.18),
        }
    }

    /// An old tree that has shed its lower boughs, so that its trunk stands clear of the snow.
    pub fn old(seed: u32, foot: Vec3, height: f32) -> Self {
        let mut random = Random::new(seed * 977 + 11);
        Self {
            form: Form::Worn,
            radius: height * random.range(0.15, 0.19),
            skirt: random.range(0.24, 0.34),
            ..Self::new(seed, foot, height)
        }
    }

    /// Radius of the trunk above the flare of its foot.
    pub fn girth(&self) -> f32 {
        0.05 + self.height * 0.0125
    }

    /// Whether its foot shows beneath the crown.
    pub fn bare(&self) -> bool {
        self.skirt > 0.2
    }

    /// Crown radius at a height above the foot.
    fn crown(&self, y: f32) -> f32 {
        let t = (y / self.height - self.skirt) / (1. - self.skirt);
        if (0. ..=1.).contains(&t) {
            self.radius * self.reach(t)
        } else {
            0.
        }
    }

    fn reach(&self, t: f32) -> f32 {
        let outline = match self.form {
            Form::Fir => between(
                &[(0., 0.9), (0.12, 1.), (0.6, 0.72), (0.9, 0.32), (1., 0.15)],
                t,
            ),
            _ => between(
                &[
                    (0., 0.85),
                    (0.2, 1.),
                    (0.5, 0.76),
                    (0.8, 0.38),
                    (0.95, 0.18),
                    (1., 0.11),
                ],
                t,
            ),
        };
        outline.powf(self.taper).max(0.15 - 0.05 * t)
    }

    /// Metres its axis gives to a full wind, bending more the higher up.
    fn give(&self, y: f32) -> f32 {
        let up = (y / self.height).clamp(0., 1.);
        (0.036 * self.height).min(FURTHEST) * up * up
    }

    /// Swings an hour. A slender trunk's own rate falls as its height, and snow slows it.
    fn swings(&self) -> f32 {
        (0.05 + 2.4 / self.height).min(0.6) * 3600.
    }

    /// Metres of foliage between a point and the moon.
    fn depth_toward_moon(&self, p: Vec3) -> f32 {
        let level = vec2(MOON.x, MOON.z);
        let run = level.length();
        let offset = vec2(self.foot.x - p.x, self.foot.z - p.z);
        let nearest = offset.dot(level) / (run * run);
        let clearance = (offset - level * nearest).length();
        if clearance > self.radius || nearest < -self.radius / run {
            return 0.;
        }
        let half = (self.radius * self.radius - clearance * clearance).sqrt() / run;
        let start = (nearest - half).max(0.);
        let step = (nearest + half - start) / 6.;
        if step <= 0. {
            return 0.;
        }
        (0..6)
            .filter(|i| {
                let q = p + MOON * (start + (*i as f32 + 0.5) * step);
                let around = vec2(q.x - self.foot.x, q.z - self.foot.z).length();
                around < self.crown(q.y - self.foot.y)
            })
            .count() as f32
            * step
    }
}

struct Light {
    needle: f32,
    snow: f32,
}

/// The line of a bough: its frame and how it bends.
struct Stem {
    root: Vec3,
    outward: Vec3,
    side: Vec3,
    length: f32,
    rise: f32,
    drop: f32,
    sweep: f32,
    /// Phase of the bough's small bends.
    waver: f32,
}
impl Stem {
    fn at(&self, s: f32) -> Vec3 {
        let flick = ((s - 0.88) / 0.12).max(0.);
        self.root
            + self.outward * (self.length * s * self.rise.cos())
            + self.side * (self.length * (self.sweep * s * s + 0.025 * (s * 9. + self.waver).sin()))
            + Vec3::Y
                * self.length
                * (self.rise.sin() * s - self.drop * s.powf(2.1)
                    + 0.02 * flick * flick
                    + 0.022 * s * (s * 11. + self.waver).sin())
    }
}

struct Grower<'a> {
    trees: &'a [Tree],
    chunks: Vec<Chunk>,
    gain: f32,
    sway: Sway,
}

/// What the cards being laid move with.
struct Sway {
    tree: Tree,
    /// Swings an hour, and a share of one that sets it apart from others.
    crown: f32,
    bough: Option<Bough>,
}

struct Bough {
    root: Vec3,
    length: f32,
    swings: f32,
}

impl Sway {
    fn at(&self, p: Vec3) -> [f32; 4] {
        let crown = self.tree.give(p.y - self.tree.foot.y);
        let (reach, swings) = self.bough.as_ref().map_or((0., 0.), |bough| {
            let out = (p.distance(bough.root) / bough.length).min(1.2);
            // What lies on the snow stays there.
            let clear = smoothstep(0.03, 0.6, p.y - super::ground(p.x, p.z));
            (
                0.16 * bough.length.min(2.4) * out * out * clear,
                bough.swings,
            )
        });
        [crown, self.crown, reach, swings]
    }
}

/// A grid of vertices across a tile: rows run along `u`, columns along `v`.
struct Card {
    tile: Tile,
    rows: usize,
    columns: usize,
}

impl Grower<'_> {
    fn card(&mut self, card: Card, point: impl Fn(f32, f32) -> (Vec3, f32, f32)) {
        const FLOATS: usize = 12;
        let count = (card.rows + 1) * (card.columns + 1);
        if self
            .chunks
            .last()
            .is_none_or(|c| c.vertices.len() / FLOATS + count > u16::MAX as usize)
        {
            self.chunks.push(Chunk::default());
        }
        let chunk = self.chunks.last_mut().unwrap();
        let first = (chunk.vertices.len() / FLOATS) as u16;
        let uv = card.tile.uv();
        for row in 0..=card.rows {
            let u = row as f32 / card.rows as f32;
            for column in 0..=card.columns {
                let v = column as f32 / card.columns as f32;
                let (mut p, needle, snow) = point(u, v);
                if !matches!(card.tile, Tile::Bark | Tile::Pillow(_)) {
                    // Low boughs come to rest on the snow instead of cutting into it.
                    p.y = p.y.max(super::ground(p.x, p.z) + 0.03 + 0.06 * v);
                }
                chunk.vertices.extend([
                    p.x,
                    p.y,
                    p.z,
                    uv.x + uv.w * u,
                    uv.y + uv.h * v,
                    needle,
                    snow,
                    self.gain,
                ]);
                chunk.vertices.extend(self.sway.at(p));
            }
        }
        let wide = card.columns as u16 + 1;
        for row in 0..card.rows as u16 {
            for column in 0..card.columns as u16 {
                let a = first + row * wide + column;
                chunk
                    .indices
                    .extend([a, a + 1, a + wide, a + 1, a + wide + 1, a + wide]);
            }
        }
    }

    fn light(&self, tree: &Tree, p: Vec3) -> Light {
        let depth: f32 = self
            .trees
            .iter()
            .map(|other| {
                let own = other.seed == tree.seed;
                other.depth_toward_moon(p) * if own { 1.1 } else { 0.55 }
            })
            .sum();
        let moon = (-depth * 0.85).exp();
        let around = vec2(p.x - tree.foot.x, p.z - tree.foot.z).length();
        let inside = (around / tree.crown(p.y - tree.foot.y).max(0.25)).min(1.);
        let open = 0.3 + 0.7 * inside * inside;
        // Snow on the ground lights the lowest boughs from beneath.
        let bounce = 0.2 * (-(p.y - tree.foot.y).max(0.) / 1.8).exp();
        Light {
            needle: open * (0.78 + 0.95 * moon) + bounce,
            snow: open * (0.72 + moon),
        }
    }

    fn bough(&mut self, tree: &Tree, stem: &Stem, load: f32, detail: &Detail, random: &mut Random) {
        let steps = detail.steps;
        let lights: Vec<Light> = (0..=steps)
            .map(|i| self.light(tree, stem.at(0.1 + 0.9 * i as f32 / steps as f32)))
            .collect();
        let lit = |s: f32| {
            let x = s.clamp(0., 1.) * steps as f32;
            let i = (x as usize).min(steps - 1);
            let f = x - i as f32;
            let mix = |a: f32, b: f32| a + (b - a) * f;
            (
                mix(lights[i].needle, lights[i + 1].needle),
                mix(lights[i].snow, lights[i + 1].snow),
            )
        };
        let length = stem.length;
        // Neighbouring boughs differ in tone, so that a crown reads as layers.
        let tone = random.range(0.72, 1.2);
        // A few boughs carry a sheen of frost toward their tips.
        let frost = if random.range(0., 1.) < 0.2 { 0.18 } else { 0. };
        let lit = |s: f32| {
            let (needle, snow) = lit(s);
            (needle * tone * (0.75 + (0.45 + frost) * s), snow)
        };
        let flip = random.range(0., 1.) < 0.5;
        let half = length * random.range(0.27, 0.36) + 0.06;
        let arch = random.range(0.3, 0.55);
        let twist = random.range(-0.14, 0.14);
        let surface = |s: f32, across: f32| {
            let ripple = 0.2 * (s * 8. + twist * 40. + across.signum()).sin();
            stem.at(s)
                + stem.side * (across * half)
                + Vec3::Y
                    * (half * (twist * across - arch * across * across + ripple * across.abs()))
        };
        self.card(
            Card {
                tile: Tile::Spray(random.index(2)),
                rows: detail.spray.0,
                columns: detail.spray.1,
            },
            |u, v| {
                let v = if flip { 1. - v } else { v };
                let across = v * 2. - 1.;
                let toward = 1. + 0.4 * across * stem.side.dot(MOON);

                let (needle, snow) = lit(u);
                (surface(u, across), needle * toward, snow * load.min(1.))
            },
        );

        let view = (stem.at(0.5) - EYE).normalize();
        for &offset in detail.hanging {
            // Seen edge-on, a card is only a sliver.
            if stem.side.dot(view).abs() < 0.17 {
                continue;
            }
            let fall = (length * random.range(0.42, 0.62) + 0.14) * (1. - 0.35 * offset.abs());
            let lean = random.range(-0.25, 0.25) + offset * 0.5;
            let start = random.range(0., 0.07) + offset.abs() * 0.14;
            let reach = 1. - offset.abs() * 0.24;
            let phase = random.range(0., TAU);
            self.card(
                Card {
                    tile: Tile::Curtain(random.index(2)),
                    rows: steps,
                    columns: detail.curtain,
                },
                |u, v| {
                    let s = start + (reach - start) * u;
                    let (needle, snow) = lit(s);
                    let below = v - atlas::STEM;
                    let p = stem.at(s)
                        + stem.side
                            * (half * offset * (1.6 * u).min(1.)
                                + fall * below * (lean + 0.16 * (u * 7. + phase).sin()))
                        - Vec3::Y * (fall * below + arch * half * offset * offset);
                    (p, needle * (1.2 - 0.8 * v), snow * load.min(1.))
                },
            );
        }
        for &s in detail.ends {
            let size = (length * (0.42 - 0.22 * s) + 0.05) * random.range(0.85, 1.2);
            let center = stem.at(s);
            let tilt = random.range(-0.45, 0.45);
            let curl = random.range(0., 0.7);
            let mirror = if random.range(0., 1.) < 0.5 { -1. } else { 1. };
            let skew = random.range(-0.35, 0.35);
            let (needle, snow) = lit(s);
            self.card(
                Card {
                    tile: Tile::Fan(random.index(4)),
                    rows: detail.fan.0,
                    columns: detail.fan.1,
                },
                |u, v| {
                    let across = u * 2. - 1.;
                    let below = v - atlas::STEM;
                    let p = center
                        + (stem.side + stem.outward * tilt) * (mirror * across * size)
                        + stem.outward
                            * (size
                                * (0.75 * below
                                    - (0.5 + curl) * below * below
                                    - 0.3 * across * across))
                        - Vec3::Y * (size * (1.5 * below + skew * across));
                    (p, needle, snow * load.min(1.))
                },
            );
        }

        let (along, aside) = detail.clumps;
        let mut random = Random::new(random.index(1 << 30) as u32);
        let count = ((along + aside) as f32 * load.min(1.)).round() as usize;
        for i in 0..count {
            let (from, to, size) = if i < along {
                let start = random.range(0.06, 0.6);
                let wander = random.range(-0.08, 0.08);
                let end = (start + random.range(0.26, 0.5)).min(0.98);
                ((start, wander), (end, -wander), random.range(0.055, 0.085))
            } else {
                let start = random.range(0.1, 0.68);
                let toward = if i % 2 == 0 { -1. } else { 1. };
                let end = start + random.range(0.1, 0.2);
                // Snow lies only where the painted twigs reach.
                let outer = toward * atlas::spray_profile(end) * random.range(0.32, 0.5);
                let inner = outer * random.range(0.1, 0.4);
                ((start, inner), (end, outer), random.range(0.032, 0.055))
            };
            let width = (length * size * (1.2 - 0.5 * to.0) * (0.6 + 0.4 * load)).min(0.1);
            let tall = if i < along { 1.1 } else { 0.75 };
            let phase = random.range(0., TAU);
            let path = |u: f32| {
                let s = from.0 + (to.0 - from.0) * u;
                let mut p = surface(s, from.1 + (to.1 - from.1) * u);
                p.y = p.y.max(super::ground(p.x, p.z) + 0.05);
                p
            };
            let heading = (path(1.) - path(0.)).normalize();
            // Snow slides off steep twigs.
            if heading.y.abs() > if i < along { 0.62 } else { 0.45 } {
                continue;
            }
            let sideways = heading.cross(Vec3::Y).normalize();
            // Seen end-on, a mound foreshortens into a blade; the snow painted across the
            // twigs carries those boughs.
            if heading.dot((path(0.5) - EYE).normalize()).abs() > 0.6 {
                continue;
            }
            // On a 1080-line screen.
            let pixels = 540. / (VIEW / 2.).tan() * width / (path(0.5) - EYE).length();
            let (rows, columns) = match pixels {
                ..0.7 => continue,
                ..2.5 => (4, 2),
                _ => (8, 6),
            };
            let shape = |u: f32, v: f32| {
                let around = PI * v;
                let lumps = 1.
                    + 0.24 * (u * 5. + phase).sin()
                    + 0.12 * (u * 11. + v * 7. + phase * 2.).sin()
                    + 0.09 * (v * 11. + u * 5. + phase).cos();
                let swell = width * (u * (1. - u) * 4.).max(0.).sqrt() * lumps;
                path(u)
                    + sideways * (around.cos() * swell)
                    + Vec3::Y * ((around.sin() * tall - 0.12) * swell)
            };
            let (needle, snow) = lit(0.5 * (from.0 + to.0));
            self.card(
                Card {
                    tile: Tile::Pillow(random.index(2)),
                    rows,
                    columns,
                },
                |u, v| {
                    let e = 0.03;
                    // The ends taper to a point, which has no slope of its own.
                    let inner = u.clamp(0.08, 0.92);
                    let run = shape(inner + e, v) - shape(inner - e, v);
                    let over = shape(inner, v + e) - shape(inner, v - e);
                    let normal = run.cross(over).normalize_or_zero();
                    let up = normal.y.max(0.);
                    let sky = 0.2 + 0.95 * up * up;
                    let moon = 0.7 * normal.dot(MOON).max(0.);
                    (shape(u, v), needle, snow * (sky + moon))
                },
            );
        }
    }

    fn trunk(&mut self, tree: &Tree, axis: &impl Fn(f32) -> Vec3, detail: &Detail) {
        let girth = tree.girth();
        let open = self.light(tree, tree.foot + vec3(0., tree.height * 0.02, girth));
        let turn = tree.seed as f32;
        self.card(
            Card {
                tile: Tile::Bark,
                rows: detail.trunk.0,
                columns: detail.trunk.1,
            },
            |u, v| {
                let flare = 1. + 0.8 * (-u * 22.).exp();
                let angle = v * TAU + (turn % 0.7);
                let out = vec3(angle.cos(), 0., angle.sin());
                let p = axis(u) - Vec3::Y * ((0.05 + 0.06 * tree.height) * (1. - u))
                    + out * (girth * flare * (1. - u * 0.93));
                let moon = 0.35 + 0.65 * out.dot(MOON).max(0.);
                let hidden = 1. - 0.6 * ((u - tree.skirt * 0.6) / 0.08).clamp(0., 1.);
                (
                    p,
                    (0.25 + 0.9 * moon * open.needle) * hidden,
                    open.snow * moon * hidden,
                )
            },
        );
    }

    fn feather(&mut self, from: Vec3, heading: Vec3, length: f32, light: (f32, f32), pick: usize) {
        let up = (Vec3::Y - heading * heading.y).normalize_or_zero();
        let up = if up == Vec3::ZERO { Vec3::X } else { up };
        self.card(
            Card {
                tile: Tile::Feather(pick),
                rows: 2,
                columns: 1,
            },
            |u, v| {
                let p = from + heading * (length * u) - up * (length * 0.5 * (v - 0.24));
                (p, light.0, light.1)
            },
        );
    }

    fn grow(&mut self, tree: &Tree) {
        let mut random = Random::new(tree.seed * 7919 + 77);
        let far = (tree.foot - EYE).length();
        let detail = if far < 27. {
            &NEAR
        } else if far < 52. {
            &MIDDLE
        } else {
            &FAR
        };
        // Averaging thins fine sprays as they shrink, so distant ones count for more.
        let shrink = (far * THINNING * tree.radius.recip()).log2().max(0.);
        self.gain = 1. + 0.4 * shrink;
        let lean = WIND * random.range(0.0, 0.045)
            + vec3(random.range(-0.02, 0.02), 0., random.range(-0.02, 0.02));
        let crook = if tree.form == Form::Worn {
            0.035
        } else {
            0.012
        };
        let phase = random.range(0., TAU);
        let mut apart = Random::new(tree.seed * 31 + 9);
        self.sway = Sway {
            tree: *tree,
            crown: apart.swings(tree.swings()),
            bough: None,
        };
        let (foot, height) = (tree.foot, tree.height);
        let axis = move |t: f32| {
            let bend = height * crook * t;
            foot + Vec3::Y * (height * t)
                + lean * (height * t * t)
                + vec3(
                    (t * 7. + phase).sin() * bend,
                    0.,
                    (t * 5. + phase * 2.).cos() * bend,
                )
        };
        self.trunk(tree, &axis, detail);
        let count = detail.boughs[tree.form as usize];
        let fuller = random.range(0., TAU);
        let holes: Vec<(f32, f32, f32)> = (0..if tree.form == Form::Worn { 5 } else { 0 })
            .map(|_| {
                (
                    random.range(0.12, 0.75),
                    random.range(0., TAU),
                    random.range(0.05, 0.1),
                )
            })
            .collect();
        for i in 0..count {
            let t = ((i as f32 + random.range(0., 1.)) / count as f32).powf(0.92);
            let angle = i as f32 * GOLDEN_ANGLE + phase + random.range(-0.26, 0.26);
            let gap = holes
                .iter()
                .any(|(at, toward, size)| (t - at).abs() < *size && (angle - toward).cos() > 0.55);
            if gap {
                continue;
            }
            let lopsided = 1. + 0.13 * (angle - fuller).cos();
            let uneven = random.range(0.55, 1.3) * (1. + 0.2 * (t * 13. + angle + fuller).sin());
            let length = tree.radius * tree.reach(t) * lopsided * uneven.min(1.22);
            let outward = vec3(angle.cos(), 0., angle.sin());
            let leeward = outward.dot(WIND);
            let load = random.range(0.25, 1.15) * (0.92 - 0.22 * leeward) * (1.1 - 0.25 * t);
            let (rise, drop) = match tree.form {
                Form::Fir => (
                    between(&[(0., -0.05), (0.4, 0.12), (0.8, 0.36), (1., 0.75)], t),
                    between(&[(0., 0.62), (1., 0.24)], t),
                ),
                _ => (
                    between(
                        &[(0., 0.18), (0.2, 0.27), (0.5, 0.44), (0.8, 0.62), (1., 0.8)],
                        t,
                    ),
                    between(&[(0., 0.8), (0.5, 0.68), (0.8, 0.4), (1., 0.1)], t),
                ),
            };
            let mut stem = Stem {
                root: axis(tree.skirt + (1. - tree.skirt) * t * 0.965),
                outward,
                side: vec3(-angle.sin(), 0., angle.cos()),
                length: length.max(0.16),
                rise: rise + tree.pitch * (1. - 0.6 * t) + random.range(-0.16, 0.16),
                drop: drop + 0.13 * load + 0.07 * (angle * 2. + phase).sin(),
                sweep: random.range(-0.2, 0.2),
                waver: random.range(0., TAU),
            };
            let tip = stem.at(1.);
            let buried = super::ground(tip.x, tip.z) + 0.12 - tip.y;
            // A bough that would meet the ground leaves the trunk higher and still arches.
            stem.rise += (buried / stem.length).clamp(0., 0.7);
            let tip = stem.at(1.);
            let buried = super::ground(tip.x, tip.z) + 0.12 - tip.y;
            stem.drop -= (buried / stem.length).max(0.);
            let slow = (0.52 / stem.length.max(0.4).sqrt()).min(0.8) * 3600.;
            self.sway.bough = Some(Bough {
                root: stem.root,
                length: stem.length,
                swings: apart.swings(slow),
            });
            self.bough(tree, &stem, load, detail, &mut random);
            if detail.feathers && random.range(0., 1.) < 0.6 {
                let s = random.range(0.72, 0.95);
                let light = self.light(tree, stem.at(1.));
                let heading = (outward
                    + stem.side * random.range(-0.9, 0.9)
                    + Vec3::Y * random.range(-0.6, 0.))
                .normalize();
                let pick = random.index(2);
                let size = stem.length * random.range(0.18, 0.32);
                self.feather(stem.at(s), heading, size, (light.needle, light.snow), pick);
            }
        }
        self.sway.bough = None;
        let tip = self.light(tree, axis(1.));
        for k in 0..2 {
            let heading = (Vec3::Y + lean * 3.).normalize();
            let angle = phase + k as f32 * 1.6;
            let away = vec3(angle.cos(), 0., angle.sin()) * 0.08;
            let size = height * 0.04;
            self.feather(
                axis(0.972),
                (heading + away).normalize(),
                size,
                (tip.needle, tip.snow),
                k,
            );
        }
        if tree.form != Form::Sapling {
            for _ in 0..detail.stubs {
                let t = random.range(0.04, tree.skirt.max(0.1) + 0.05);
                let angle = random.range(0., TAU);
                let out = vec3(angle.cos(), 0., angle.sin());
                let side = vec3(-angle.sin(), 0., angle.cos());
                let length = tree.radius * random.range(0.2, 0.5);
                let root = axis(t);
                self.card(
                    Card {
                        tile: Tile::Bark,
                        rows: 3,
                        columns: 1,
                    },
                    |u, v| {
                        let wide = 0.03 * (1.1 - u) * (v * 2. - 1.);
                        let p = root + out * (length * u) - Vec3::Y * (length * 0.45 * u * u)
                            + (side + Vec3::Y) * wide;
                        (p, 0.3, 0.3)
                    },
                );
            }
        }
    }
}

impl Random {
    /// About so many swings an hour, and in the fraction where in one it starts.
    fn swings(&mut self, about: f32) -> f32 {
        (about * self.range(0.7, 1.3)).floor() + self.range(0., 0.99)
    }
}

/// How soon fine sprays thin out, in crown radii per metre of distance.
const THINNING: f32 = 0.055;

pub struct Stand {
    pub trees: StaticGeometry,
    /// Moonlight that reaches the ground through the crowns.
    pub shadow: Drawing,
}

pub fn upload(trees: &[Tree], from_moon: Mat4) -> Stand {
    let mut order: Vec<&Tree> = trees.iter().collect();
    order.sort_by(|a, b| {
        (a.foot - EYE)
            .length_squared()
            .total_cmp(&(b.foot - EYE).length_squared())
    });
    let mut grower = Grower {
        trees,
        chunks: vec![],
        gain: 1.,
        sway: Sway {
            tree: trees[0],
            crown: 0.,
            bough: None,
        },
    };
    for tree in order {
        grower.grow(tree);
    }
    let constants = super::snow::constants();
    let look = Look {
        vertex: &(constants.clone() + &wind::shader() + include_str!("needles.vert")),
        fragment: &(constants.clone() + include_str!("needles.frag")),
        attributes: &[
            VertexAttribute::new("position", VertexFormat::Float3),
            VertexAttribute::new("texcoord", VertexFormat::Float2),
            VertexAttribute::new("light", VertexFormat::Float3),
            VertexAttribute::new("sway", VertexFormat::Float4),
        ],
        textures: &[(
            "Atlas",
            Texture::Painted(Painting {
                texels: atlas::paint(),
                size: atlas::SIZE as u32,
                wrap: TextureWrap::Clamp,
            }),
        )],
        blend: Blend::Coverage,
    };
    let trees = StaticGeometry::upload(&look, grower.chunks);
    let shadow = trees.shadow(
        &look,
        &(constants + include_str!("shadow.frag")),
        from_moon,
        2048,
    );
    Stand { trees, shadow }
}
