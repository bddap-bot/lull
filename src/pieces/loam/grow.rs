//! What grows on the floor and what falls on it.
use super::shape::{Shape, Stuff};
use lull::loam_state::chance;
use lull::noise::{noise, smoothstep};
use macroquad::prelude::{vec3, Mat4, Quat, Vec3};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq)]
pub enum Tree {
    Beech,
    Oak,
    Hazel,
    Birch,
    Maple,
}
pub const TREES: [Tree; 5] = [
    Tree::Beech,
    Tree::Oak,
    Tree::Hazel,
    Tree::Birch,
    Tree::Maple,
];

impl Tree {
    /// Half a leaf's breadth along it, of its length; `own` tells one side of one leaf from any other.
    fn outline(self, v: f32, own: f32) -> f32 {
        let belly = |peak: f32, wide: f32| {
            let t = if v < peak {
                v / peak
            } else {
                (1. - v) / (1. - peak)
            };
            wide * (t.clamp(0., 1.) * PI * 0.5)
                .sin()
                .powf(if v < peak { 0.75 } else { 1.05 })
        };
        match self {
            Tree::Beech => belly(0.45, 0.30) * (1. + 0.03 * (v * 60.).sin()),
            Tree::Oak => {
                let lobes =
                    (v * (21. + 7. * own) + own * 5. + 1.1 * (v * 5. + own * 17.).sin()).sin();
                belly(0.56 + 0.12 * own, 0.30) * (0.72 + 0.34 * lobes).clamp(0.34, 1.06)
            }
            Tree::Hazel => belly(0.55, 0.41) * (1. + 0.05 * (v * 90.).sin()),
            Tree::Birch => belly(0.30, 0.36) * (1. + 0.07 * (v * 80.).sin()),
            Tree::Maple => belly(0.45, 0.5),
        }
    }
    fn long(self) -> f32 {
        match self {
            Tree::Beech => 0.72,
            Tree::Oak => 1.0,
            Tree::Hazel => 0.85,
            Tree::Birch => 0.45,
            Tree::Maple => 1.05,
        }
    }
}

/// What has been at a leaf: its margin, told by 0 and 1 across or by 1 along, gnawed and torn away here and there.
fn torn(shape: &Shape, seed: u64, much: f32, across: bool) -> Shape {
    let c = |k: u64| chance(seed * 131 + 9, k);
    let holes: Vec<_> = (0..5_u64)
        .filter(|i| c(i * 5) < much)
        .map(|i| {
            let side = if c(i * 5 + 1) < 0.5 { 0.02 } else { 0.98 };
            let (u, v) = if across {
                (
                    side + 0.34 * (c(i * 5 + 2) - 0.5),
                    0.15 + 0.95 * c(i * 5 + 3),
                )
            } else {
                (0.15 + 0.7 * c(i * 5 + 2), 0.98)
            };
            (u, v, 0.07 + 0.17 * c(i * 5 + 4))
        })
        .collect();
    let own = c(40) * 50.;
    shape.cut(|point| {
        let [u, v] = point.on;
        let frayed = 0.10 * (noise(u * 9. + own, v * 13.) - 0.5);
        holes.iter().fold(1., |least, (hu, hv, r)| {
            least.min(((u - hu) * 0.7).hypot(v - hv) - r + frayed)
        })
    })
}

/// How far a maple leaf reaches at an angle from its tip.
fn maple(turn: f32) -> f32 {
    let mut reach = 0.30_f32;
    for (at, long, wide) in [(0., 1.0, 0.34), (0.95, 0.88, 0.30), (1.95, 0.55, 0.30)] {
        let off = ((turn.abs() - at) / wide).abs();
        let teeth = 0.09 * (off * 7.).sin().abs() * (1. - off).max(0.);
        reach = reach.max(long * (1. - off.powf(1.15) * 0.72).max(0.) + teeth);
    }
    reach * smoothstep(PI, 2.7, turn.abs()).max(0.12)
}

/// A leaf as it lies: curled, folded and waved each in its own way. Its middle is at the origin.
pub fn leaf(tree: Tree, seed: u64, curl: f32) -> Shape {
    let c = |k: u64| chance(seed, k) - 0.5;
    let (roll, arch, twist, wave, fold) = (
        curl * (0.9 + c(0)),
        curl * c(1) * 2.2,
        curl * c(2) * 1.6,
        curl * 0.5,
        curl * (0.35 + c(3)),
    );
    let (long, slim, bow) = (
        tree.long() * (0.9 + 0.6 * c(4)),
        1. + 0.5 * c(5),
        0.16 * c(6),
    );
    // A dry margin shrinks, and draws up.
    let (cup, crinkle) = (curl * (0.7 + 1.6 * c(7)), c(8) * 40.);
    let bend = move |x: f32, z: f32| {
        // Rolled about its midrib, arched along it.
        let (side, out) = (x.signum(), x.abs() * slim);
        let turn = out * (roll * 2.6) + fold * smoothstep(0., 0.05, out) * 0.5;
        let y = out * (turn * 0.5).sin() + cup * 3. * out.powi(3);
        let w = out * (turn * 0.5).cos();
        let ripple = wave
            * 0.10
            * ((z * 9. + side * 1.3 + crinkle).sin() + (z * 17. + side + crinkle).sin() * 0.5)
            * out
            * 3.
            + curl * 0.30 * (noise(z * 7. + crinkle, side * w * 9. + 20.) - 0.5) * (0.15 + out);
        let along = z - 0.5;
        let a = arch * along;
        let p = vec3(
            side * w + bow * (4. * along * along - 0.5),
            y + ripple,
            along * a.cos(),
        ) + vec3(0., along * a.sin(), 0.);
        Quat::from_rotation_z(twist * along) * p * long
    };
    let sides = [chance(seed, 9), chance(seed, 10)];
    let mut shape = if tree == Tree::Maple {
        Shape::sheet(Stuff::Leaf, 60, 4, |u, v| {
            let turn = (0.5 - u) * TAU;
            let r = maple(turn) * (0.62 + 0.16 * (noise(turn * 1.9 + crinkle, 3.) - 0.5)) * v;
            bend(-turn.sin() * r, 0.36 + turn.cos() * r)
        })
    } else {
        let along = if tree == Tree::Oak { 28 } else { 16 };
        Shape::sheet(Stuff::Leaf, 8, along, |u, v| {
            let own = sides[usize::from(u < 0.5)];
            bend((0.5 - u) * 2. * tree.outline(v.clamp(0.004, 0.996), own), v)
        })
    };
    // A maple leaf is a sheet told by the turn about its middle.
    shape = torn(
        &shape,
        seed,
        0.25 + 0.3 * chance(seed, 11),
        tree != Tree::Maple,
    );
    if tree == Tree::Maple {
        for point in &mut shape.points {
            // Painted as if it were long, a vein to each lobe.
            let r = point.on[1];
            let turn = (0.5 - point.on[0]) * TAU;
            let lobe = [0_f32, 0.95, 1.95].map(|at| (turn.abs() - at).abs());
            let off = lobe[0].min(lobe[1]).min(lobe[2]);
            point.on = [0.5 + (off * r).min(0.5) * turn.signum(), r];
        }
    }
    shape.add(
        &Shape::tube(
            Stuff::Leaf,
            4,
            4,
            |v| {
                (
                    bend(0.02 * (v * 3.).sin(), 0.02 - 0.24 * v)
                        + vec3(0., 0.05 * v * v * long, 0.),
                    0.011,
                )
            },
            |_, _| 0.,
        ),
        Mat4::IDENTITY,
    );
    shape
}

/// How high what lies there already is, over a square of ground.
struct Heap {
    wide: f32,
    high: Vec<f32>,
}
impl Heap {
    const SIDE: usize = 96;
    fn cell(&self, x: f32) -> f32 {
        ((x / self.wide + 0.5) * Self::SIDE as f32).clamp(0., Self::SIDE as f32 - 1.)
    }
    fn at(&self, p: Vec3) -> f32 {
        self.high[self.cell(p.z) as usize * Self::SIDE + self.cell(p.x) as usize]
    }
    /// What lies in it from now on.
    fn lay(&mut self, shape: &Shape) {
        for (face, _) in &shape.faces {
            let [a, b, c] = face.map(|i| shape.points[i as usize].at);
            let steps = (a.distance(b).max(a.distance(c)) / self.wide * Self::SIDE as f32 * 1.5)
                .ceil()
                .clamp(1., 24.) as usize;
            for i in 0..=steps {
                for j in 0..=steps - i {
                    let (u, v) = (i as f32 / steps as f32, j as f32 / steps as f32);
                    let p = a + (b - a) * u + (c - a) * v;
                    let cell = self.cell(p.z) as usize * Self::SIDE + self.cell(p.x) as usize;
                    self.high[cell] = self.high[cell].max(p.y);
                }
            }
        }
    }
    /// A leaf come to rest on what is there: it leans as that does, then gives way until no part
    /// of it stands off by much more than `stiff`, or goes through.
    fn settle(&self, mut leaf: Shape, stiff: f32) -> Shape {
        const THIN: f32 = 0.008;
        let under: Vec<f32> = leaf.points.iter().map(|p| self.at(p.at) + THIN).collect();
        let many = leaf.points.len() as f32;
        let middle = leaf.points.iter().map(|p| p.at).sum::<Vec3>() / many;
        let mean = under.iter().sum::<f32>() / many;
        let (mut by, mut square) = ([0_f32; 2], [1e-4_f32; 2]);
        for (point, under) in leaf.points.iter().zip(&under) {
            for (i, off) in [point.at.x - middle.x, point.at.z - middle.z]
                .into_iter()
                .enumerate()
            {
                by[i] += off * (under - mean);
                square[i] += off * off;
            }
        }
        let lean = [by[0] / square[0], by[1] / square[1]].map(|x| x.clamp(-0.6, 0.6));
        for p in &mut leaf.points {
            p.at.y += lean[0] * (p.at.x - middle.x) + lean[1] * (p.at.z - middle.z);
        }
        // It rests on its lowest few points.
        let mut gaps: Vec<f32> = (leaf.points.iter().zip(&under))
            .map(|(p, under)| p.at.y - under)
            .collect();
        gaps.sort_by(f32::total_cmp);
        let rest = gaps[gaps.len() / 12];
        for (p, under) in leaf.points.iter_mut().zip(&under) {
            let gap = (p.at.y - rest - under).max(0.);
            p.at.y = under + stiff * (1. - (-gap / stiff).exp());
        }
        for _ in 0..4 {
            let mut round = vec![(0., 0.); leaf.points.len()];
            for (face, _) in &leaf.faces {
                let sum: f32 = face.iter().map(|i| leaf.points[*i as usize].at.y).sum();
                for i in face {
                    let y = leaf.points[*i as usize].at.y;
                    let round = &mut round[*i as usize];
                    *round = (round.0 + sum - y, round.1 + 2.);
                }
            }
            for ((p, under), (sum, many)) in leaf.points.iter_mut().zip(&under).zip(round) {
                if many > 0. {
                    p.at.y = (0.4 * p.at.y + 0.6 * sum / many).max(under - 0.6 * THIN);
                }
            }
        }
        leaf.round();
        leaf
    }
}

/// Litter as it lies after rain: leaves that have sunk one upon another until they fit, with crumbs and
/// twigs among them, thinning out toward a ragged margin.
pub fn mat(seed: u64, count: u64, wide: f32) -> Shape {
    let mut heap = Heap {
        wide: wide * 1.6,
        high: vec![0.; Heap::SIDE * Heap::SIDE],
    };
    for (i, high) in heap.high.iter_mut().enumerate() {
        let (x, z) = ((i % Heap::SIDE) as f32, (i / Heap::SIDE) as f32);
        *high = 0.10 * noise(x * 0.11 + seed as f32 * 7., z * 0.11);
    }
    let mut shape = Shape::default();
    // Most of what lies in one place came off one tree.
    let most = [Tree::Beech, Tree::Oak][seed as usize % 2];
    for i in 0..count {
        let c = |k: u64| chance(seed * 1000 + i, k);
        let tree = match c(0) {
            x if x < 0.66 => most,
            _ => TREES[(c(1) * 5.) as usize],
        };
        let late = i as f32 / count as f32;
        let r = wide * 0.5 * c(2).powf(0.6);
        let turn = c(3) * TAU;
        let crisp = c(4) < 0.10 + 0.25 * late * late;
        let turned = Quat::from_rotation_y(c(5) * TAU)
            * Quat::from_rotation_x(if c(6) < 0.45 { PI } else { 0. })
            * Quat::from_rotation_z(if crisp { 0.7 * (c(7) - 0.5) } else { 0. });
        let at = vec3(r * turn.cos(), 0., r * turn.sin());
        let curl = if crisp {
            0.5 + 0.6 * c(8)
        } else {
            0.15 + 0.4 * c(8)
        };
        let mut lying = Shape::default();
        lying.add(
            &leaf(tree, seed * 5000 + i * 7, curl).numbered(c(9)),
            Mat4::from_scale_rotation_translation(Vec3::splat(0.75 + 0.4 * c(10)), turned, at),
        );
        let lying = heap.settle(lying, if crisp { 0.20 } else { 0.03 + 0.07 * c(11) });
        heap.lay(&lying);
        shape.add(&lying, Mat4::IDENTITY);
    }
    for i in 0..26 {
        let c = |k: u64| chance(seed * 1000 + 700 + i, k);
        let (r, turn) = (wide * 0.5 * c(0).sqrt(), c(1) * TAU);
        let at = vec3(r * turn.cos(), 0., r * turn.sin());
        let bit = if i % 4 == 0 {
            twig(seed * 91 + i, 0.25 + 0.7 * c(2), 0.007 + 0.010 * c(3), 8)
        } else {
            crumb(seed * 77 + i, 0.05 + 0.12 * c(2) * c(3))
        };
        let mut lying = Shape::default();
        lying.add(
            &bit.numbered(c(4)),
            Mat4::from_rotation_translation(Quat::from_rotation_y(c(5) * TAU), at),
        );
        shape.add(&heap.settle(lying, 0.05), Mat4::IDENTITY);
    }
    // Needles, rootlets and dry blades over it all.
    for i in 0..30 {
        let c = |k: u64| chance(seed * 1000 + 800 + i, k);
        let (r, turn) = (wide * 0.5 * c(0).sqrt(), c(1) * TAU);
        let (long, thin) = (0.35 + 1.1 * c(2) * c(2), 0.004 + 0.005 * c(3));
        let way = crooked(seed * 53 + i, long, 5, 0.5 * c(6));
        let thread = Shape::tube(Stuff::Wood, 3, 12, |v| (way(v), thin), |_, _| 0.);
        let mut lying = Shape::default();
        lying.add(
            &thread.numbered(c(4)),
            Mat4::from_scale_rotation_translation(
                vec3(1., 0.12, 1.),
                Quat::from_rotation_y(c(5) * TAU),
                vec3(r * turn.cos(), 0., r * turn.sin()),
            ),
        );
        shape.add(&heap.settle(lying, 0.04), Mat4::IDENTITY);
    }
    shape
}

/// A bit of leaf with no side like another.
fn crumb(seed: u64, size: f32) -> Shape {
    Shape::sheet(Stuff::Leaf, 3, 3, |u, v| {
        let r = 0.6 + 0.8 * chance((u * 3.) as u64 + (v * 3.) as u64 * 4 + seed * 16, 7);
        vec3(
            (0.5 - u) * size * r,
            0.25 * size * (u * 5. + v * 3.).sin(),
            (v - 0.5) * size * 1.3 * r,
        )
    })
}

fn strewn(seed: u64, i: u64) -> (Quat, [f32; 4]) {
    let c = |k: u64| chance(seed * 1000 + i, k);
    (
        Quat::from_rotation_y(c(0) * TAU)
            * Quat::from_rotation_x((c(1) - 0.5) * 0.7)
            * Quat::from_rotation_z((c(2) - 0.5) * 0.7),
        [c(3), c(4), c(5), c(6)],
    )
}

/// Leaves over a patch of far floor, `wide` across.
pub fn litter(seed: u64, count: u64, wide: f32) -> Shape {
    let kinds: Vec<_> = (0..10)
        .map(|i| {
            leaf(
                TREES[i as usize % 5],
                seed * 77 + i,
                0.35 + 0.5 * chance(seed, i),
            )
        })
        .collect();
    let mut shape = Shape::default();
    for i in 0..count {
        let (turned, [x, z, y, n]) = strewn(seed, i);
        let at = vec3((x - 0.5) * wide, 0.02 + 0.16 * y, (z - 0.5) * wide);
        shape.add(
            &kinds[(n * 10.) as usize].clone().numbered(chance(i, seed)),
            Mat4::from_rotation_translation(turned, at),
        );
    }
    shape
}

/// Crumbs of leaf and rind, and small bits of twig.
pub fn crumbs(seed: u64, count: u64, wide: f32) -> Shape {
    let mut shape = Shape::default();
    for i in 0..count {
        let (turned, [x, z, y, n]) = strewn(seed + 300, i);
        let size = 0.05 + 0.16 * n * n;
        let mut bit = if i % 5 == 0 {
            twig(seed * 91 + i, size * 4., 0.012 + 0.015 * n, 6)
        } else {
            crumb(i, size)
        };
        bit = bit.numbered(chance(i, seed + 5));
        shape.add(
            &bit,
            Mat4::from_rotation_translation(
                turned,
                vec3((x - 0.5) * wide, 0.03 * y, (z - 0.5) * wide),
            ),
        );
    }
    shape
}

/// The way a shoot goes that changed its mind at every bud, along z and about the origin.
fn crooked(seed: u64, long: f32, buds: usize, by: f32) -> impl Fn(f32) -> Vec3 {
    let mut nodes = vec![Vec3::ZERO];
    let mut ahead = Vec3::Z;
    for i in 0..buds as u64 {
        let c = |k: u64| chance(seed * 97 + i, k) - 0.5;
        ahead = (ahead + vec3(c(140) * by, c(141) * by * 0.45 - ahead.y * 0.3, 0.12)).normalize();
        let last = nodes[i as usize];
        nodes.push(last + ahead * long / buds as f32);
    }
    let middle = (nodes[0] + nodes[buds]) * 0.5;
    let at = move |v: f32| {
        let t = v.clamp(0., 1.) * buds as f32;
        let i = (t as usize).min(buds - 1);
        nodes[i].lerp(nodes[i + 1], t - i as f32) - middle
    };
    let soft = 0.13 / buds as f32;
    move |v| (at(v - soft) + at(v) + at(v + soft)) / 3.
}

/// A shoot along such a way, knobbed where its buds were and broken off at the end.
fn shoot(
    seed: u64,
    way: &impl Fn(f32) -> Vec3,
    long: f32,
    thick: f32,
    buds: usize,
    along: usize,
) -> Shape {
    let k = chance(seed, 22) * 9.;
    Shape::tube(
        Stuff::Wood,
        8,
        along,
        |v| {
            let off = (v * buds as f32 - (v * buds as f32).round()) / 0.12;
            let ends = 1. - 0.9 * (2. * v - 1.).abs().powi(300);
            (
                way(v),
                thick * (1. - 0.6 * v) * (1. + 0.30 * (-off * off).exp()) * ends,
            )
        },
        |u, v| {
            thick
                * (0.45 * (noise(u * 5. + k, v * long * 4.) - 0.5)
                    + 0.20 * (noise(u * 3. + k, v * long * 17.) - 0.5))
                * (1. - 0.9 * (2. * v - 1.).abs().powi(300))
        },
    )
}

pub fn twig(seed: u64, long: f32, thick: f32, along: usize) -> Shape {
    let buds = 3 + (chance(seed, 23) * 4.) as usize;
    shoot(
        seed,
        &crooked(seed, long, buds, 0.55),
        long,
        thick,
        buds,
        along,
    )
}

/// A fallen branch with its side shoots, and theirs.
pub fn branch(seed: u64, long: f32, thick: f32) -> Shape {
    let buds = 9;
    let way = crooked(seed, long, buds, 0.38);
    let mut shape = shoot(seed, &way, long, thick, buds, 72);
    for i in 1..buds as u64 {
        let c = |k: u64| chance(seed * 31 + i, k);
        if c(0) < 0.25 {
            continue;
        }
        let v = i as f32 / buds as f32;
        let side = if i % 2 == 0 { 1. } else { -1. };
        let part = long * (0.10 + 0.30 * c(1)) * (1.1 - 0.6 * v);
        let turned = Quat::from_rotation_y(side * (0.65 + 0.35 * c(2)))
            * Quat::from_rotation_x(0.25 - 0.45 * c(3));
        let knots = 5;
        let own = crooked(seed * 7 + i, part, knots, 0.5);
        let start = own(0.);
        let from = |p: Vec3| p - start;
        shape.add(
            &shoot(
                seed * 7 + i,
                &own,
                part,
                thick * (0.55 - 0.25 * v),
                knots,
                30,
            )
            .moved(from),
            Mat4::from_rotation_translation(turned, way(v)),
        );
        for j in 1..4_u64 {
            let w = j as f32 / knots as f32 + 0.1;
            let small = part * (0.25 + 0.25 * chance(seed + i * 9 + j, 24));
            let thin = crooked(seed * 13 + i * 5 + j, small, 3, 0.5);
            let foot = thin(0.);
            let spread = Quat::from_rotation_y(if j % 2 == 0 { 0.8 } else { -0.8 });
            shape.add(
                &shoot(i + j, &thin, small, thick * 0.17, 3, 12).moved(|p| p - foot),
                Mat4::from_rotation_translation(turned * spread, way(v) + turned * from(own(w))),
            );
        }
    }
    shape
}

/// A cushion of moss: sprigs leaning out from the middle, each with its scales.
/// Coarser ones have fewer and thicker sprigs, for where they are far. Of the fine ones every third
/// is of the kind whose shoots stand apart like stars, and another has stalks with its spores.
pub fn moss(seed: u64, wide: f32, tall: f32, coarse: bool) -> Shape {
    let starry = !coarse && seed % 3 == 2;
    let (count, whorls, round, thick) = match (coarse, starry) {
        (true, _) => (90, 6, 3, 1.1),
        (_, true) => (80, 8, 8, 1.25),
        _ => (230, 11, 3, 0.62),
    };
    let (tall, slim) = if starry {
        (tall * 1.5, 0.45)
    } else {
        (tall, 1.)
    };
    let mut shape = Shape::default();
    if !coarse && seed % 3 == 0 {
        for i in 0..22 {
            let c = |k: u64| chance(seed * 7000 + i, k);
            let (turn, r) = (c(0) * TAU, c(1).sqrt() * wide * 0.42);
            let (from, long) = (
                vec3(turn.cos(), 0., turn.sin()) * r,
                tall * (1.5 + 1.3 * c(2)),
            );
            let lean = vec3(c(3) - 0.5, 0., c(4) - 0.5) * 0.7;
            let stalk = Shape::tube(
                Stuff::Wood,
                3,
                9,
                |v| {
                    let nod = (v - 0.7).max(0.) * 1.6;
                    let at = from + (Vec3::Y * (v - nod * nod) + lean * (v * v + nod * nod)) * long;
                    (at, if v > 0.84 { 0.011 } else { 0.0032 })
                },
                |_, _| 0.,
            );
            shape.add(&stalk.numbered(c(5)), Mat4::IDENTITY);
        }
    }
    for i in 0..count {
        let c = |k: u64| chance(seed * 5000 + i, k);
        let (turn, r) = (c(0) * TAU, c(1).sqrt());
        let from = vec3(turn.cos(), 0., turn.sin()) * r * wide * 0.5;
        let lean =
            vec3(turn.cos(), 0., turn.sin()) * r * 0.55 + vec3(c(2) - 0.5, 0., c(3) - 0.5) * 0.9;
        // No cushion is even: shoots stand up out of it and lie down over its margin.
        let long = tall * (0.45 + 0.9 * c(4) * c(4)) * (1. - 0.45 * r * r);
        let side = lean.cross(Vec3::Y).normalize_or_zero();
        let place = move |v: f32| from + (Vec3::Y * v + lean * v * v * 0.8) * long;
        let mut sprig = Shape::default();
        for k in 0..whorls {
            let v = (k as f32 + 0.4) / whorls as f32;
            let at = place(v);
            let ahead = (place(v + 0.05) - at).normalize();
            let size = tall * 0.30 * thick * (1. - 0.55 * v);
            for j in 0..round {
                let spun =
                    Quat::from_axis_angle(ahead, j as f32 * TAU / round as f32 + k as f32 * 1.1);
                let out = spun * ahead.cross(side + Vec3::X * 0.01).normalize();
                let edge = ahead.cross(out) * size * 0.17 * slim;
                let first = sprig.points.len() as u32;
                let normal = (ahead - out * 0.5).normalize();
                for (p, u, w) in [
                    (at - edge, 0., v),
                    (at + edge, 1., v),
                    (
                        at + (out + ahead * 0.9).normalize() * size,
                        0.5,
                        (v + 0.25).min(1.),
                    ),
                ] {
                    sprig.points.push(super::shape::Point {
                        at: p,
                        normal,
                        on: [u, w],
                    });
                }
                sprig
                    .faces
                    .push(([first, first + 1, first + 2], Stuff::Moss as u8 as f32));
            }
        }
        shape.add(&sprig.numbered(c(6)), Mat4::IDENTITY);
    }
    shape
}

/// A fern's frond, arching from the origin along z, its leaflets cut again. `open` in 0..1 unrolls it.
pub fn frond(seed: u64, long: f32) -> Shape {
    let c = |k: u64| chance(seed, k + 40) - 0.5;
    let (rise, droop, sway) = (0.85 + 0.3 * c(0), 1.15 + 0.4 * c(1), 0.3 * c(2));
    let place = move |v: f32| {
        let lift = rise - droop * v;
        vec3(
            sway * v * v,
            (rise * v - 0.5 * droop * v * v) * 0.9,
            v * (1. - 0.18 * lift.abs()),
        ) * long
    };
    let mut shape = Shape::tube(
        Stuff::Green,
        5,
        30,
        |v| (place(v), 0.03 * (1. - 0.8 * v)),
        |_, _| 0.,
    );
    let pairs = 24_u64;
    for i in 0..pairs {
        let v = 0.14 + 0.85 * i as f32 / pairs as f32;
        let at = place(v);
        let ahead = (place((v + 0.01).min(1.)) - place(v - 0.01)).normalize();
        let reach = long * 0.27 * (PI * (0.10 + 0.88 * v)).sin().powf(0.8);
        let right = ahead.cross(Vec3::Y).normalize();
        let above = right.cross(ahead);
        for side in [-1., 1.] {
            let bow = 0.25 + 0.2 * chance(seed * 100 + i, 50);
            let own = chance(seed * 100 + i, if side > 0. { 51 } else { 52 });
            let d = |n: u64| chance(seed * 100 + i, n + if side > 0. { 0 } else { 20 });
            // Some are eaten short, and a few are gone.
            let reach = reach
                * (0.80 + 0.35 * d(60))
                * match d(61) {
                    m if m < 0.05 => continue,
                    m if m < 0.17 => 0.25 + 0.5 * d(62),
                    _ => 1.,
                };
            let (swept, bow) = (0.10 + 0.45 * d(63), bow * (0.4 + 0.9 * d(64)));
            let pinna = Shape::sheet(Stuff::Green, 2, 26, |u, w| {
                // Lobes all along it.
                let lobe =
                    0.45 + 0.55 * (((w * (12. + 2. * own) + own) * PI).sin().abs()).powf(0.6);
                let wide = reach * 0.130 * (1. - w * 0.9) * lobe;
                let out = right * side * w * reach + ahead * (swept * w + 0.10 * w * w) * reach;
                at + out
                    + ahead * (u - 0.5) * 2. * wide * side
                    + above * (-(w * w) * bow * reach + 0.10 * (u - 0.5).abs() * wide)
            });
            shape.add(&pinna, Mat4::IDENTITY);
        }
    }
    for point in &mut shape.points {
        point.on[0] = 0.25 + 0.5 * point.on[0];
    }
    shape
}

/// Three hearts on a stalk, folded down a little.
pub fn sorrel(seed: u64) -> Shape {
    let c = |k: u64| chance(seed, k + 60) - 0.5;
    let tall = 0.55 + 0.35 * c(0);
    let top = vec3(0.25 * c(1), tall, 0.25 * c(2));
    let mut shape = Shape::tube(
        Stuff::Green,
        4,
        8,
        |v| (top * v + vec3(0., 0., 0.05 * (v * 3.).sin()), 0.012),
        |_, _| 0.,
    )
    .numbered(0.9);
    let droop = 0.25 + 0.5 * chance(seed, 64);
    for i in 0..3 {
        let turned = Quat::from_rotation_y(i as f32 * TAU / 3. + c(3))
            * Quat::from_rotation_x(droop + 0.3 * c(4 + i));
        let (fold, size) = (0.15 + 0.45 * chance(seed, 68 + i), 0.9 + 0.25 * c(7 + i));
        let heart = Shape::sheet(Stuff::Heart, 16, 10, |u, v| {
            // Two round lobes with a notch between them, folded along the middle.
            let x = (0.5 - u) * 2.;
            let lobe = (1. - (2. * x.abs() - 1.).powi(2)).max(0.).sqrt();
            let long = (0.235 + 0.085 * lobe) * (1. - 0.38 * smoothstep(0.55, 1., x.abs()));
            let out = x * 0.235 * v.powf(0.62);
            let wave = 0.012 * (x * 7. + v * 5. + seed as f32).sin() * v;
            vec3(
                out * (1. - 0.35 * fold),
                fold * out.abs() - 0.13 * v * v + wave,
                long * v,
            ) * size
        })
        .numbered(c(10 + i) + 0.5);
        shape.add(&heart, Mat4::from_rotation_translation(turned, top));
    }
    shape
}

/// Blades from one foot.
pub fn grass(seed: u64, blades: u64, long: f32) -> Shape {
    let mut shape = Shape::default();
    for i in 0..blades {
        let c = |k: u64| chance(seed * 400 + i, k);
        let turned = Quat::from_rotation_y(c(0) * TAU);
        let (reach, droop) = (long * (0.5 + 0.7 * c(1)), 0.6 + 1.3 * c(2));
        let from = vec3(c(3) - 0.5, 0., c(4) - 0.5) * 0.35;
        let blade = Shape::sheet(Stuff::Green, 2, 12, |u, v| {
            let wide = 0.028 * (1. - v * v);
            let out = v * v * 0.55 * droop;
            vec3(
                (0.5 - u) * 2. * wide,
                (v - 0.32 * droop * v * v) * reach + (u - 0.5).abs() * 0.02,
                out * reach,
            )
        });
        shape.add(
            &blade.numbered(c(5)),
            Mat4::from_rotation_translation(turned, from),
        );
    }
    shape
}

/// A seedling or a spray of ivy: broad leaves up a thin stem.
pub fn sprout(seed: u64, leaves: u64, tall: f32) -> Shape {
    let c = |k: u64| chance(seed, k + 80) - 0.5;
    let top = vec3(0.4 * c(0), 1., 0.4 * c(1)) * tall;
    let mut shape = Shape::tube(
        Stuff::Green,
        5,
        10,
        |v| {
            (
                top * v + vec3(0.03 * (v * 7.).sin(), 0., 0.),
                0.019 * (1.25 - v),
            )
        },
        |_, _| 0.,
    );
    for i in 0..leaves {
        let v = 0.35 + 0.65 * i as f32 / (leaves as f32 - 1.).max(1.);
        let turned = Quat::from_rotation_y(i as f32 * 2.4 + c(2))
            * Quat::from_rotation_x(0.15 + 0.5 * chance(seed + i, 90));
        let long = 0.62 * (0.7 + 0.5 * chance(seed + i, 91));
        let d = |k: u64| chance(seed * 50 + i, k + 400) - 0.5;
        let tree = [Tree::Beech, Tree::Hazel, Tree::Birch][(seed % 3) as usize];
        let (fold, arch, twist, wave) = (
            0.15 + 0.5 * chance(seed * 50 + i, 404),
            0.10 + 0.35 * chance(seed * 50 + i, 405),
            0.5 * d(0),
            0.02 + 0.05 * chance(seed * 50 + i, 406),
        );
        const TEETH: usize = 20;
        let blade = Shape::sheet(Stuff::Green, 8, TEETH * 2, |u, w| {
            let x = (0.5 - u) * 2.;
            // Teeth that point onward, and no side like the other.
            let tooth = match ((w * TEETH as f32 * 2.).round() as usize) % 2 {
                0 => 0.98,
                _ => 1.02,
            };
            let edge = 1. + (tooth - 1.) * x.abs().powi(6) + 0.10 * d(1) * x.signum();
            let out = x * tree.outline(w.clamp(0.01, 0.99), 0.4) * 1.10 * edge;
            let side = if w < 0.02 { out * 0.4 } else { out };
            let ripple = wave * (w * (15. + 9. * d(2)) + x.signum() * 1.7).sin() * x * x;
            let at = vec3(
                side,
                fold * side.abs() * (1. - 0.6 * side.abs()) + ripple,
                0.,
            );
            Quat::from_rotation_z(twist * w) * at * long
                + vec3(0.05 * d(3) * w * w, -arch * w * w, w + 0.16) * long
        });
        let mut blade = blade;
        blade.add(
            &Shape::tube(
                Stuff::Green,
                4,
                3,
                |w| (vec3(0., 0.02 * (w * PI).sin(), 0.20 * w) * long, 0.014),
                |_, _| 0.,
            ),
            Mat4::IDENTITY,
        );
        shape.add(
            &blade.numbered(chance(seed + i, 92)),
            Mat4::from_rotation_translation(turned, top * v),
        );
    }
    shape
}

/// A windflower: six petals over a ruff of cut leaves.
pub fn windflower(seed: u64) -> Shape {
    let c = |k: u64| chance(seed, k + 100) - 0.5;
    let top = vec3(0.35 * c(0), 1.15 + 0.4 * c(1), 0.35 * c(2));
    let mut shape = Shape::tube(Stuff::Green, 5, 10, |v| (top * v, 0.016), |_, _| 0.);
    let face =
        Quat::from_rotation_y(c(3) * TAU) * Quat::from_rotation_x(0.35 + 0.7 * chance(seed, 106));
    for i in 0..6_u64 {
        let turned = face * Quat::from_rotation_y(i as f32 * TAU / 6.);
        // Some are half shut or going over, and here and there a petal has dropped.
        let d = |k: u64| chance(seed * 60 + i, k + 110);
        if d(0) < 0.06 {
            continue;
        }
        let (long, wide) = (0.27 + 0.10 * d(1), 0.080 + 0.050 * d(2));
        let (lift, curl) = (
            0.9 * chance(seed, 107).powi(2) + 0.25 * d(3),
            0.16 * (d(4) - 0.3),
        );
        let petal = Shape::sheet(Stuff::Petal, 4, 8, |u, v| {
            let x = (0.5 - u) * 2. * wide * (v * PI * 0.8 + 0.12).sin().powf(0.7);
            let crease = 0.014 * (v * 9. + d(5) * 9. + u * 4.).sin() * v;
            vec3(
                x + 0.10 * (d(6) - 0.5) * v * v,
                lift * long * v * v - curl * v.powi(4) + 0.9 * x * x + crease,
                0.02 + long * v,
            )
        });
        shape.add(&petal, Mat4::from_rotation_translation(turned, top));
    }
    for i in 0..14 {
        let (turned, [x, y, z, _]) = strewn(seed, i);
        let spot = Shape::ball(Stuff::Petal, 4, |_| 0.012)
            .moved(|p| p + (vec3(x, y + 0.7, z) - 0.5).normalize() * 0.05);
        let mut spot = spot;
        spot.points.iter_mut().for_each(|p| p.on[1] = 0.);
        shape.add(
            &spot,
            Mat4::from_rotation_translation(face * turned, top + face * vec3(0., 0.05, 0.)),
        );
    }
    for i in 0..9 {
        let turned = Quat::from_rotation_y(i as f32 * TAU / 9. + c(5))
            * Quat::from_rotation_x(0.35 + 0.3 * chance(seed + i, 108));
        let cut = Shape::sheet(Stuff::Green, 2, 10, |u, v| {
            let x = (0.5 - u) * 2. * 0.075 * (v * PI).sin() * (0.7 + 0.5 * (v * 17.).sin());
            vec3(x, 0., 0.50 * v)
        });
        shape.add(&cut, Mat4::from_rotation_translation(turned, top * 0.62));
    }
    shape
}

pub fn acorn(seed: u64) -> Shape {
    let mut shape = Shape::lathe(
        Stuff::Nut,
        14,
        12,
        |v| ((v * PI).sin().powf(0.8) * 0.105, v * 0.32),
        |p, _, _| p,
    );
    if !seed.is_multiple_of(3) {
        shape.add(
            &Shape::lathe(
                Stuff::Wood,
                16,
                8,
                |v| ((v * PI * 0.55).sin() * 0.135, 0.13 * v * v - 0.03),
                |p, u, v| p * (1. + 0.10 * noise(u * 24., v * 9.)),
            )
            .bare(),
            Mat4::IDENTITY,
        );
    }
    shape
}

/// A cone of overlapping scales, lying along z.
pub fn cone(seed: u64) -> Shape {
    let mut shape = Shape::default();
    let count = 70_u64;
    for i in 0..count {
        let v = i as f32 / count as f32;
        let turned = Quat::from_rotation_z(i as f32 * 2.39996);
        let r = 0.17 * (PI * (0.12 + 0.86 * v)).sin().powf(0.7);
        let open = 0.35 + 0.5 * chance(seed, 120);
        let scale = Shape::sheet(Stuff::Nut, 3, 3, |u, w| {
            let x = (0.5 - u) * 0.13 * (1. - 0.5 * w * w);
            vec3(
                x,
                r * (0.4 + 0.6 * w) + open * 0.10 * w - x * x * 3.,
                (v - 0.5) * 0.85 + 0.12 * w,
            )
        });
        shape.add(&scale, Mat4::from_quat(turned));
    }
    shape
}

/// How far on a foxglove is.
#[derive(Clone, Copy, PartialEq)]
pub enum Spire {
    /// Its leaves only, close to the ground.
    Leaves,
    /// So much of its spire is over, and up to so much of it is open.
    Blooms(f32, f32),
    /// Dry, with what holds its seed.
    Seeds,
}
/// From the first leaves to the seed.
pub const SPIRES: [Spire; 5] = [
    Spire::Leaves,
    Spire::Blooms(0., 0.45),
    Spire::Blooms(0.12, 0.80),
    Spire::Blooms(0.55, 1.),
    Spire::Seeds,
];

/// One bell along z, its lower lip toward -y.
fn bell(long: f32, wide: f32) -> Shape {
    Shape::sheet(Stuff::Bell, 14, 9, |u, v| {
        let (sin, cos) = (u.fract() * TAU).sin_cos();
        let flare = smoothstep(0.80, 1., v);
        // Four lobes, of which the lowest stands out.
        let lobe = 1. + flare * (0.07 * (4. * u * TAU).cos() + 0.15 * (-sin).max(0.).powi(2));
        let r = wide * (0.30 + 0.58 * smoothstep(0.05, 0.42, v) + 0.10 * v + 0.20 * flare) * lobe;
        let out = v * long * (1. + 0.13 * flare * (-sin).max(0.));
        vec3(r * cos, r * sin * 0.92 - 0.10 * long * v * v, out)
    })
}

/// A foxglove: large soft leaves close to the ground, and bells down one side of a spire.
pub fn foxglove(seed: u64, spire: Spire) -> Shape {
    let c = |k: u64| chance(seed * 977 + 5, k);
    let mut shape = Shape::default();
    let leaf = |long: f32, k: u64| {
        Shape::sheet(Stuff::Green, 6, 13, |u, v| {
            let x = (0.5 - u) * 2.;
            let wide =
                0.24 * long * (v * PI * 0.96 + 0.06).sin().powf(0.8) * smoothstep(-0.1, 0.45, v);
            // It arches over, puckered between its veins.
            let pucker = 0.022 * (v * 30. - x.abs() * 6.).sin() * x.abs();
            let arch = 0.66 * v - (0.50 + 0.30 * c(k)) * v * v;
            vec3(
                x * wide.max(0.02),
                arch * long + 0.30 * wide * x * x + pucker * long,
                v * long * 0.92,
            )
        })
    };
    let leaves = 9;
    for i in 0..leaves {
        let turned = Quat::from_rotation_y(i as f32 * 2.399 + c(1));
        let long = 1.15 + 0.75 * c(10 + i);
        let from = turned * vec3(0., 0.02, 0.05);
        shape.add(
            &leaf(long, 30 + i),
            Mat4::from_rotation_translation(turned, from),
        );
    }
    if spire == Spire::Leaves {
        return shape;
    }
    let tall = 2.9 + 0.9 * c(2);
    let lean = vec3(0.9 * (c(3) - 0.5), 0., 0.5 * (c(4) - 0.5));
    let at = |v: f32| {
        // The tip nods over while it grows.
        let nod = 0.16 * smoothstep(0.86, 1., v).powi(2);
        vec3(0., v * tall, nod) + lean * v * v * tall * 0.5
    };
    let dry = spire == Spire::Seeds;
    let stalk = if dry { Stuff::Wood } else { Stuff::Green };
    shape.add(
        &Shape::tube(stalk, 8, 40, |v| (at(v), 0.055 - 0.040 * v), |_, _| 0.),
        Mat4::IDENTITY,
    );
    if !dry {
        for i in 0..5 {
            let v = 0.06 + 0.065 * i as f32;
            let turned = Quat::from_rotation_y(i as f32 * 2.399 + 2. * c(5));
            let placed = Mat4::from_rotation_translation(turned, at(v));
            shape.add(&leaf(0.95 - 0.13 * i as f32, 50 + i), placed);
        }
    }
    let bells = 19;
    for i in 0..bells {
        let up = i as f32 / (bells - 1) as f32;
        let from = at(0.33 + 0.655 * up);
        // All round the stalk, and then drawn to the side of the light.
        let round = (i as f32 * 2.399 + PI).rem_euclid(TAU) - PI;
        let turned = Quat::from_rotation_y(round * 0.68 + 0.3 * (c(100 + i) - 0.5));
        let size = (1.0 - 0.62 * up) * (0.82 + 0.36 * c(140 + i));
        let (over, open) = match spire {
            Spire::Blooms(over, open) => (over, open),
            _ => (1.1, 1.1),
        };
        let grown = smoothstep(open + 0.30, open, up);
        let green = if dry { Stuff::Nut } else { Stuff::Green };
        let cup = |r: f32, long: f32| {
            Shape::ball(green, 7, |_| 1.).moved(|p| vec3(p.x * r, p.y * r, p.z * long + long * 0.6))
        };
        let (droop, what) = if up < over {
            // What is left when a bell has dropped.
            (0.1, cup(0.055 * size, 0.10 * size))
        } else if grown > 0.35 {
            let mut what = bell(0.56 * size * grown, 0.122 * size * (0.55 + 0.45 * grown));
            what.add(&cup(0.052 * size, 0.055 * size), Mat4::IDENTITY);
            (0.50 + (0.42 + 0.14 * c(180 + i)) * grown, what)
        } else {
            (-0.2, cup(0.030 + 0.05 * grown, 0.05 + 0.12 * grown))
        };
        let turned = turned * Quat::from_rotation_x(droop);
        shape.add(
            &what,
            Mat4::from_rotation_translation(turned, from + turned * vec3(0., 0., 0.03)),
        );
    }
    shape
}
