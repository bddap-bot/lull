//! Mushrooms. Each kind has its colors, its shape, where it grows and when.
use super::shape::{Shape, Stuff};
use lull::loam_state::chance;
use lull::noise::{fractal, mix, noise, smoothstep};
use macroquad::prelude::{vec3, Mat4, Quat, Vec3};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Body {
    /// A cap on a stalk.
    Cap,
    Funnel,
    Bracket,
    Fan,
    Cup,
    Ball,
    Comb,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Home {
    Floor,
    Wood,
}

pub struct Kind {
    /// The skin and how it shines, the gills, the stalk.
    pub skin: [f32; 4],
    pub gills: [f32; 3],
    pub stalk: [f32; 3],
    pub body: Body,
    pub home: Home,
    /// The stops at which it comes up, and how many it stays.
    pub comes: (u64, u64),
    pub stays: u64,
    /// How wide its cap grows, and how many times as long and as thick its stalk is.
    pub wide: f32,
    pub long: f32,
    pub thick: f32,
    /// How many stand together, and how closely, in widths.
    pub together: (u64, u64),
    pub apart: f32,
    /// How much of it there is.
    pub common: f32,
    /// How much its stalk swells at the foot, how far up, and over what length.
    pub bulb: [f32; 3],
    /// Whether its cap comes to a point, has gills, wears the rags of a veil, or a ring on the
    /// stalk is left of one.
    pub pointed: bool,
    pub gilled: bool,
    pub ragged: bool,
    pub ringed: bool,
    /// Whether it comes every year and carries snow.
    pub wintry: bool,
}
impl Kind {
    /// Whether any is seen once snow lies deep: what is soft and stands on the ground is not.
    pub fn outlasts_snow(&self) -> bool {
        self.wintry || self.home == Home::Wood || self.body == Body::Cup
    }
}

const fn kind(body: Body, home: Home, skin: [f32; 4], gills: [f32; 3], stalk: [f32; 3]) -> Kind {
    Kind {
        skin,
        gills,
        stalk,
        body,
        home,
        comes: (0, 11),
        stays: 3,
        wide: 0.4,
        long: 1.6,
        thick: 0.16,
        together: (1, 3),
        apart: 1.4,
        common: 1.,
        bulb: [0., 0., 1.],
        pointed: false,
        gilled: true,
        ragged: false,
        ringed: false,
        wintry: false,
    }
}

pub const KINDS: [Kind; 20] = [
    Kind {
        comes: (5, 6),
        stays: 3,
        wide: 0.50,
        long: 1.7,
        thick: 0.17,
        together: (1, 4),
        apart: 1.6,
        common: 1.0,
        ragged: true,
        ringed: true,
        bulb: [0.6, 0.10, 0.11],
        ..kind(
            Body::Cap,
            Home::Floor,
            [0.30, 0.036, 0.016, 0.5],
            [0.62, 0.57, 0.46],
            [0.66, 0.62, 0.52],
        )
    },
    Kind {
        comes: (3, 5),
        stays: 3,
        wide: 0.33,
        long: 1.3,
        thick: 0.2,
        together: (5, 12),
        apart: 1.2,
        common: 1.6,
        ..kind(
            Body::Funnel,
            Home::Floor,
            [0.43, 0.215, 0.055, 0.12],
            [0.45, 0.255, 0.085],
            [0.50, 0.31, 0.11],
        )
    },
    Kind {
        comes: (4, 8),
        stays: 2,
        wide: 0.17,
        long: 4.2,
        thick: 0.09,
        together: (7, 18),
        apart: 1.5,
        common: 1.8,
        ..kind(
            Body::Cap,
            Home::Wood,
            [0.35, 0.28, 0.225, 0.25],
            [0.52, 0.47, 0.42],
            [0.22, 0.14, 0.09],
        )
    },
    Kind {
        comes: (4, 6),
        stays: 2,
        wide: 0.6,
        long: 1.35,
        thick: 0.36,
        together: (1, 3),
        apart: 1.3,
        common: 0.9,
        gilled: false,
        bulb: [0.5, 0.2, 0.3],
        ..kind(
            Body::Cap,
            Home::Floor,
            [0.27, 0.125, 0.045, 0.4],
            [0.58, 0.50, 0.27],
            [0.50, 0.41, 0.28],
        )
    },
    Kind {
        comes: (6, 7),
        stays: 2,
        wide: 0.36,
        long: 2.4,
        thick: 0.17,
        together: (9, 24),
        apart: 0.62,
        common: 0.8,
        ringed: true,
        ..kind(
            Body::Cap,
            Home::Wood,
            [0.50, 0.275, 0.085, 0.35],
            [0.60, 0.48, 0.32],
            [0.45, 0.31, 0.17],
        )
    },
    Kind {
        comes: (5, 7),
        stays: 2,
        wide: 0.22,
        long: 2.7,
        thick: 0.13,
        together: (4, 11),
        apart: 1.6,
        common: 1.3,
        ..kind(
            Body::Cap,
            Home::Floor,
            [0.165, 0.110, 0.150, 0.15],
            [0.17, 0.095, 0.17],
            [0.21, 0.155, 0.19],
        )
    },
    Kind {
        comes: (3, 6),
        stays: 2,
        wide: 0.48,
        long: 1.1,
        thick: 0.25,
        together: (1, 4),
        apart: 1.6,
        common: 1.2,
        ..kind(
            Body::Cap,
            Home::Floor,
            [0.24, 0.029, 0.024, 0.08],
            [0.70, 0.66, 0.54],
            [0.70, 0.66, 0.60],
        )
    },
    Kind {
        comes: (8, 11),
        stays: 3,
        wide: 0.30,
        long: 1.7,
        thick: 0.18,
        together: (8, 20),
        apart: 0.75,
        common: 1.8,
        wintry: true,
        ..kind(
            Body::Cap,
            Home::Wood,
            [0.74, 0.32, 0.045, 0.8],
            [0.70, 0.52, 0.27],
            [0.13, 0.065, 0.035],
        )
    },
    Kind {
        comes: (9, 14),
        stays: 4,
        wide: 0.75,
        long: 0.3,
        thick: 0.2,
        together: (5, 9),
        apart: 0.55,
        common: 1.3,
        wintry: true,
        ..kind(
            Body::Fan,
            Home::Wood,
            [0.50, 0.465, 0.42, 0.35],
            [0.70, 0.66, 0.56],
            [0.6, 0.55, 0.46],
        )
    },
    Kind {
        comes: (5, 7),
        stays: 3,
        wide: 0.24,
        long: 0.9,
        thick: 0.6,
        together: (3, 7),
        apart: 1.05,
        common: 1.2,
        ..kind(
            Body::Ball,
            Home::Floor,
            [0.64, 0.575, 0.46, 0.05],
            [0.6, 0.55, 0.45],
            [0.6, 0.54, 0.43],
        )
    },
    Kind {
        comes: (0, 11),
        stays: 12,
        wide: 0.55,
        long: 0.3,
        thick: 0.2,
        together: (6, 11),
        apart: 0.36,
        common: 0.8,
        wintry: true,
        ..kind(
            Body::Bracket,
            Home::Wood,
            [0.30, 0.205, 0.135, 0.1],
            [0.6, 0.55, 0.45],
            [0.5, 0.45, 0.4],
        )
    },
    Kind {
        comes: (10, 13),
        stays: 2,
        wide: 0.15,
        long: 0.6,
        thick: 0.2,
        together: (4, 11),
        apart: 1.2,
        common: 2.4,
        ..kind(
            Body::Cup,
            Home::Floor,
            [0.46, 0.036, 0.020, 0.3],
            [0.6, 0.3, 0.25],
            [0.62, 0.40, 0.33],
        )
    },
    Kind {
        comes: (6, 7),
        stays: 2,
        wide: 0.42,
        long: 1.5,
        thick: 0.10,
        together: (4, 10),
        apart: 0.9,
        common: 1.1,
        ringed: true,
        ..kind(
            Body::Cap,
            Home::Wood,
            [0.76, 0.74, 0.69, 0.95],
            [0.74, 0.72, 0.66],
            [0.66, 0.63, 0.56],
        )
    },
    Kind {
        comes: (1, 1),
        stays: 2,
        wide: 0.34,
        long: 1.0,
        thick: 0.35,
        together: (1, 4),
        apart: 2.4,
        common: 0.9,
        ..kind(
            Body::Comb,
            Home::Floor,
            [0.34, 0.235, 0.125, 0.05],
            [0.5, 0.42, 0.3],
            [0.68, 0.62, 0.50],
        )
    },
    Kind {
        comes: (3, 7),
        stays: 2,
        wide: 0.13,
        long: 4.6,
        thick: 0.10,
        together: (6, 14),
        apart: 2.2,
        common: 1.8,
        ..kind(
            Body::Cap,
            Home::Floor,
            [0.55, 0.19, 0.035, 0.3],
            [0.72, 0.36, 0.12],
            [0.60, 0.34, 0.14],
        )
    },
    Kind {
        comes: (1, 5),
        stays: 3,
        wide: 0.95,
        long: 0.3,
        thick: 0.2,
        together: (3, 6),
        apart: 0.42,
        common: 0.7,
        ..kind(
            Body::Bracket,
            Home::Wood,
            [0.80, 0.42, 0.055, 0.1],
            [0.78, 0.66, 0.16],
            [0.5, 0.45, 0.4],
        )
    },
    Kind {
        comes: (1, 3),
        stays: 2,
        wide: 0.26,
        long: 2.6,
        thick: 0.16,
        together: (9, 22),
        apart: 0.8,
        common: 1.6,
        pointed: true,
        ..kind(
            Body::Cap,
            Home::Wood,
            [0.50, 0.36, 0.20, 0.4],
            [0.30, 0.22, 0.17],
            [0.66, 0.62, 0.55],
        )
    },
    Kind {
        comes: (1, 3),
        stays: 2,
        wide: 0.42,
        long: 1.1,
        thick: 0.27,
        together: (4, 9),
        apart: 1.1,
        common: 0.6,
        ..kind(
            Body::Cap,
            Home::Floor,
            [0.56, 0.49, 0.37, 0.2],
            [0.58, 0.52, 0.42],
            [0.60, 0.55, 0.46],
        )
    },
    Kind {
        comes: (2, 5),
        stays: 2,
        wide: 0.36,
        long: 1.9,
        thick: 0.17,
        together: (4, 10),
        apart: 1.4,
        common: 1.9,
        ..kind(
            Body::Cap,
            Home::Floor,
            [0.30, 0.185, 0.095, 0.3],
            [0.52, 0.44, 0.32],
            [0.46, 0.36, 0.24],
        )
    },
    Kind {
        comes: (0, 9),
        stays: 2,
        wide: 0.15,
        long: 3.6,
        thick: 0.09,
        together: (8, 20),
        apart: 1.8,
        common: 1.6,
        ..kind(
            Body::Cap,
            Home::Floor,
            [0.30, 0.225, 0.145, 0.25],
            [0.48, 0.42, 0.33],
            [0.34, 0.25, 0.16],
        )
    },
];

impl Kind {
    /// Whether its cap is thin and its stalk a thread.
    pub fn slim(&self) -> bool {
        self.long > 3.
    }
}

/// How many ages of each kind are shaped, from the button to the old.
pub const AGES: usize = 3;

/// One mushroom, standing at the origin, as wide as it grows.
pub fn mushroom(which: usize, age: usize, seed: u64) -> Shape {
    let kind = &KINDS[which];
    let old = age as f32 / (AGES - 1) as f32;
    let shape = match kind.body {
        Body::Cap => capped(kind, old, seed),
        Body::Funnel => funnel(kind, old, seed),
        Body::Bracket | Body::Fan => shelf(kind, old, seed),
        Body::Cup => cup(old, seed),
        Body::Ball => ball(old, seed),
        Body::Comb => comb(kind, old, seed),
    };
    let wide = kind.wide * mix(0.62, 1.1, old);
    shape.moved(|p| p * wide)
}

/// Leant over with the top of a stalk of that length, which bends.
fn leant(p: Vec3, bend: f32, long: f32, turn: Quat) -> Vec3 {
    turn * (p - vec3(0., long, 0.)) + vec3(bend * long, long, 0.)
}
/// Bent as that stalk is, and more and more leant toward its top.
fn bent(p: Vec3, bend: f32, long: f32, turn: Quat) -> Vec3 {
    let stands = p + vec3(bend * p.y.max(0.).powi(2) / long, 0., 0.);
    stands.lerp(
        leant(p, bend, long, turn),
        smoothstep(long * 0.65, long, p.y),
    )
}

fn capped(kind: &Kind, old: f32, seed: u64) -> Shape {
    let c = |k: u64| chance(seed, k) - 0.5;
    let slim = kind.slim();
    let pointed = slim || kind.pointed;
    let high = if pointed {
        mix(1.35, 0.75, old)
    } else {
        mix(0.84, 0.36, old)
    } * (1. + 0.25 * c(1));
    // Low and thin at its margin once it is open.
    let power = if pointed { 1.25 } else { mix(0.95, 1.4, old) };
    let dip = if pointed {
        0.
    } else {
        0.25 * (c(2) + 0.1).max(0.) * smoothstep(0.4, 1., old)
    };
    let long = kind.long * mix(0.90, 1.25, old) * (1. + 0.35 * c(3)) / mix(0.8, 1.05, old);
    let thick = kind.thick * mix(1.35, 0.95, old);
    let wavy = 0.045 * old * (0.6 + c(4));
    let edge_drop = mix(0.22, 0.03, old);
    // Something has been at the margin of most that have stood a while, and none is quite even.
    let eaten = [70, 73, 76].map(|k| {
        let much = if slim {
            0.
        } else {
            0.20 * smoothstep(0.45, 1., old)
        };
        (
            chance(seed, k) * TAU,
            much * (2.2 * chance(seed, k + 1) - 1.5).max(0.),
            0.12 + 0.16 * chance(seed, k + 2),
        )
    });
    let own = chance(seed, 79) * 90.;
    let uneven = if slim { 0.03 } else { 0.09 + 0.08 * old };
    let out = move |t: f32, turn: f32| {
        // Over the top of the cap, t from its middle to its margin.
        let a = t * PI * 0.5;
        let wave = wavy * ((turn * 3. + seed as f32).sin() + 0.6 * (turn * 5. + 2.).sin()) * t * t;
        let bitten: f32 = eaten
            .iter()
            .map(|(at, deep, wide)| {
                let off = (turn - at + PI).rem_euclid(TAU) - PI;
                deep * (-(off / wide).powi(4)).exp()
            })
            .fold(0., f32::max);
        let (sin, cos) = turn.sin_cos();
        let lump = noise(t * cos * 2.3 + own, t * sin * 2.3 + own * 0.7) - 0.5;
        let dent = noise(t * cos * 6.1 + own, t * sin * 6.1 + own * 0.3) - 0.5;
        let wave = wave + uneven * (lump + 0.45 * dent) * smoothstep(0., 0.3, t);
        let round = 1. + 0.05 * (turn * 2. + 1.).sin() + uneven * 0.6 * lump;
        // A bite ends in a wall, which the gills stop at too.
        let r = a.sin().powf(0.92).min(1. - bitten) * round;
        let y =
            high * a.cos().max(0.).powf(power) - dip * (1. - t * t) * 0.9 - edge_drop * t.powi(6)
                + wave;
        (r, y)
    };
    let round = if slim { 32 } else { 56 };
    let mut shape = Shape::sheet(Stuff::Cap, round, 14, |u, v| {
        let turn = u.fract() * TAU;
        let t = (v / 0.88).min(1.);
        let (r, y) = out(t, turn);
        let under = ((v - 0.88) / 0.12).max(0.);
        let (r, y) = (r - 0.055 * under, y - 0.07 * (under * PI * 0.5).sin());
        vec3(r * turn.cos(), y, r * turn.sin())
    });
    let blades = if slim { 14 } else { 30 };
    let around = blades * 4;
    let stalk = thick * 0.95;
    let deep = if kind.gilled { mix(0.10, 0.2, old) } else { 0. };
    let gills = Shape::sheet(Stuff::Gill, around, 4, |u, v| {
        let turn = u.fract() * TAU;
        let r = mix(0.945, stalk, v);
        let t = (r / 1.0).clamp(0., 1.).asin() / (PI * 0.5);
        // Within the cap, which is not quite round, and the other way round, to face down.
        let (wide, y) = out(t, -turn);
        let r = wide * mix(0.96, r / wide.max(0.01), smoothstep(0.3, 0.8, v));
        let fold = 1. - (2. * (u * blades as f32).fract() - 1.).abs();
        let full = if ((u * blades as f32) as usize).is_multiple_of(2) {
            1.
        } else {
            smoothstep(0.75, 0.45, v)
        };
        let depth = deep * (v * PI * 0.8 + 0.25).sin().max(0.) * full * smoothstep(0.35, 0.8, fold);
        let flesh = 0.055 + 0.10 * v;
        vec3(r * turn.cos(), y - flesh - depth, -r * turn.sin())
    });
    shape.add(&gills, Mat4::IDENTITY);
    let top = Mat4::from_translation(vec3(0., long, 0.));
    let mut whole = Shape::default();
    whole.add(&shape, top);
    if kind.ragged {
        let warts = 90;
        for i in 0..warts {
            let t = (chance(seed + i, 20)).sqrt() * 0.95;
            let turn = chance(seed + i, 21) * TAU;
            let (r, y) = out(t, turn);
            let (r2, y2) = out(t + 0.03, turn);
            let steep = (y - y2).atan2(r2 - r);
            let size = 0.024 + 0.050 * chance(seed + i, 22).powi(2) * (1. - 0.6 * t);
            let place = Mat4::from_translation(vec3(r * turn.cos(), y + long, r * turn.sin()))
                * Mat4::from_quat(Quat::from_rotation_y(-turn) * Quat::from_rotation_z(-steep));
            let wart = Shape::ball(Stuff::Wart, 3, |p| {
                size * (0.8 + 0.7 * noise(p.x * 3. + i as f32, p.z * 3. + p.y * 2.))
            })
            .moved(|p| p * vec3(1. + 0.2 * old, 0.55 - 0.2 * old, 1. + 0.1 * old));
            whole.add(&wart, place);
        }
    }
    // The stalk ends inside the cap, however deep that has sunk in the middle.
    let ends = (0..24)
        .map(|k| out((k / 8) as f32 * 0.2, (k % 8) as f32 * TAU / 8.).1)
        .fold(f32::MAX, f32::min);
    let ends = (ends - 0.07).min(high * 0.5);
    let bend = c(6) * if slim { 0.9 } else { 0.28 };
    let lean =
        Quat::from_rotation_z(-(bend * 1.6).atan() * 0.8) * Quat::from_rotation_x(c(7) * 0.35);
    let mut stalk = Shape::default();
    let ringed = kind.ringed && old > 0.3;
    let grooves = seed as f32 * 1.7;
    stalk.add(
        &Shape::lathe(
            Stuff::Stem,
            14,
            16,
            |v| {
                let y = v * (long + ends) - 0.25 * (1. - v);
                let [much, at, over] = kind.bulb;
                let bulb = much * (-((v - at) / over).powi(2)).exp() + 0.18 * (1. - v);
                let flare = 0.35 * smoothstep(0.80, 1., v);
                let uneven = 0.30 * (noise(v * 3.1 + grooves, 7.) - 0.5);
                (thick * (1. - 0.18 * v + bulb + flare + uneven), y)
            },
            |p, u, v| {
                let rough = 1.
                    + 0.10 * (noise(u * 20. + grooves, v * 3.) - 0.5)
                    + if kind.ragged && v < 0.24 {
                        0.12 * (v * 150.).sin()
                    } else {
                        0.
                    };
                vec3(p.x * rough, p.y, p.z * rough)
            },
        ),
        Mat4::IDENTITY,
    );
    if ringed {
        stalk.add(
            &Shape::sheet(Stuff::Wart, 40, 5, |u, v| {
                let turn = u.fract() * TAU;
                let r = thick * (0.9 + 1.25 * v * (1. + 0.15 * (turn * 7.).sin()));
                let y = long * 0.74 - 0.22 * v * v * (1. + 0.3 * (turn * 5.).sin()) * thick / 0.17;
                vec3(r * turn.cos(), y, r * turn.sin())
            }),
            Mat4::IDENTITY,
        );
    }
    let mut whole = whole.moved(|p| leant(p, bend, long, lean));
    whole.add(&stalk.moved(|p| bent(p, bend, long, lean)), Mat4::IDENTITY);
    whole.round();
    whole
}

fn funnel(kind: &Kind, old: f32, seed: u64) -> Shape {
    let c = |k: u64| chance(seed, k) - 0.5;
    let long = kind.long * (1. + 0.3 * c(0));
    let deep = mix(0.05, 0.55, old);
    let frill = mix(0.03, 0.14, old);
    let rim = move |turn: f32| {
        frill
            * (0.7 * (turn * 2. + c(1) * 9.).sin()
                + 0.45 * (turn * 3. + c(2) * 9.).sin()
                + 0.4 * (turn * 7. + c(4) * 9.).sin()
                + 0.3 * (turn * 12. + c(5) * 9.).sin())
    };
    let stalk = kind.thick;
    let mut shape = Shape::sheet(Stuff::Cap, 40, 11, |u, v| {
        let turn = u.fract() * TAU;
        let t = (v / 0.9).min(1.);
        let over = ((v - 0.9) / 0.1).max(0.);
        let r = t * (1. + 0.7 * rim(turn + 1.) * t) - 0.05 * over;
        let y = long - deep * (1. - t).powf(1.4) + rim(turn) * t.powi(3)
            - 0.10 * t.powi(8)
            - 0.07 * over;
        vec3(r * turn.cos(), y, r * turn.sin())
    });
    let around = 24 * 4;
    shape.add(
        &Shape::sheet(Stuff::Gill, around, 9, |u, v| {
            let turn = -u.fract() * TAU;
            let t = 1. - v;
            let ridge = 1. - (2. * (u * 24.).fract() - 1.).abs();
            let r = mix(stalk, 0.95 * (1. + 0.7 * rim(turn + 1.)), t.powf(1.7));
            let y = mix(long * 0.32, long + rim(turn) - 0.17, t.powf(0.62))
                - 0.07 * ridge * (v * PI).sin();
            vec3(
                (r + 0.03 * ridge) * turn.cos(),
                y,
                (r + 0.03 * ridge) * turn.sin(),
            )
        }),
        Mat4::IDENTITY,
    );
    shape.add(
        &Shape::lathe(
            Stuff::Stem,
            18,
            12,
            |v| {
                (
                    stalk * (1.05 - 0.15 * (v * PI).sin()),
                    v * long * 0.4 - 0.15,
                )
            },
            |p, _, _| p,
        ),
        Mat4::IDENTITY,
    );
    let bend = c(3) * 0.7;
    let lean = Quat::from_rotation_z(-bend * 0.7) * Quat::from_rotation_x(0.5 * c(5));
    let mut shape = shape.moved(|p| bent(p, bend, long * 0.45, lean));
    shape.round();
    shape
}

/// A shelf that grows out along z from wood behind it.
fn shelf(kind: &Kind, old: f32, seed: u64) -> Shape {
    let c = |k: u64| chance(seed, k) - 0.5;
    let fan = kind.body == Body::Fan;
    let phase = c(0) * 9.;
    let edge = move |a: f32| {
        1. + 0.10 * (a * 3. + phase).sin()
            + 0.06 * (a * 7. + phase * 2.).sin()
            + 0.03 * (a * 13.).sin()
    };
    let thick = if fan { 0.13 } else { mix(0.10, 0.07, old) };
    let droop = 0.10 + 0.2 * c(1).abs();
    let place = move |u: f32, r: f32, down: f32| {
        let a = (u - 0.5) * PI * if fan { 0.92 } else { 1.08 };
        let r2 = r * edge(a);
        let wave = 0.07 * (a * 4. + phase).sin() * r * r;
        let rise = if fan { 0.40 * r.powi(2) } else { 0.10 * r };
        vec3(
            a.sin() * r2 * 1.15,
            rise + wave - droop * r.powi(3) - down,
            a.cos() * r2 * 0.85,
        )
    };
    let stuff = if fan { Stuff::Cap } else { Stuff::Bracket };
    // Faces up.
    let mut shape = Shape::sheet(stuff, 40, 18, |u, v| {
        let t = (v / 0.92).min(1.);
        let over = ((v - 0.92) / 0.08).max(0.);
        place(1. - u, 0.04 + 0.96 * t - 0.02 * over, thick * 0.7 * over)
    });
    let ribs = if fan { 26 } else { 10 };
    shape.add(
        &Shape::sheet(
            if fan { Stuff::Gill } else { stuff },
            ribs * 4,
            8,
            |u, v| {
                let fold = 1. - (2. * (u * ribs as f32).fract() - 1.).abs();
                let deep = if fan {
                    0.10 * fold * (v * PI).sin()
                } else {
                    0.
                };
                place(u, 0.04 + 0.935 * v, thick * mix(2.6, 0.7, v) + deep)
            },
        ),
        Mat4::IDENTITY,
    );
    let mut shape = shape.moved(|p| p + vec3(0., 0., -0.10));
    shape.round();
    shape
}

fn cup(old: f32, seed: u64) -> Shape {
    let c = |k: u64| chance(seed, k) - 0.5;
    let open = mix(0.72, 1.05, old);
    let wave = move |turn: f32| 0.07 * old * ((turn * 3. + c(0) * 9.).sin() + (turn * 5.).sin());
    let bowl = move |turn: f32, t: f32, out: f32| {
        let a = t * PI * 0.5 * open;
        let r = a.sin() * (1. + wave(turn)) + out * a.sin();
        vec3(
            r * turn.cos(),
            0.75 * (1. - a.cos()) + 0.25 - out * a.cos() + 0.5 * wave(turn) * t,
            r * turn.sin(),
        )
    };
    let mut shape = Shape::sheet(Stuff::Cap, 40, 14, |u, v| bowl(u.fract() * TAU, v, 0.));
    shape.add(
        &Shape::sheet(Stuff::Stem, 40, 14, |u, v| bowl(-u.fract() * TAU, v, 0.07)),
        Mat4::IDENTITY,
    );
    shape.add(
        &Shape::sheet(Stuff::Stem, 40, 2, |u, v| {
            bowl(-u.fract() * TAU, 1., 0.07 * v)
        }),
        Mat4::IDENTITY,
    );
    shape.add(
        &Shape::lathe(Stuff::Stem, 12, 5, |v| (0.16, v * 0.5 - 0.3), |p, _, _| p),
        Mat4::IDENTITY,
    );
    let lean = Quat::from_rotation_x(0.5 * c(2)) * Quat::from_rotation_z(0.5 * c(3));
    let mut shape = shape.moved(|p| lean * p);
    shape.round();
    shape
}

fn ball(old: f32, seed: u64) -> Shape {
    let k = seed as f32 * 2.3;
    let own = 17. * chance(seed, 80);
    let broad = 0.92 + 0.16 * chance(seed, 81);
    let tall = 0.78 + 0.24 * chance(seed, 82);
    let lean = chance(seed, 83) - 0.5;
    let mut shape = Shape::lathe(
        Stuff::Cap,
        40,
        34,
        |v| {
            // Told from the top down, as skins are.
            let a = v * PI;
            let waist = 1. - 0.42 * smoothstep(0.55, 0.95, v);
            (a.sin().powf(0.85) * waist, 0.15 + 1.05 * a.cos() + 0.65)
        },
        |p, u, v| {
            let spines = 1.
                + 0.035 * (noise(u * 60., v * 40. + k) - 0.3) * (1. - old * 0.7)
                + 0.05 * (fractal(u * 4. + k, v * 4., 2) - 0.5);
            // The pore old ones open.
            let pore = -0.35 * old * (-(v / 0.05).powi(2)).exp();
            // None is a ball: each is pressed and dented its own way.
            let lump = |k: f32| noise(p.x * 1.3 + own + k, p.z * 1.3 + p.y * 1.1 + k * 3.) - 0.5;
            let wide = spines * (1. + 0.34 * lump(0.));
            vec3(
                p.x * wide * broad + 0.16 * lean * p.y,
                p.y * tall + pore + 0.22 * lump(40.) * (1. - v),
                -p.z * wide / broad,
            )
        },
    );
    shape.round();
    shape
}

fn comb(kind: &Kind, old: f32, seed: u64) -> Shape {
    let c = |k: u64| chance(seed, k) - 0.5;
    let long = kind.long * 0.9;
    let tall = mix(1.5, 2.1, old);
    let pits = move |u: f32, v: f32| {
        // Pits as they come, walled off from each other: how much nearer this is to the middle
        // of one than of any other.
        let (x, y) = (u * 9., v * 7.);
        let (mut first, mut second) = (9_f32, 9_f32);
        for j in -1..=1 {
            for i in -1..=1 {
                let (cx, cy) = (x.floor() + i as f32, y.floor() + j as f32);
                let own = seed * 1000 + (cx as i64).rem_euclid(9) as u64 * 40 + (cy + 1.) as u64;
                let to = (
                    cx + 0.15 + 0.7 * chance(own, 1) - x,
                    cy + 0.15 + 0.7 * chance(own, 2) - y,
                );
                let d = to.0.hypot(to.1 * 0.7);
                (first, second) = if d < first {
                    (d, first)
                } else {
                    (first, second.min(d))
                };
            }
        }
        smoothstep(0.05, 0.30, second - first)
    };
    let mut shape = Shape::lathe(
        Stuff::Cap,
        66,
        54,
        |v| {
            let a = v * PI;
            (
                0.70 * (a.sin() + 0.18 * (2. * a).sin().abs()).powf(0.75),
                long + tall * (0.5 + 0.5 * a.cos()),
            )
        },
        |p, u, v| {
            let deep = 1. - 0.30 * pits(u.fract(), v) * (v * PI).sin().sqrt();
            vec3(p.x * deep, p.y, -p.z * deep)
        },
    );
    shape.add(
        &Shape::lathe(
            Stuff::Stem,
            24,
            12,
            |v| {
                (
                    kind.thick * (1.15 - 0.35 * (v * PI).sin()),
                    v * (long + 0.35) - 0.2,
                )
            },
            |p, u, v| p * vec3(1., 0., 1.) * (1. + 0.16 * noise(u * 14., v * 5.)) + Vec3::Y * p.y,
        ),
        Mat4::IDENTITY,
    );
    let bend = c(3) * 0.35;
    let lean = Quat::from_rotation_z(-bend * 0.8);
    let mut shape = shape.moved(|p| bent(p, bend, long, lean));
    shape.round();
    shape
}
