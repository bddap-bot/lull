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
    /// How long a leaf is, and half its breadth along it, both of its length.
    fn outline(self, v: f32) -> f32 {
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
                belly(0.62, 0.30) * (0.72 + 0.34 * (v * 26. + 0.6).sin()).clamp(0.38, 1.06)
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
    let long = tree.long() * (0.9 + 0.3 * c(4));
    let bend = move |x: f32, z: f32| {
        // Rolled about its midrib, arched along it.
        let (side, out) = (x.signum(), x.abs());
        let turn = out * (roll * 2.6) + fold * smoothstep(0., 0.05, out) * 0.5;
        let y = out * (turn * 0.5).sin();
        let w = out * (turn * 0.5).cos();
        let ripple =
            wave * 0.10 * ((z * 9. + side * 1.3).sin() + (z * 17. + side).sin() * 0.5) * out * 3.;
        let along = z - 0.5;
        let a = arch * along;
        let p = vec3(side * w, y + ripple, along * a.cos()) + vec3(0., along * a.sin(), 0.);
        Quat::from_rotation_z(twist * along) * p * long
    };
    let mut shape = if tree == Tree::Maple {
        Shape::sheet(Stuff::Leaf, 72, 5, |u, v| {
            let turn = (0.5 - u) * TAU;
            let r = maple(turn) * 0.62 * v;
            bend(-turn.sin() * r, 0.36 + turn.cos() * r)
        })
    } else {
        Shape::sheet(
            Stuff::Leaf,
            10,
            if tree == Tree::Oak { 34 } else { 18 },
            |u, v| bend((0.5 - u) * 2. * tree.outline(v.clamp(0.004, 0.996)), v),
        )
    };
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
            5,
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
            Shape::sheet(Stuff::Leaf, 3, 3, |u, v| {
                let r = 0.6 + 0.8 * chance((u * 3.) as u64 + (v * 3.) as u64 * 4 + i * 16, 7);
                vec3(
                    (0.5 - u) * size * r,
                    0.25 * size * (u * 5. + v * 3.).sin(),
                    (v - 0.5) * size * 1.3 * r,
                )
            })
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
/// Coarser ones have fewer and thicker sprigs, for where they are far.
pub fn moss(seed: u64, wide: f32, tall: f32, coarse: bool) -> Shape {
    let (count, whorls, thick) = if coarse { (54, 5, 1.55) } else { (130, 7, 1.) };
    let mut shape = Shape::default();
    for i in 0..count {
        let c = |k: u64| chance(seed * 5000 + i, k);
        let (turn, r) = (c(0) * TAU, c(1).sqrt());
        let from = vec3(turn.cos(), 0., turn.sin()) * r * wide * 0.5;
        let lean =
            vec3(turn.cos(), 0., turn.sin()) * r * 0.55 + vec3(c(2) - 0.5, 0., c(3) - 0.5) * 0.9;
        let long = tall * (0.55 + 0.7 * c(4)) * (1. - 0.45 * r * r);
        let side = lean.cross(Vec3::Y).normalize_or_zero();
        let place = move |v: f32| from + (Vec3::Y * v + lean * v * v * 0.8) * long;
        let mut sprig = Shape::default();
        for k in 0..whorls {
            let v = (k as f32 + 0.4) / whorls as f32;
            let at = place(v);
            let ahead = (place(v + 0.05) - at).normalize();
            let size = tall * 0.30 * thick * (1. - 0.55 * v);
            for j in 0..3_u64 {
                let spun = Quat::from_axis_angle(ahead, j as f32 * TAU / 3. + k as f32 * 1.1);
                let out = spun * ahead.cross(side + Vec3::X * 0.01).normalize();
                let edge = ahead.cross(out) * size * 0.20;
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
            let pinna = Shape::sheet(Stuff::Green, 2, 26, |u, w| {
                // Lobes all along it.
                let lobe =
                    0.45 + 0.55 * (((w * (12. + 2. * own) + own) * PI).sin().abs()).powf(0.6);
                let wide = reach * 0.110 * (1. - w * 0.9) * lobe;
                let out = right * side * w * reach + ahead * (0.30 * w + 0.10 * w * w) * reach;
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
            let out = x * tree.outline(w.clamp(0.01, 0.99)) * 1.10 * edge;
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
    for i in 0..6 {
        let turned = face * Quat::from_rotation_y(i as f32 * TAU / 6.);
        let petal = Shape::sheet(Stuff::Petal, 4, 8, |u, v| {
            let x = (0.5 - u) * 2. * 0.115 * (v * PI * 0.8 + 0.12).sin().powf(0.7);
            vec3(x, 0.16 * v * v + 0.6 * x * x, 0.02 + 0.34 * v)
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
    Shape::sheet(Stuff::Bell, 20, 12, |u, v| {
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
        Shape::sheet(Stuff::Green, 8, 18, |u, v| {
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
    let bells = 24;
    for i in 0..bells {
        let up = i as f32 / (bells - 1) as f32;
        let from = at(0.33 + 0.655 * up);
        // All round the stalk, and then drawn to the side of the light.
        let round = (i as f32 * 2.399 + PI).rem_euclid(TAU) - PI;
        let turned = Quat::from_rotation_y(round * 0.68 + 0.3 * (c(100 + i) - 0.5));
        let size = 1.12 - 0.66 * up + 0.16 * (c(140 + i) - 0.5);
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
