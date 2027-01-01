//! What stands on the floor at each stop of the year, and the store of shapes it is made from.
use super::fungi::{mushroom, Body, Home, AGES, KINDS};
use super::ground::{self, along_log, breadth, course, height, level, log_skin, on_log, up, EYE};
use super::grow::{self, SPIRES, TREES};
use super::shape::Shape;
use super::tree::{tree, Bounds, Node};
use lull::loam_state::{chance, events, snow, Happening, PASSAGE, STAY, STOPS};
use lull::noise::{fractal, mix};
use lull::rest;
use macroquad::prelude::{vec2, vec3, Mat4, Quat, Vec3};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::f32::consts::{PI, TAU};
use std::ops::Range;
use std::sync::atomic::{AtomicU32, Ordering};

/// Texels to a row of what is told to the shaders.
pub const ACROSS: usize = 2048;

/// Shapes, boxed for the rays, as only the card needs them.
pub struct Texels {
    pub nodes: Vec<f32>,
    pub faces: Vec<f32>,
}
/// Rows of both, so that neither has to move as it grows, which would take twice its room.
const ROWS: [usize; 2] = [913, 3209];
pub struct Store {
    texels: Texels,
    shapes: Vec<Kept>,
}
#[derive(Clone, Copy)]
pub struct Kept {
    pub root: u32,
    pub measure: Measure,
    pub bounds: Bounds,
}

fn pack(a: f32, b: f32) -> f32 {
    let step = |x: f32| (x.clamp(0., 1.) * STEPS).round();
    step(a) * (STEPS + 1.) + step(b)
}
/// A direction in two numbers.
fn folded(n: Vec3) -> f32 {
    let n = n / (n.x.abs() + n.y.abs() + n.z.abs()).max(1e-9);
    let (x, z) = if n.y < 0. {
        (
            (1. - n.z.abs()) * 1_f32.copysign(n.x),
            (1. - n.x.abs()) * 1_f32.copysign(n.z),
        )
    } else {
        (n.x, n.z)
    };
    pack(x * 0.5 + 0.5, z * 0.5 + 0.5)
}

/// How finely a box is told: in so many steps each way.
pub const STEPS: f32 = 4095.;
/// The most triangles in one box.
pub const MOST: usize = 2;
/// How far over its edges a box within a shape reaches, in steps, and a triangle, of its sides:
/// a ray on the line between two may slip through both.
pub const OVER: f32 = 0.2;
pub const SLACK: f32 = 1e-4;
/// Marks where a tree ends; no other node tells this.
pub const END: f32 = -0.5;

/// The measure of what is to be told in steps: where it begins, and how long a step is.
#[derive(Clone, Copy)]
pub struct Measure {
    pub low: Vec3,
    pub step: f32,
}
impl Measure {
    fn of(bounds: Bounds) -> Self {
        let step = (bounds.high - bounds.low).max_element() / (STEPS - 2.);
        Self {
            low: bounds.low - step,
            step,
        }
    }
    fn told(self, at: Vec3) -> Vec3 {
        (at - self.low) / self.step
    }
}

impl Store {
    pub async fn keep(&mut self, shape: &Shape) -> usize {
        let corner = |i: u32| &shape.points[i as usize];
        let boxes: Vec<_> = shape
            .faces
            .iter()
            .map(|(face, _)| {
                face.iter().fold(Bounds::NONE, |bounds, i| {
                    let at = corner(*i).at;
                    bounds.with(Bounds { low: at, high: at })
                })
            })
            .collect();
        let (nodes, order) = tree(&boxes, MOST, vec3(0., 1., 0.3)).await;
        let measure = Measure::of(nodes[0].bounds);
        let Measure { low, step } = measure;
        let Texels { nodes: told, faces } = &mut self.texels;
        told.extend([low.x, low.y, low.z, step]);
        let root = told.len() / 4;
        let first = faces.len() / 16;
        tell(told, &nodes, measure, |node| {
            (first as u32 + node.first) * 8 + node.count
        });
        for i in order {
            let (face, stuff) = &shape.faces[i as usize];
            let [a, b, c] = face.map(corner);
            let from = measure.told(a.at);
            for (at, normal) in [
                (from, a.normal),
                (measure.told(b.at) - from, b.normal),
                (measure.told(c.at) - from, c.normal),
            ] {
                faces.extend([at.x, at.y, at.z, folded(normal)]);
            }
            faces.extend([a, b, c].map(|point| pack(point.on[0], point.on[1])));
            faces.push(*stuff);
        }
        self.shapes.push(Kept {
            root: root as u32,
            measure,
            bounds: nodes[0].bounds,
        });
        self.shapes.len() - 1
    }
}

/// One texel to a node, and one for the end.
fn tell(texels: &mut Vec<f32>, nodes: &[Node], measure: Measure, held: impl Fn(&Node) -> u32) {
    let root = texels.len() / 4;
    for node in nodes {
        let low = measure.told(node.bounds.low).floor().max(Vec3::ZERO);
        let high = measure
            .told(node.bounds.high)
            .ceil()
            .min(Vec3::splat(STEPS));
        let both = low * (STEPS + 1.) + high;
        let last = if node.count > 0 {
            -(held(node) as f32)
        } else {
            let skip = if node.skip < 0 {
                nodes.len()
            } else {
                node.skip as usize
            };
            (root + skip) as f32
        };
        texels.extend([both.x, both.y, both.z, last]);
    }
    texels.extend([0., 0., 0., END]);
}

/// All shapes, and which of them are of each sort.
pub struct Library {
    pub shapes: Vec<Kept>,
    /// The water's skin, which is also drawn.
    pub skin: Shape,
    pub water: usize,
    land: usize,
    fixed: Vec<usize>,
    /// Where the roots of the great tree come out of the ground, by `patch`.
    rooted: HashSet<(i32, i32)>,
    rocks: Range<usize>,
    /// Of each tree, from flat to curled.
    leaves: Range<usize>,
    /// Leaves that have sunk together.
    mats: Range<usize>,
    litter: Range<usize>,
    crumbs: Range<usize>,
    moss: Range<usize>,
    twigs: Range<usize>,
    branches: Range<usize>,
    fronds: Range<usize>,
    sorrels: Range<usize>,
    grasses: Range<usize>,
    sprouts: Range<usize>,
    flowers: Range<usize>,
    /// Of each of `SPIRES`, `SPIRES_ALIKE` many.
    foxgloves: Range<usize>,
    acorns: Range<usize>,
    cones: Range<usize>,
    /// Deep snow, and what lies on the fallen trunk, each rock, and what fungi there are in winter.
    drift: usize,
    log_snow: usize,
    rock_snow: Range<usize>,
    fungi_snow: usize,
    /// Places on the upper side of each rock, and which way they face.
    rock_tops: Vec<Vec<(Vec3, Vec3)>>,
    /// Of each kind, its ages, and of each age so many.
    fungi: usize,
}
fn patch(x: f32, away: f32) -> (i32, i32) {
    ((x * 4.).floor() as i32, (away * 4.).floor() as i32)
}
/// Where foxgloves stand, and how large.
const FOXGLOVES: [(f32, f32, f32); 5] = [
    (-4.9, 20.4, 0.80),
    (-3.6, 22.3, 0.95),
    (-6.1, 22.9, 0.90),
    (4.3, 24.6, 0.95),
    (-10.4, 19.6, 0.75),
];
const CURLS: usize = 5;
/// How many patches of sunken litter are shaped, and how wide each is.
const MATS: usize = 8;
const MAT: f32 = 2.1;
/// Of each kind at each age, so many shapes, and so many of each stage of a foxglove.
const ALIKE: usize = 3;
const SPIRES_ALIKE: usize = 2;
/// How deep snow is, of 1, when it hides the ground.
const DEEP: f32 = 0.5;
/// The kinds that stand through the snow.
fn wintry() -> impl Iterator<Item = usize> {
    (0..KINDS.len()).filter(|which| KINDS[*which].wintry)
}
/// Of all fungi, each kind at each age so many times, the one of that number.
fn grown(i: usize) -> Shape {
    mushroom(i / (AGES * ALIKE), i / ALIKE % AGES, i as u64 + 11)
}

struct Making<'a> {
    store: Store,
    /// What share of all is made, in thousandths.
    made: &'a AtomicU32,
}
impl Making<'_> {
    async fn many(&mut self, count: usize, make: impl Fn(u64) -> Shape) -> Range<usize> {
        let first = self.store.shapes.len();
        for i in 0..count {
            let shape = make(i as u64);
            self.store.keep(&shape).await;
            let faces = self.store.texels.faces.len() as f32;
            let made = 1000. * faces / (ROWS[1] * ACROSS * 4) as f32;
            self.made.store(made as u32, Ordering::Relaxed);
            rest().await;
        }
        first..self.store.shapes.len()
    }
}

/// Trees that stand in sight: across, away, how thick, how many roots, and how finely shaped.
pub const TRUNKS: [(f32, f32, f32, usize, usize); 9] = [
    (11.9, 22.5, 3.1, 6, 320),
    (-13.5, 38., 2.3, 5, 200),
    (1.5, 56., 2.0, 5, 160),
    (15.5, 50., 2.2, 5, 160),
    (-5.5, 72., 2.4, 5, 120),
    (-26., 60., 2.8, 5, 120),
    (30., 74., 2.6, 5, 120),
    (9., 88., 2.2, 4, 90),
    (-15., 95., 2.4, 4, 90),
];

impl Library {
    pub async fn make(made: &AtomicU32) -> (Self, Texels) {
        let [nodes, faces] = ROWS.map(|rows| Vec::with_capacity(rows * ACROSS * 4));
        let mut making = Making {
            store: Store {
                texels: Texels { nodes, faces },
                shapes: Vec::new(),
            },
            made,
        };
        let water = making.many(1, |_| ground::water()).await.start;
        let land = making.many(1, |_| ground::land()).await.start;
        let mut fixed = Vec::new();
        let rooted = RefCell::new(HashSet::new());
        let root = |shape: Shape| {
            rooted.borrow_mut().extend(
                (shape.points.iter())
                    .filter(|p| (0.08..1.5).contains(&(p.at.y - height(p.at.x, -p.at.z))))
                    .map(|p| patch(p.at.x, -p.at.z)),
            );
            shape
        };
        for (i, (x, away, radius, roots, fine)) in TRUNKS.into_iter().enumerate() {
            let foot = vec3(x, height(x, away), -away);
            let seed = i as f32 * 1.37 + 0.4;
            fixed.extend(
                making
                    .many(1, |_| {
                        let trunk =
                            ground::trunk(radius, 46., roots, seed, fine).moved(|p| p + foot);
                        if i == 0 {
                            root(trunk)
                        } else {
                            trunk
                        }
                    })
                    .await,
            );
        }
        let (x, away, radius, ..) = TRUNKS[0];
        fixed.extend(
            making
                .many(7, |i| {
                    let turn = 2.2 + i as f32 * 0.62 + 0.3 * chance(i, 5);
                    let from = vec3(x + turn.cos() * radius, 0., -away - turn.sin() * radius);
                    root(ground::root(
                        from,
                        turn,
                        4.5 + 3.5 * chance(i, 6),
                        0.42 + 0.25 * chance(i, 7),
                        i as f32,
                    ))
                })
                .await,
        );
        let log = ground::log();
        fixed.extend(making.many(1, |_| log.clone()).await);
        let log_snow = making.many(1, |_| log.snowed(0.62, 0.27)).await.start;
        let shapes = ground::rocks();
        let rocks = making
            .many(shapes.len(), |i| shapes[i as usize].clone())
            .await;
        let rock_snow = making
            .many(shapes.len(), |i| shapes[i as usize].snowed(0.42, 0.62))
            .await;
        let tops = |shape: &Shape| {
            let around = |p: Vec3| (p.x.hypot(p.z)).min(1.);
            let up = shape
                .points
                .iter()
                .enumerate()
                .filter(|(i, p)| p.normal.y > 0.35 && chance(*i as u64, 77) < around(p.at));
            up.map(|(_, p)| (p.at, p.normal)).collect()
        };
        let rock_tops = shapes.iter().map(tops).collect();
        let library = Self {
            water,
            land,
            fixed,
            rooted: rooted.take(),
            rocks,
            leaves: making
                .many(TREES.len() * CURLS, |i| {
                    let (tree, curl) = (i as usize / CURLS, i as usize % CURLS);
                    grow::leaf(TREES[tree], i * 7 + 3, 0.12 + 0.24 * curl as f32)
                })
                .await,
            mats: making.many(MATS, |i| grow::mat(i + 1, 26, MAT)).await,
            litter: making.many(4, |i| grow::litter(i + 1, 46, 2.6)).await,
            crumbs: making.many(4, |i| grow::crumbs(i + 1, 90, 1.5)).await,
            moss: making
                .many(6, |i| {
                    grow::moss(i + 1, 0.62, 0.15 + 0.05 * (i % 3) as f32, i > 2)
                })
                .await,
            twigs: making
                .many(8, |i| {
                    grow::twig(i + 40, 0.9 + 0.35 * i as f32, 0.022 + 0.006 * i as f32, 22)
                })
                .await,
            branches: making
                .many(4, |i| {
                    grow::branch(i + 70, 4.5 + 1.8 * i as f32, 0.06 + 0.025 * i as f32)
                })
                .await,
            fronds: making
                .many(5, |i| grow::frond(i + 1, 4.6 + 0.5 * i as f32))
                .await,
            sorrels: making.many(10, |i| grow::sorrel(i + 1)).await,
            grasses: making.many(4, |i| grow::grass(i + 1, 16, 2.1)).await,
            sprouts: making
                .many(9, |i| grow::sprout(i + 1, 3 + i % 4, 1.1 + 0.14 * i as f32))
                .await,
            flowers: making.many(8, |i| grow::windflower(i + 1)).await,
            foxgloves: making
                .many(SPIRES.len() * SPIRES_ALIKE, |i| {
                    let (spire, own) = (i as usize / SPIRES_ALIKE, i as usize % SPIRES_ALIKE);
                    grow::foxglove(own as u64 + 1, SPIRES[spire])
                })
                .await,
            acorns: making.many(4, |i| grow::acorn(i + 1)).await,
            cones: making.many(2, |i| grow::cone(i + 1)).await,
            drift: making
                .many(1, |_| ground::drift(TRUNKS.iter().map(|t| (t.0, t.1, t.2))))
                .await
                .start,
            log_snow,
            rock_snow,
            rock_tops,
            fungi_snow: making
                .many(wintry().count() * AGES * ALIKE, |i| {
                    let which = wintry().nth(i as usize / (AGES * ALIKE)).unwrap();
                    let on = grown(which * AGES * ALIKE + i as usize % (AGES * ALIKE));
                    on.snowed(0.07, 0.45)
                })
                .await
                .start,
            fungi: making
                .many(KINDS.len() * AGES * ALIKE, |i| grown(i as usize))
                .await
                .start,
            shapes: making.store.shapes,
            skin: ground::water(),
        };
        (library, making.store.texels)
    }
}

impl Library {
    /// Where the stones among these are, and how big.
    pub fn stones(&self, things: &[Thing]) -> Vec<super::stream::Stone> {
        things
            .iter()
            .filter(|thing| self.rocks.contains(&thing.shape))
            .map(|thing| {
                (
                    thing.placed.w_axis.truncate(),
                    thing.placed.x_axis.truncate().length(),
                )
            })
            .collect()
    }
}

/// One shape as it stands.
#[derive(Clone, Copy)]
pub struct Thing {
    pub shape: usize,
    pub placed: Mat4,
    /// What the shaders color it by, each stuff in its own way.
    pub seed: [f32; 3],
    /// Of a new mushroom: which it is, from 1, and how far the passage into this stop has got when it
    /// starts to come up.
    pub rises: Option<(usize, f32)>,
}
/// The second seed of a plant, and of the snow on a mushroom, by which `order.frag` knows it: below zero,
/// also with a number under 1 of its own added.
const PLANT: f32 = -1.;
/// How much of the passage a mushroom takes to come up.
pub const RISING: f32 = 0.22;

/// The part of the year each stop is in.
struct Moment {
    stop: u64,
    season: u64,
    year: u64,
}

struct Scatter<'a> {
    library: &'a Library,
    things: Vec<Thing>,
    now: Moment,
    /// Where mushrooms stand, how wide they are, and of which troop.
    taken: Vec<(Vec3, f32, u64)>,
}

/// How far from the middle of the picture anything is seen, by how far away it is.
fn edge(away: f32) -> f32 {
    0.72 * away + 3.5
}

/// Stretched, pressed and pushed askew by about so much, for no two that come of one shape to be alike.
fn unlike(slot: u64, much: f32) -> Mat4 {
    let c = |k: u64| (chance(slot, k + 500) - 0.5) * much;
    Mat4::from_cols(
        vec3(1. + c(0), 0., 0.5 * c(1)).extend(0.),
        vec3(0.8 * c(2), 1. + c(3), 0.8 * c(4)).extend(0.),
        vec3(0.5 * c(5), 0., 1. + c(6)).extend(0.),
        Vec3::ZERO.extend(1.),
    )
}

/// Whether moss covers the ground there.
fn mossy(x: f32, away: f32) -> bool {
    let field = fractal(x * 0.33 + 50., away * 0.33, 3);
    let damp = 0.22 * (-((x - course(away)).abs() - 2.4).max(0.) * 0.35).exp();
    field + damp > 0.60
}

/// Turned so that its y stands along `normal`.
fn upright(normal: Vec3, spin: f32) -> Quat {
    Quat::from_rotation_arc(Vec3::Y, normal) * Quat::from_rotation_y(spin)
}

impl Scatter<'_> {
    fn put(&mut self, shape: usize, at: Vec3, turned: Quat, scale: f32, seed: [f32; 3]) {
        self.things.push(Thing {
            shape,
            placed: Mat4::from_scale_rotation_translation(Vec3::splat(scale), turned, at),
            seed,
            rises: None,
        });
    }

    /// A place on the floor in sight, more of them near.
    fn spot(slot: u64, near: f32, far: f32) -> (f32, f32) {
        let away = near * (far / near).powf(chance(slot, 0).powf(0.85));
        let x = (chance(slot, 1) * 2. - 1.) * edge(away);
        (x, away)
    }

    fn dry(x: f32, away: f32) -> bool {
        (x - course(away)).abs() > breadth(away) + 0.1
    }

    fn stones(&mut self) {
        let rocks = self.library.rocks.clone();
        let mut lay = |x: f32, away: f32, sunk: f32, scale: f32, k: u64| {
            let floor = if Self::dry(x, away) {
                height(x, away)
            } else {
                level(away) - 0.3
            };
            let at = vec3(x, floor + scale * (0.5 - sunk), -away);
            let turned = Quat::from_rotation_y(chance(k, 2) * TAU)
                * Quat::from_rotation_x((chance(k, 3) - 0.5) * 0.5);
            let shape = rocks.start + (chance(k, 4) * rocks.len() as f32) as usize;
            self.put(
                shape,
                at,
                turned,
                scale,
                [chance(k, 5), level(away), chance(k, 6)],
            );
        };
        // The lips it falls over.
        for (n, (at, run, _)) in ground::FALLS.into_iter().enumerate() {
            for i in 0..7 {
                let k = 9000 + n as u64 * 50 + i;
                let side = (i as f32 / 6. - 0.5) * 2.;
                let x = course(at) + side * (breadth(at) + 0.75);
                let middle = 1. - side.abs();
                lay(
                    x,
                    at + run + 0.35 + 0.35 * chance(k, 0),
                    0.42 + 0.55 * middle,
                    0.62 + 0.35 * chance(k, 1) + 0.3 * side.abs(),
                    k,
                );
            }
        }
        // Along its banks, and in it.
        for k in 9200..9330 {
            let away = 4.5 + 42. * chance(k, 0).powf(1.5);
            let side = if chance(k, 1) < 0.5 { -1. } else { 1. };
            let scale = 0.18 + 0.75 * chance(k, 7).powi(3);
            let x = course(away) + side * (breadth(away) + 0.25 + (chance(k, 8) - 0.4) * 1.1);
            // Nothing big stands before the water.
            let scale = if away < 12. && side > 0. {
                scale.min(0.4)
            } else {
                scale
            };
            lay(x, away, 0.35, scale, k);
        }
        for k in 9400..9620 {
            let away = 4. + 38. * chance(k, 0).powf(1.4);
            let x = course(away) + (chance(k, 1) * 2. - 1.) * breadth(away) * 1.05;
            let scale = 0.07 + 0.22 * chance(k, 7).powi(3);
            lay(x, away, 0.35, scale, k);
        }
        for k in 9700..9730 {
            let (x, away) = Self::spot(k, 9., 70.);
            if Self::dry(x, away) {
                lay(x, away, 0.55, 0.35 + 1.1 * chance(k, 7).powi(3), k);
            }
        }
    }

    async fn mosses(&mut self) {
        let moss = self.library.moss.clone();
        let lay = |s: &mut Self, at: Vec3, normal: Vec3, scale: f32, k: u64| {
            let shape =
                moss.start + (chance(k, 11) * 3.) as usize + if at.z < -19. { 3 } else { 0 };
            let lush = 0.5 + 0.5 * chance(k / 40, 12);
            s.put(
                shape,
                at,
                upright(normal, chance(k, 13) * TAU),
                scale,
                [lush * chance(k, 14), 0., chance(k, 15)],
            );
        };
        // On the floor, in cushions that run together.
        let mut cells = Vec::new();
        let mut away = 4_f32;
        while away < 46. {
            let wide = 0.62 * (0.9 + 0.022 * away);
            let across = (edge(away) / wide) as i32;
            cells.extend((-across..=across).map(|i| (i as f32 * wide, away, wide)));
            away += wide * 0.9;
        }
        for (i, (x, away, wide)) in cells.into_iter().enumerate() {
            if i % 250 == 0 {
                rest().await;
            }
            let k = 200_000 + i as u64;
            let x = x + wide * (chance(k, 0) - 0.5);
            let away = away + wide * (chance(k, 1) - 0.5);
            if Self::dry(x, away) && mossy(x, away) {
                let at = vec3(x, height(x, away) - 0.02, -away);
                lay(
                    self,
                    at,
                    up(x, away),
                    wide / 0.62 * (1. + 0.7 * chance(k, 16)),
                    k,
                );
            }
        }
        rest().await;
        // On stones big enough to have lain there long.
        for (i, stone) in self.things.clone().into_iter().enumerate() {
            let Some(which) = stone
                .shape
                .checked_sub(self.library.rocks.start)
                .filter(|i| *i < self.library.rocks.len())
            else {
                continue;
            };
            let size = stone.placed.x_axis.truncate().length();
            let slot = 36_000_000 + i as u64 * 1000;
            let share = chance(slot, 17);
            if size < 0.34 || share < 0.2 {
                continue;
            }
            let tops = &self.library.rock_tops[which];
            let turned = stone.placed.to_scale_rotation_translation().1;
            for j in 0..(70. * size * size) as u64 {
                let k = slot + j;
                let (at, normal) = tops[(chance(k, 0) * tops.len() as f32) as usize];
                let (at, normal) = (stone.placed.transform_point3(at), turned * normal);
                let field = fractal(at.x * 0.9 + 9., at.z * 0.9 + at.y, 3) + 0.25 * normal.y;
                if field > 0.82 - 0.24 * share && at.y > level(-at.z) + 0.25 {
                    lay(
                        self,
                        at - normal * 0.02,
                        normal,
                        0.45 + 0.35 * chance(k, 16),
                        k,
                    );
                }
            }
        }
        rest().await;
        // On the fallen trunk.
        for k in 30_000..31_100 {
            let v = chance(k, 0);
            let turn = (chance(k, 1) - 0.5) * 3.4;
            let (at, normal) = log_skin(v, turn);
            let field = fractal(v * 14., turn * 0.9 + 4., 3) + 0.22 * turn.cos();
            if field > 0.52 {
                lay(self, at, normal, 0.8 + 0.7 * chance(k, 16), k);
            }
        }
        // Up the foot of the great tree.
        let (x, away, radius, ..) = TRUNKS[0];
        for k in 33_000..33_600 {
            let turn = 0.4 + 3.4 * chance(k, 0);
            let h = 5.5 * chance(k, 1).powi(2);
            let flare = 1. + 0.55 * (-h * 0.6).exp();
            let field = fractal(turn * 3., h * 0.5, 3) + 0.25 * (1. - h / 3.);
            if field > 0.58 {
                let normal = vec3(turn.cos(), 0.35, turn.sin()).normalize();
                let at = vec3(
                    x + turn.cos() * radius * flare,
                    height(x, away) + h - 0.3,
                    -away + turn.sin() * radius * flare,
                );
                lay(self, at, normal, 0.8 + 0.5 * chance(k, 16), k);
            }
        }
    }

    /// The litter. Each leaf falls in one autumn, lies where it fell, and rots where it lies: most of it
    /// sunk together, some still loose on top.
    async fn litter(&mut self) {
        let (leaves, patches) = (self.library.leaves.clone(), self.library.litter.clone());
        let mats = self.library.mats.clone();
        for year in [self.now.year.wrapping_sub(1), self.now.year] {
            rest().await;
            let mut cells = Vec::new();
            let mut away = 3.6_f32;
            while away < 36. {
                let wide = 1.30 * (0.85 + 0.014 * away);
                let across = (edge(away) / wide) as i32 + 1;
                cells.extend((-across..=across).map(|i| (i as f32 * wide, away, wide)));
                away += wide * 0.9;
            }
            for (i, (x, away, wide)) in cells.into_iter().enumerate() {
                let slot = year.wrapping_mul(100_000).wrapping_add(50_000 + i as u64);
                let c = |k: u64| chance(slot, k);
                let (x, away) = (
                    x + wide * 0.8 * (c(0) - 0.5),
                    away + wide * 0.8 * (c(1) - 0.5),
                );
                let fell = year * STOPS + [5, 6, 6, 7][(c(20) * 4.) as usize];
                if fell > self.now.stop || on_log(x, away).is_some() {
                    continue;
                }
                let lain = (self.now.stop - fell) as f32;
                let over = (x - course(away)).abs() - breadth(away);
                // Moss grows through it where it is thin.
                if lain > 12. + 4. * c(21) || over < 0.45 || mossy(x, away) && c(23) < 0.7 {
                    continue;
                }
                let old = (lain / 9. + 0.12 * (c(22) - 0.5)).clamp(0., 1.);
                // It lies as the ground does over its whole width.
                let e = 0.3 * MAT;
                let high = |dx: f32, da: f32| height(x + dx, away + da);
                let (l, r, n, f) = (high(-e, 0.), high(e, 0.), high(0., -e), high(0., e));
                let normal = vec3(l - r, 2. * e, f - n).normalize();
                let y = 0.5 * high(0., 0.) + 0.125 * (l + r + n + f);
                let scale = vec3(if c(24) < 0.5 { -1. } else { 1. }, 1.2 - 0.6 * old, 1.)
                    * (0.9 + 0.3 * c(25));
                self.things.push(Thing {
                    shape: mats.start + (c(26) * mats.len() as f32) as usize,
                    placed: Mat4::from_scale_rotation_translation(
                        scale,
                        upright(normal, c(27) * TAU),
                        vec3(x, y + 0.02 - 0.05 * old, -away),
                    ),
                    seed: [c(32), old, c(33)],
                    rises: None,
                });
            }
            for i in 0..2600 {
                if i % 400 == 0 {
                    rest().await;
                }
                let slot = year.wrapping_mul(100_000).wrapping_add(i);
                let c = |k: u64| chance(slot, k);
                let fell = year * STOPS + [5, 6, 6, 6, 7, 7, 8][(c(20) * 7.) as usize];
                if fell > self.now.stop {
                    continue;
                }
                let lain = (self.now.stop - fell) as f32;
                // Those nearest gone are the first to be missed.
                if lain > 9. + 6. * c(21) {
                    continue;
                }
                let old = (lain / 9. + 0.12 * (c(22) - 0.5)).clamp(0., 1.);
                let (x, away) = Self::spot(slot, 4., 34.);
                let wood = on_log(x, away);
                let wet = !Self::dry(x, away);
                if wet && c(23) < 0.5 || wood.is_some() && c(23) < 0.6 {
                    continue;
                }
                let tree = (c(24).powf(1.8) * TREES.len() as f32) as usize;
                let curl = ((c(25) * (1. - 0.6 * old)) * CURLS as f32) as usize;
                let layer = 0.05 + 0.11 * c(26) * (1. - 0.6 * old);
                let y = wood.unwrap_or_else(|| height(x, away)) + layer;
                let normal = if wood.is_some() { Vec3::Y } else { up(x, away) };
                let loose = 0.45 * (1. - 0.6 * old);
                let turned = upright(normal, c(27) * TAU)
                    * Quat::from_rotation_x(
                        (c(28) - 0.5) * loose + if c(29) < 0.35 { PI } else { 0. },
                    )
                    * Quat::from_rotation_z((c(30) - 0.5) * loose);
                self.things.push(Thing {
                    shape: leaves.start + tree * CURLS + curl,
                    placed: Mat4::from_rotation_translation(turned, vec3(x, y, -away))
                        * unlike(slot, 0.35)
                        * Mat4::from_scale(Vec3::splat(0.75 + 0.4 * c(31) + 0.004 * away)),
                    seed: [c(32), old, c(33)],
                    rises: None,
                });
            }
        }
        // Farther off, whole patches at a time.
        let since = (self.now.season + STOPS - 6) % STOPS;
        for k in 40_000..42_600 {
            if k % 250 == 0 {
                rest().await;
            }
            let away = 24. + 90. * chance(k, 0).powf(1.3);
            let x = (chance(k, 1) * 2. - 1.) * edge(away);
            if Self::dry(x, away) && on_log(x, away).is_none() {
                let shape = patches.start + (chance(k, 11) * patches.len() as f32) as usize;
                let at = vec3(x, height(x, away) + 0.03, -away);
                let old = (since as f32 / 10. + 0.2 * (chance(k, 12) - 0.5)).clamp(0., 1.);
                self.put(
                    shape,
                    at,
                    upright(up(x, away), chance(k, 13) * TAU),
                    0.75 + 0.018 * away,
                    [chance(k, 14), old, chance(k, 15)],
                );
            }
        }
    }

    fn debris(&mut self) {
        let l = self.library;
        for k in 50_000..51_900 {
            let (x, away) = Self::spot(k, 4.2, 40.);
            if !Self::dry(x, away) {
                continue;
            }
            let at = vec3(x, height(x, away) + 0.03, -away);
            let spin = chance(k, 2) * TAU;
            let seed = [chance(k, 3), 0.75 + 0.25 * chance(k, 4), chance(k, 5)];
            let (from, scale, lift) = match k % 19 {
                0..=9 => (&l.crumbs, 1., 0.),
                10..=15 => (&l.twigs, 0.8 + 0.6 * chance(k, 6), 0.12 * chance(k, 7)),
                16 => (&l.acorns, 1., 0.08),
                17 if k % 5 == 0 => (&l.cones, 0.9, 0.12),
                18 if k % 5 == 0 && (x - course(away)).abs() > breadth(away) + 1.2 && away > 9. => {
                    (&l.branches, 1., 0.12)
                }
                _ => continue,
            };
            let mut turned = upright(up(x, away), spin);
            if k % 19 == 16 {
                turned *= Quat::from_rotation_x(1.2);
            }
            // Nothing long lies over the creek right before the lens.
            if away < 9. && lift > 0. && (x - course(away)).abs() < breadth(away) + 2.4 {
                continue;
            }
            let shape = from.start + (chance(k, 8) * from.len() as f32) as usize;
            self.put(shape, at + Vec3::Y * lift, turned, scale, seed);
        }
    }

    /// Ferns, sorrel, grass, seedlings and spring flowers, each in its months.
    fn greens(&mut self) {
        let season = self.now.season as usize;
        let l = self.library;
        let first = self.things.len();
        // How many of its full number of each show, and how yellow they are, through the year.
        let ferns = [0., 0.1, 0.5, 1., 1., 1., 1., 0.9, 0.5, 0., 0., 0.];
        let fern_old = [0.9, 0., 0., 0., 0.05, 0.3, 0.75, 1., 1., 1., 1., 1.];
        let sorrel = [0.3, 0.7, 1., 1., 1., 0.9, 0.7, 0.5, 0.3, 0.05, 0., 0.05];
        let grass = [0.5, 0.7, 1., 1., 1., 1., 0.9, 0.8, 0.6, 0.35, 0.15, 0.2];
        let grass_old = [1., 0.4, 0.1, 0., 0.1, 0.25, 0.45, 0.6, 0.75, 1., 1.25, 1.2];
        let flowers = [0., 0.45, 0.5, 0., 0., 0., 0., 0., 0., 0., 0., 0.];
        let sprouts = [0.1, 0.5, 1., 1., 1., 0.9, 0.5, 0.2, 0., 0., 0., 0.];
        for (i, (x, away, scale)) in [
            (-10.5, 21., 1.0),
            (-7.6, 31.5, 1.05),
            (6.2, 33., 0.9),
            (-15., 30., 1.2),
            (13.5, 30., 1.1),
            (-2.5, 44., 1.1),
            (-19., 46., 1.3),
            (11., 42., 1.2),
            (20., 48., 1.3),
            (4.5, 62., 1.3),
            (-9., 58., 1.4),
        ]
        .into_iter()
        .enumerate()
        {
            let foot = vec3(x, height(x, away) - 0.05, -away);
            for j in 0..9 {
                let k = 60_000 + i as u64 * 20 + j;
                if chance(k, 0) > ferns[season] {
                    continue;
                }
                let round = j as f32 * TAU / 9. + 0.5 * chance(k, 1);
                // One that comes straight at the lens is a pale board.
                if vec2(round.sin(), round.cos()).dot(vec2(-x, away).normalize()) > 0.7 {
                    continue;
                }
                let turned = Quat::from_rotation_y(round)
                    * Quat::from_rotation_x(-0.35 + 0.4 * chance(k, 2) + 0.35 * fern_old[season]);
                let shape = l.fronds.start + (chance(k, 3) * l.fronds.len() as f32) as usize;
                let grown = if season < 3 {
                    0.35 + 0.22 * season as f32
                } else {
                    1.
                };
                self.put(
                    shape,
                    foot,
                    turned,
                    scale * grown,
                    [
                        fern_old[season] * (0.6 + 0.6 * chance(k, 4)),
                        PLANT,
                        chance(k, 5),
                    ],
                );
            }
        }
        // Which of `SPIRES` they have come to, how yellow it is, and where they stand.
        let foxgloves = [
            None,
            Some(0),
            Some(1),
            Some(2),
            Some(3),
            Some(4),
            Some(4),
            None,
            None,
            None,
            None,
            None,
        ];
        for (i, (x, away, scale)) in FOXGLOVES.into_iter().enumerate() {
            let k = 76_000 + i as u64;
            let at = vec3(x, height(x, away) - 0.04, -away);
            // Theirs all year, or what stands there at one stop would be gone at the next.
            self.taken.push((at, 1.1 * scale, u64::MAX));
            if let Some(spire) = foxgloves[season] {
                self.put(
                    l.foxgloves.start + spire * SPIRES_ALIKE + i % SPIRES_ALIKE,
                    at,
                    // Their bells hang toward the light, which is about where the eye is.
                    Quat::from_rotation_y((chance(k, 0) - 0.5) * 1.1),
                    scale * [0.7, 0.92, 1., 1., 1.][spire],
                    [
                        [0.1, 0., 0., 0.1, 0.6][spire],
                        PLANT + chance(k, 1),
                        chance(k, 2),
                    ],
                );
            }
        }
        let mut beds = |from: &Range<usize>,
                        slots: Range<u64>,
                        share: f32,
                        wide: f32,
                        far: f32,
                        old: f32,
                        size: f32| {
            let snowed = snow(season as f32 / STOPS as f32) > 0.5;
            for k in slots {
                let bed = k / 26;
                let (bx, ba) = Self::spot(bed + 700_000, 6.5, far);
                let (turn, r) = (chance(k, 1) * TAU, chance(k, 2).sqrt() * wide);
                let (x, away) = (bx + turn.cos() * r, ba + turn.sin() * r);
                let hides = away < 9. && (wide > 2.5 || snowed)
                    || away < 13.
                        && size * wide < 1.9
                        && (x - course(away)).abs() < breadth(away) + 0.9;
                if chance(k, 3) > share || hides || !Self::dry(x, away) || on_log(x, away).is_some()
                {
                    continue;
                }
                let shape = from.start + (chance(k, 4) * from.len() as f32) as usize;
                let at = vec3(x, height(x, away), -away);
                let turned = Quat::from_rotation_y(chance(k, 5) * TAU);
                self.put(
                    shape,
                    at,
                    turned,
                    size * (0.75 + 0.5 * chance(k, 6)),
                    [old * (0.7 + 0.5 * chance(k, 7)), PLANT, chance(k, 8)],
                );
            }
        };
        beds(
            &l.sorrels,
            70_000..70_900,
            0.20 * sorrel[season],
            1.5,
            40.,
            0.1,
            0.8,
        );
        beds(
            &l.grasses,
            72_000..72_200,
            grass[season],
            2.,
            44.,
            // Snow lies over all but the stiffest, which are straw by then.
            grass_old[season],
            0.8,
        );
        beds(
            &l.sprouts,
            73_000..73_110,
            0.35 * sprouts[season],
            3.,
            40.,
            if season > 5 { 0.8 } else { 0. },
            1.,
        );
        beds(
            &l.flowers,
            74_000..74_450,
            flowers[season],
            2.4,
            46.,
            0.,
            0.62,
        );
        for thing in &mut self.things[first..] {
            // The same at each stop it stands through.
            let slot = (thing.placed.w_axis.x.to_bits() ^ thing.seed[2].to_bits()) as u64;
            thing.placed *= unlike(slot, 0.55);
        }
    }

    /// Where a troop of a kind stands.
    fn stand(&self, home: Home, slot: u64) -> Option<(Vec3, Vec3)> {
        let c = |k: u64| chance(slot, k);
        let floor = |x: f32, away: f32| {
            Self::dry(x, away).then(|| (vec3(x, height(x, away), -away), up(x, away)))
        };
        // The places nearest the eye, where a troop shows best.
        const STAGE: [(f32, f32); 9] = [
            (-2.6, 9.4),
            (-4.6, 11.8),
            (4.4, 10.6),
            (-3.6, 15.2),
            (3.2, 15.8),
            (6.2, 13.6),
            (-7.4, 16.5),
            (4.6, 20.),
            (-0.9, 8.2),
        ];
        match home {
            Home::Floor if c(40) < 0.6 => {
                let (x, away) = STAGE[(c(41) * STAGE.len() as f32) as usize];
                floor(x + (c(42) - 0.5) * 1.4, away + (c(43) - 0.5) * 1.4)
            }
            Home::Floor => {
                let (x, away) = Self::spot(slot, 9., 34.);
                floor(x, away)
            }
            Home::Wood if c(40) < 0.72 => {
                // From its top round to the side that is seen.
                Some(log_skin(0.17 + 0.79 * c(41), 1.35 * c(42)))
            }
            Home::Wood => {
                let (x, away, radius, ..) = TRUNKS[0];
                let turn = 1.2 + 1.9 * c(41);
                let r = radius * 1.75 + 0.5 * c(42);
                floor(x + turn.cos() * r, away - turn.sin() * r)
            }
        }
    }

    fn fungi(&mut self) {
        let mut troops = Vec::new();
        for year in [self.now.year.wrapping_sub(1), self.now.year] {
            for (which, kind) in KINDS.iter().enumerate() {
                // Each year has its own: a few kinds in numbers, not a few of every kind.
                let own = year * 50 + which as u64;
                if self.deep() > DEEP && !kind.outlasts_snow() {
                    continue;
                }
                if which > 0 && !kind.wintry && chance(own, 64) > 0.45 {
                    continue;
                }
                let count = (kind.common * (5.5 + 5. * chance(own, 60))) as u64;
                for troop in 0..count {
                    let slot = year.wrapping_mul(2000) + which as u64 * 60 + troop;
                    let c = |k: u64| chance(slot, k);
                    let (first, last) = kind.comes;
                    let came = year * STOPS + first + ((last - first + 1) as f32 * c(50)) as u64;
                    if self.now.stop < came || self.now.stop >= came + kind.stays {
                        continue;
                    }
                    let grown = (self.now.stop - came) as f32 / (kind.stays - 1).max(1) as f32;
                    if let Some((middle, normal)) = self.stand(kind.home, slot) {
                        let rises = (came == self.now.stop).then(|| 0.46 + 0.20 * c(61));
                        troops.push((which, slot, grown, middle, normal, rises));
                    }
                }
            }
        }
        let (mut laid, mut against) = (Vec::new(), Vec::new());
        for (which, slot, grown, middle, normal, rises) in troops {
            let first = self.things.len();
            self.troop(which, slot, grown, middle, normal, &mut against);
            // Not every one finds room.
            if let (Some(rises), true) = (rises, self.things.len() > first) {
                laid.push((first..self.things.len(), slot, middle, rises));
            }
        }
        // Those that are heard to open do so about when they are heard, as near there as there are any.
        let began = self.now.stop as f64 * STAY;
        let mut heard = Vec::new();
        for event in events(began, began + PASSAGE) {
            if event.what != Happening::Opens {
                continue;
            }
            let off = |middle: Vec3| (middle.x / edge(-middle.z) - event.across).abs();
            let nearest = (0..laid.len())
                .filter(|i| !heard.contains(i))
                .min_by(|a, b| off(laid[*a].2).total_cmp(&off(laid[*b].2)));
            if let Some(i) = nearest {
                laid[i].3 = ((event.at - began) / PASSAGE) as f32;
                heard.push(i);
            }
        }
        let mut known = 0;
        for (troop, slot, _, rises) in laid {
            for (i, thing) in self.things[troop].iter_mut().enumerate() {
                known += 1;
                let own = slot * 64 + i as u64;
                thing.rises = Some((known, rises + 0.07 * chance(own, 62)));
            }
        }
        self.things.extend(against);
    }

    /// How deep the snow is, of 1.
    fn deep(&self) -> f32 {
        snow(self.now.season as f32 / STOPS as f32) * (0.8 + 0.4 * chance(self.now.stop, 63))
    }

    /// Snow on the ground, and on what stands out of it.
    fn snow(&mut self) {
        let deep = self.deep();
        if deep < 0.15 {
            return;
        }
        let l = self.library;
        let flat = |shape: usize, up: f32| Thing {
            shape,
            placed: Mat4::from_translation(Vec3::Y * up),
            seed: [0.5; 3],
            rises: None,
        };
        let up = mix(-0.40, 0.44, deep);
        if deep > DEEP {
            // An edge that only just comes through it would be a scratch on it.
            self.things.retain(|thing| {
                let lies = [&l.mats, &l.litter, &l.crumbs, &l.moss];
                let small = [&l.leaves, &l.twigs];
                let any = |of: &[&Range<usize>]| of.iter().any(|one| one.contains(&thing.shape));
                let at = thing.placed.w_axis;
                let (x, away) = (at.x, -at.z);
                // The snow draws back from the creek and from trunks.
                let bare = (x - course(away)).abs() < breadth(away) + 0.5
                    || (TRUNKS.iter()).any(|(tx, ta, r, ..)| (x - tx).hypot(away - ta) < 1.5 * r);
                if bare || !any(&lies) && !any(&small) {
                    return true;
                }
                if any(&lies) {
                    return false;
                }
                let corners = l.shapes[thing.shape].bounds.corners();
                let tops = corners.map(|corner| thing.placed.transform_point3(corner).y);
                tops.into_iter().fold(f32::MIN, f32::max) > ground::snowed(x, away) + up + 0.12
            });
            self.things.push(flat(l.log_snow, 0.));
            for i in 0..self.things.len() {
                let mut on = self.things[i];
                if l.rocks.contains(&on.shape) {
                    if on.placed.w_axis.y > level(0.8 - on.placed.w_axis.z) + 0.25 {
                        on.shape += l.rock_snow.start - l.rocks.start;
                        self.things.push(on);
                    }
                } else if on.shape >= l.fungi {
                    let which = (on.shape - l.fungi) / (AGES * ALIKE);
                    if let Some(at) = wintry().position(|w| w == which) {
                        // Told by this from what lies on the ground.
                        on.seed[1] = PLANT;
                        on.shape = l.fungi_snow
                            + at * AGES * ALIKE
                            + (on.shape - l.fungi) % (AGES * ALIKE);
                        self.things.push(on);
                    }
                }
            }
            // A few leaves that held on until now.
            for k in 0..50 {
                let k = self.now.stop.wrapping_mul(1000) + k;
                let (x, away) = Self::spot(k, 6., 34.);
                if (x - course(away)).abs() < breadth(away) + 1.7 || on_log(x, away).is_some() {
                    continue;
                }
                let at = vec3(x, ground::snowed(x, away) + up + 0.03, -away);
                let turned = Quat::from_rotation_y(chance(k, 2) * TAU)
                    * Quat::from_rotation_x((chance(k, 3) - 0.5) * 0.6);
                let shape = l.leaves.start
                    + (chance(k, 4) * 2.) as usize * CURLS
                    + 2
                    + (chance(k, 5) * 3.) as usize;
                self.put(shape, at, turned, 1., [chance(k, 6), 0.35, chance(k, 7)]);
            }
        }
        self.things.push(flat(l.drift, up));
    }

    /// Whether there is room for one more there, among its own closer than among others.
    fn room(&mut self, at: Vec3, wide: f32, apart: f32, slot: u64) -> bool {
        let free = self.taken.iter().all(|(other, reach, troop)| {
            let near = if *troop == slot { 0.55 * apart } else { 1.05 };
            at.distance(*other) > near * (wide + reach)
        });
        if free {
            self.taken.push((at, wide, slot));
        }
        free
    }

    /// Puts up a mushroom with a figure of its own.
    fn stand_up(
        &mut self,
        shape: usize,
        at: Vec3,
        turned: Quat,
        scale: f32,
        slot: u64,
        seed: [f32; 3],
    ) {
        self.things.push(Thing {
            shape,
            placed: Mat4::from_scale_rotation_translation(Vec3::splat(scale), turned, at)
                * unlike(slot, 0.70),
            seed,
            rises: None,
        });
    }

    /// Litter about its foot, for none comes up through a clean hole.
    fn hem(&self, at: Vec3, wide: f32, slot: u64, against: &mut Vec<Thing>) {
        let leaves = self.library.leaves.start;
        let old = [
            0.5, 0.6, 0.7, 0.8, 0.9, 0.3, 0.05, 0.1, 0.25, 0.3, 0.4, 0.45,
        ][self.now.season as usize];
        for i in 0..3 {
            let c = |k: u64| chance(slot * 8 + i, k + 600);
            if c(0) < 0.35 {
                continue;
            }
            let turn = c(1) * TAU;
            let out = vec3(turn.cos(), 0., turn.sin());
            let foot = at + out * (0.10 + 0.35 * wide + 0.12 * c(2));
            let y = height(foot.x, -foot.z) + 0.10 + 0.06 * c(3);
            // Its near side is propped up on the stalk.
            let turned =
                Quat::from_rotation_arc(Vec3::Y, (Vec3::Y + out * 0.55 * c(4)).normalize())
                    * Quat::from_rotation_y(c(5) * TAU);
            let shape = leaves + (c(6) * 2.) as usize * CURLS + (c(7) * CURLS as f32) as usize;
            against.push(Thing {
                shape,
                placed: Mat4::from_rotation_translation(turned, vec3(foot.x, y, foot.z))
                    * unlike(slot * 8 + i, 0.35)
                    * Mat4::from_scale(Vec3::splat(0.5 + 0.3 * c(8))),
                seed: [c(9), old, c(10)],
                rises: None,
            });
        }
    }

    /// Puts up a troop, and what leaves lie against it into `against`.
    fn troop(
        &mut self,
        which: usize,
        slot: u64,
        grown: f32,
        middle: Vec3,
        normal: Vec3,
        against: &mut Vec<Thing>,
    ) {
        let kind = &KINDS[which];
        let (least, most) = kind.together;
        let count = least + ((most - least + 1) as f32 * chance(slot, 51)) as u64;
        let shelf = matches!(kind.body, Body::Bracket | Body::Fan);
        for i in 0..count {
            let c = |k: u64| chance(slot * 64 + i, k);
            let far = kind.wide * kind.apart * (i as f32).sqrt() * 1.1;
            let turn = i as f32 * 2.39996 + c(52);
            let age = ((grown * 2.2 + 1.1 * c(53)) as usize).min(AGES - 1);
            let shape =
                self.library.fungi + (which * AGES + age) * ALIKE + (c(54) * ALIKE as f32) as usize;
            let scale = 0.50 + 0.72 * c(55);
            let seed = [which as f32, 0., c(56)];
            if shelf || kind.home == Home::Wood && normal.y < 0.97 {
                // Along the wood and round it.
                let along = far * turn.cos();
                let around = normal.z.atan2(normal.y) + far * turn.sin() * 0.4;
                let v = along_log(middle.x + along).clamp(0., 1.);
                let (at, normal) = log_skin(v, around);
                if !shelf && !self.room(at, kind.wide * scale * 0.9, kind.apart, slot) {
                    continue;
                }
                let turned = if shelf {
                    Quat::from_rotation_y((c(57) - 0.5) * 0.7)
                        * Quat::from_rotation_x((c(58) - 0.6) * 0.4)
                } else {
                    // Out from the wood, then up.
                    upright((normal * 0.55 + Vec3::Y).normalize(), c(57) * TAU)
                };
                self.stand_up(shape, at, turned, scale, slot * 64 + i, seed);
            } else {
                let (x, away) = (middle.x + far * turn.cos(), -middle.z + far * turn.sin());
                // One right before the lens would be no more than a large ball.
                let looms = away < 10. && kind.wide * scale > 0.45;
                if looms || !Self::dry(x, away) || self.library.rooted.contains(&patch(x, away)) {
                    continue;
                }
                let at = vec3(x, height(x, away), -away);
                if !self.room(at, kind.wide * scale * 0.9, kind.apart, slot) {
                    continue;
                }
                let sunk = if kind.body == Body::Ball { 0.10 } else { 0.07 };
                let at = at - Vec3::Y * sunk;
                // None stands quite straight.
                let lean = vec3(c(59) - 0.5, 0., c(63) - 0.5) * 0.45;
                let stands = (up(x, away) * 0.3 + Vec3::Y + lean).normalize();
                let turned = upright(stands, c(57) * TAU);
                self.stand_up(shape, at, turned, scale, slot * 64 + i, seed);
                self.hem(at, kind.wide * scale, slot * 64 + i, against);
            }
        }
    }
}

/// All that stands at a stop.
pub async fn standing(library: &Library, stop: u64) -> Vec<Thing> {
    let mut scatter = Scatter {
        library,
        things: Vec::new(),
        taken: Vec::new(),
        now: Moment {
            stop,
            season: stop % STOPS,
            year: stop / STOPS,
        },
    };
    let whole = |shape: usize| Thing {
        shape,
        placed: Mat4::IDENTITY,
        seed: [0.3, 0., 0.5],
        rises: None,
    };
    scatter
        .things
        .extend(library.fixed.iter().map(|i| whole(*i)));
    scatter
        .things
        .extend([whole(library.land), whole(library.water)]);
    scatter.stones();
    rest().await;
    scatter.mosses().await;
    rest().await;
    scatter.litter().await;
    rest().await;
    scatter.debris();
    rest().await;
    scatter.greens();
    rest().await;
    scatter.fungi();
    rest().await;
    scatter.snow();
    scatter.things
}

/// Boxes round all that stands, and where each stands.
pub async fn told(library: &Library, things: &[Thing]) -> Told {
    let mut boxes = Vec::with_capacity(things.len());
    for (i, thing) in things.iter().enumerate() {
        if i % 2000 == 0 {
            rest().await;
        }
        let Bounds { low, high } = library.shapes[thing.shape].bounds;
        let (middle, half) = ((low + high) * 0.5, (high - low) * 0.5);
        let m = thing.placed;
        let reach = m.x_axis.truncate().abs() * half.x
            + m.y_axis.truncate().abs() * half.y
            + m.z_axis.truncate().abs() * half.z;
        let at = m.transform_point3(middle);
        boxes.push(Bounds {
            low: at - reach,
            high: at + reach,
        });
    }
    let moving = moving(things, &boxes);
    let starts: HashMap<usize, f32> = moving.iter().map(|m| (m.which, m.rises)).collect();
    rest().await;
    let (nodes, order) = tree(&boxes, 1, vec3(0., 1., 0.3)).await;
    let measure = Measure::of(nodes[0].bounds);
    let mut texels = Vec::with_capacity(nodes.len() * 4 + things.len() * 16);
    tell(&mut texels, &nodes, measure, |node| {
        order[node.first as usize] + 1
    });
    let first = texels.len() / 4;
    for (i, thing) in things.iter().enumerate() {
        if i % 300 == 0 {
            rest().await;
        }
        let kept = &library.shapes[thing.shape];
        let Measure { low, step } = kept.measure;
        let into = Mat4::from_scale(Vec3::splat(1. / step)) * Mat4::from_translation(-low);
        let m = (into * thing.placed.inverse()).transpose();
        for row in [m.x_axis, m.y_axis, m.z_axis] {
            texels.extend(row.to_array());
        }
        texels.push(kept.root as f32);
        // Nothing asks a mushroom for its second seed.
        let (extra, comes) = match thing.rises {
            Some((which, _)) => (which as f32, ((starts[&which] + RISING) * 100.).floor()),
            None => (thing.seed[1], 0.),
        };
        texels.extend([thing.seed[0], extra, thing.seed[2].min(0.999) + comes]);
    }
    Told {
        moving,
        texels,
        first,
        measure,
    }
}

/// A mushroom that comes up in the passage into its stop, as it stands whole.
#[derive(Clone)]
pub struct Moving {
    pub which: usize,
    pub foot: Vec3,
    pub bounds: Bounds,
    /// When it starts to.
    pub rises: f32,
    /// What it grows from: its own foot, or that of the clump it stands in.
    pub from: Vec3,
}

/// How much of the view a box takes up: left, foot, right and top.
fn seen(bounds: &Bounds) -> [f32; 4] {
    let told = super::view((1920, 1080));
    let [right, up, ahead] = [9, 12, 15].map(|i| Vec3::from_slice(&told[i..i + 3]));
    let mut rect = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    for p in bounds.corners() {
        let p = p - EYE;
        let far = p.dot(ahead).max(0.1);
        for (i, on) in [p.dot(right) / far, p.dot(up) / far]
            .into_iter()
            .enumerate()
        {
            rect[i] = rect[i].min(on);
            rect[i + 2] = rect[i + 2].max(on);
        }
    }
    rect
}

/// All of them, the farthest first.
fn moving(things: &[Thing], boxes: &[Bounds]) -> Vec<Moving> {
    let mut all: Vec<Moving> = Vec::new();
    for (thing, bounds) in things.iter().zip(boxes) {
        let Some((which, starts)) = thing.rises else {
            continue;
        };
        // What snow lies on it is a thing apart.
        if let Some(under) = all.iter_mut().find(|m| m.which == which) {
            under.bounds = under.bounds.with(*bounds);
        } else {
            all.push(Moving {
                which,
                foot: thing.placed.w_axis.truncate(),
                from: thing.placed.w_axis.truncate(),
                bounds: *bounds,
                rises: starts,
            });
        }
    }
    all.sort_by(|a, b| a.foot.z.total_cmp(&b.foot.z));
    // One that is partly hidden has a gap where that is, so those that are seen one before the other
    // come up together.
    let rects: Vec<_> = all.iter().map(|moving| seen(&moving.bounds)).collect();
    let shared = |a: usize, b: usize| -> f32 {
        let (p, q) = (&rects[a], &rects[b]);
        let on = |i: usize| (p[i + 2].min(q[i + 2]) - p[i].max(q[i])).max(0.);
        on(0) * on(1)
    };
    let area = |a: usize| shared(a, a);
    let mut pairs: Vec<_> = (0..all.len())
        .flat_map(|a| (0..a).map(move |b| (a, b)))
        .filter(|(a, b)| shared(*a, *b) > 0.)
        .map(|(a, b)| (a, b, shared(a, b) / area(a).min(area(b))))
        .collect();
    let troop = joined(all.len(), &pairs, |_, _| true);
    // And one that hides a good part of another grows from the same spot, or they would part and
    // show the gap. No clump is so wide that they would be seen to wander.
    pairs.retain(|(.., hidden)| *hidden > 0.12);
    pairs.sort_by(|a, b| b.2.total_cmp(&a.2));
    let near =
        |a: usize, b: usize| all[a].foot.distance(all[b].foot) < 0.09 * EYE.distance(all[a].foot);
    let clump = joined(all.len(), &pairs, near);
    let mut first = vec![f32::MAX; all.len()];
    for (moving, of) in all.iter().zip(&troop) {
        first[*of] = first[*of].min(moving.rises);
    }
    for (moving, of) in all.iter_mut().zip(&troop) {
        moving.rises = first[*of];
    }
    // Sorted as they are, the last of a clump is the nearest.
    let feet: HashMap<usize, Vec3> = clump
        .iter()
        .copied()
        .zip(all.iter().map(|m| m.foot))
        .collect();
    for (moving, of) in all.iter_mut().zip(&clump) {
        moving.from = feet[of];
    }
    all
}

/// Which group each of `count` is in, if those of a pair are in one wherever all of both groups `may`.
fn joined(
    count: usize,
    pairs: &[(usize, usize, f32)],
    may: impl Fn(usize, usize) -> bool,
) -> Vec<usize> {
    let mut group: Vec<usize> = (0..count).collect();
    for &(a, b, _) in pairs {
        let (from, to) = (group[a], group[b]);
        if from == to {
            continue;
        }
        let of =
            |which: usize| -> Vec<usize> { (0..count).filter(|i| group[*i] == which).collect() };
        let others = of(to);
        if of(from).iter().all(|i| others.iter().all(|j| may(*i, *j))) {
            for of in group.iter_mut().filter(|of| **of == from) {
                *of = to;
            }
        }
    }
    group
}

/// What stands, as the shaders are told it.
pub struct Told {
    pub moving: Vec<Moving>,
    pub texels: Vec<f32>,
    /// Where the texels begin that say where each thing stands.
    pub first: usize,
    pub measure: Measure,
}

#[cfg(test)]
pub mod tests {
    use super::super::stream;
    use super::*;
    use macroquad::prelude::Vec4;
    use std::future::Future;
    use std::task::{Context, Poll, Waker};

    pub fn at_once<T>(making: impl Future<Output = T>) -> T {
        let mut making = std::pin::pin!(making);
        loop {
            if let Poll::Ready(made) = making
                .as_mut()
                .poll(&mut Context::from_waker(Waker::noop()))
            {
                return made;
            }
        }
    }

    fn made() -> &'static (Library, Texels) {
        static MADE: std::sync::OnceLock<(Library, Texels)> = std::sync::OnceLock::new();
        MADE.get_or_init(|| at_once(Library::make(&AtomicU32::new(0))))
    }
    fn library() -> &'static Library {
        &made().0
    }

    #[test]
    fn every_stop_of_two_years_stands() {
        let (library, texels) = made();
        for (texels, rows) in [&texels.nodes, &texels.faces].into_iter().zip(ROWS) {
            assert!(texels.iter().all(|x| x.is_finite()));
            let most = rows * ACROSS * 4;
            assert!(
                texels.len() <= most && texels.len() * 100 > most * 99,
                "{} of {most}",
                texels.len()
            );
        }
        // As many as any card has.
        assert!(ROWS.iter().all(|rows| *rows <= 4096));
        let first = 12_000_000;
        let kinds = |things: &[Thing]| {
            let fungi = things.iter().filter(|t| t.shape >= library.fungi);
            let kinds: Vec<_> = fungi
                .map(|t| (t.shape - library.fungi) / (AGES * ALIKE))
                .collect();
            kinds.iter().fold([0; KINDS.len()], |mut all, k| {
                all[*k] += 1;
                all
            })
        };
        let mut years = Vec::new();
        for stop in first..first + 2 * STOPS {
            let things = at_once(standing(library, stop));
            let told = at_once(told(library, &things));
            assert!(told.texels.iter().all(|x| x.is_finite()), "stop {stop}");
            assert!(
                told.texels.len() / 4 <= ACROSS * super::super::TOP_ROWS as usize,
                "stop {stop}: {}",
                told.texels.len() / 4
            );
            // What `order.frag` writes is a half float, which counts no farther.
            assert!(
                told.moving.len() < 2048,
                "stop {stop}: {}",
                told.moving.len()
            );
            for moving in &told.moving {
                // Once the night is over, and whole before the passage is.
                assert!(moving.rises > 0.45 && moving.rises + RISING < 0.98);
            }
            let kinds = kinds(&things);
            println!(
                "stop {}: {} things, fungi {kinds:?}",
                stop % STOPS,
                things.len()
            );
            assert!(kinds.iter().sum::<i32>() > 12, "stop {stop}: {kinds:?}");
            years.push(kinds);
        }
        let (one, other) = years.split_at(STOPS as usize);
        assert!(
            one.iter().zip(other).all(|(a, b)| a != b),
            "two years alike"
        );
    }

    #[test]
    fn a_leaf_lies_where_it_fell() {
        let library = library();
        let lie = |stop: u64, all: bool| -> HashMap<_, f32> {
            let things = at_once(standing(library, stop));
            let lies = [&library.leaves, &library.mats];
            let foot = |t: &Thing| t.placed.w_axis.truncate();
            let fungi: Vec<_> = (things.iter())
                .filter(|t| t.shape >= library.fungi)
                .map(foot)
                .collect();
            // What leans against a mushroom goes with it.
            let leans = |t: &Thing| fungi.iter().any(|at| at.distance(foot(t)) < 0.7);
            let leaves = (things.iter())
                .filter(|t| lies.iter().any(|of| of.contains(&t.shape)) && (all || !leans(t)));
            leaves
                .map(|t| {
                    (
                        (t.placed.w_axis.x.to_bits(), t.placed.w_axis.z.to_bits()),
                        t.seed[1],
                    )
                })
                .collect()
        };
        let (then, later) = (lie(12_000_007, false), lie(12_000_008, true));
        assert!(then.len() > 1000, "{}", then.len());
        for (at, old) in then {
            // Only what has rotted for most of a year goes.
            assert!(
                later.get(&at).map_or(old > 0.7, |later| *later >= old),
                "{at:?} {old}"
            );
        }
    }

    /// As `walk.glsl` goes through one shape, with numbers as fine as a card's: whether it meets it.
    fn met(texels: &Texels, root: usize, o: Vec3, d: Vec3) -> bool {
        let texel = |of: &[f32], i: usize| Vec4::from_slice(&of[i * 4..]);
        let inv = 1. / d;
        let mut at = root;
        loop {
            let a = texel(&texels.nodes, at);
            if a.w == END {
                return false;
            }
            let both = a.truncate();
            let low = (both / (STEPS + 1.)).floor();
            let high = both - low * (STEPS + 1.);
            let (p, q) = ((low - OVER - o) * inv, (high + OVER - o) * inv);
            if p.min(q).max_element().max(0.) > p.max(q).min_element() {
                at = if a.w < 0. { at + 1 } else { a.w as usize };
                continue;
            }
            at += 1;
            if a.w >= 0. {
                continue;
            }
            let held = -a.w as usize;
            for face in held / 8..held / 8 + held % 8 {
                let [g, e, f] = [0, 1, 2].map(|k| texel(&texels.faces, face * 4 + k).truncate());
                let h = d.cross(f);
                let s = o - g;
                let r = s.cross(e);
                let over = 1. / e.dot(h);
                let (u, w, t) = (s.dot(h) * over, d.dot(r) * over, f.dot(r) * over);
                if u.min(w) >= -SLACK && u + w <= 1. + SLACK && t > 0. {
                    return true;
                }
            }
        }
    }

    #[test]
    fn no_ray_slips_through_the_water() {
        let (library, texels) = made();
        let Kept { root, measure, .. } = library.shapes[library.water];
        let missed: Vec<_> = (0..60_000)
            .map(|i| 5. + 30. * i as f32 / 60_000.)
            .filter(|away| {
                let to = vec3(course(*away) + 0.1, level(*away), -away) - EYE;
                let (o, d) = (
                    (EYE - measure.low) / measure.step,
                    to.normalize() / measure.step,
                );
                !met(texels, root as usize, o, d)
            })
            .collect();
        assert!(
            missed.is_empty(),
            "{}: {:?}",
            missed.len(),
            &missed[..missed.len().min(20)]
        );
    }

    #[test]
    fn the_creek_runs_toward_the_eye_all_the_way() {
        let cells = at_once(stream::run(Vec::new(), 0.6));
        let (n, m) = stream::CELLS;
        for j in (0..m).step_by(32) {
            let row = &cells[j * n * 4..(j + 1) * n * 4];
            let most = row.chunks(4).map(|cell| cell[1]).fold(0., f32::max);
            assert!(most > 0.3, "row {j}: {most}");
            assert!(row
                .chunks(4)
                .all(|cell| cell[0].abs() <= 7. && cell[1].abs() <= 7.));
        }
    }
}
