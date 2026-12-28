//! An elk that now and then crosses the stream, far off.
use super::{
    smoothstep,
    snow::{inland, shaders, Terrain},
    stream::WATER,
    EYE, MOON,
};
use crate::geometry::{sheet, Blend, Chunk, Drawing, Look, MovingGeometry, Texture, View};
use macroquad::prelude::*;
use miniquad::{VertexAttribute, VertexFormat};
use std::f32::consts::{PI, TAU};

/// Seconds from one visit to the next, and before the first.
const EVERY: f64 = 540.;
pub const FIRST: f64 = 90.;

/// Where its way begins and ends, out of sight behind trees.
const WAY: (f32, f32) = (-17.5, 7.);
/// Metres a second, and from one fall of a hoof to its next.
const PACE: f32 = 1.05;
const STRIDE: f32 = 1.36;
/// The share of a stride that a hoof stands.
const STANDING: f32 = 0.64;
/// Seconds it takes to come to a stop, stands at the water, and takes to walk on.
const STOP: (f32, f32, f32) = (1.8, 9., 2.2);

/// Metres between the points at which its way and the snow beside it are known.
const STEP: f32 = 0.15;
/// How often in each step its legs are tried, and how many tries before and after count as near.
const FINER: usize = 6;
const SOON: usize = 14;
/// How far its shadow may reach, across the view and toward the eye.
const CAST: (usize, usize) = (47, 31);

/// Between two sheets of mist, either of which would cut it in half.
fn track(x: f32) -> f32 {
    -17.5 + 0.6 * (x * 0.24 + 0.1).sin()
}

/// Which of its visits it is on, and for how many seconds.
fn visit(seconds: f64) -> Option<(u64, f32)> {
    let since = seconds - FIRST;
    (since >= 0.).then_some(((since / EVERY) as u64, (since % EVERY) as f32))
}

/// The integral of `smoothstep(0., 1., x)`.
fn eased(x: f32) -> f32 {
    let u = x.clamp(0., 1.);
    u * u * u * (1. - 0.5 * u) + (x - 1.).max(0.)
}

/// How far it has walked, and how briskly it walks, up to one, if it stops after some metres.
fn walked(seconds: f32, stop: f32) -> (f32, f32) {
    let (slowing, standing, going) = STOP;
    let halt = stop / PACE - slowing / 2.;
    let on = halt + slowing + standing;
    let far = seconds - slowing * eased((seconds - halt) / slowing)
        + going * eased((seconds - on) / going);
    let brisk =
        1. - smoothstep(halt, halt + slowing, seconds) + smoothstep(on, on + going, seconds);
    (PACE * far, brisk)
}

/// Snow it can stand on, known at the corners of a grid.
struct Snow {
    from: Vec2,
    columns: usize,
    rows: usize,
    levels: Vec<f32>,
}
impl Snow {
    fn new(terrain: &Terrain) -> Self {
        let from = vec2(WAY.0 - 5., -19.5);
        let columns = ((WAY.1 + 5. - from.x) / STEP) as usize;
        let rows = (7. / STEP) as usize;
        let levels = (0..rows * columns)
            .map(|i| {
                let p = from + STEP * vec2((i % columns) as f32, (i / columns) as f32);
                let ashore = smoothstep(-0.2, 0.15, inland(p));
                WATER + (terrain.height(p.x, p.y) - WATER) * ashore
            })
            .collect();
        Self {
            from,
            columns,
            rows,
            levels,
        }
    }
    fn corner(&self, column: usize, row: usize) -> Vec3 {
        let (column, row) = (column.min(self.columns - 1), row.min(self.rows - 1));
        let p = self.from + STEP * vec2(column as f32, row as f32);
        vec3(p.x, self.levels[row * self.columns + column], p.y)
    }
    /// Where a hoof comes to rest: in the snow, breaking down the lip of the bank, or a little way
    /// under the water, which hides that the bed is deeper.
    fn footing(&self, p: Vec2) -> f32 {
        let at = ((p - self.from) / STEP).max(Vec2::ZERO);
        let (column, row) = (at.x as usize, at.y as usize);
        let level = |i, j| self.corner(column + i, row + j).y;
        let (across, along) = (at.x.fract(), at.y.fract());
        let far = level(0, 0) + (level(1, 0) - level(0, 0)) * across;
        let near = level(0, 1) + (level(1, 1) - level(0, 1)) * across;
        let trodden = far + (near - far) * along - 0.07;
        let wading = WATER - 0.22;
        wading + (trodden - wading) * smoothstep(-0.1, 1.1, inland(p))
    }
}

/// The way as points a step apart, walked from either end.
struct Way {
    points: Vec<Vec2>,
    back: bool,
    /// How far along it the elk stops, its forelegs in the water.
    stop: f32,
    /// How far the trunk is let down, at each try along the way, for the leg that reaches farthest
    /// near there, so that it sinks and rises gently.
    let_down: Vec<f32>,
}
impl Way {
    fn new(snow: &Snow, back: bool) -> Self {
        let mut points = vec![vec2(WAY.0, track(WAY.0))];
        while let Some(last) = points.last().filter(|p| p.x < WAY.1) {
            let on = vec2(0.01, track(last.x + 0.01) - track(last.x)).normalize();
            points.push(*last + on * STEP);
        }
        if back {
            points.reverse();
        }
        let wet = |p: &Vec2| inland(*p) < -0.25;
        let stop = points.iter().position(wet).unwrap() as f32 * STEP - FORE.x;
        let mut way = Self {
            points,
            back,
            stop,
            let_down: vec![],
        };
        let lacking: Vec<f32> = (0..way.points.len() * FINER)
            .map(|i| way.lacking(snow, i as f32 * STEP / FINER as f32))
            .collect();
        let around = |list: &[f32], i: usize| {
            list[i.saturating_sub(SOON)..(i + SOON + 1).min(list.len())].to_vec()
        };
        let most: Vec<f32> = (0..lacking.len())
            .map(|i| around(&lacking, i).into_iter().fold(0., f32::max))
            .collect();
        way.let_down = (0..most.len())
            .map(|i| around(&most, i))
            .map(|near| near.iter().sum::<f32>() / near.len() as f32)
            .collect();
        way
    }
    /// How much too high the trunk would be for its legs, whether it walks or stands.
    fn lacking(&self, snow: &Snow, far: f32) -> f32 {
        [0., 1.].into_iter().fold(0., |most, brisk| {
            let mut trunk = Trunk::new(snow, self, far, brisk);
            let level = trunk.middle.y;
            for _ in 0..3 {
                let legs = LEGS.map(|leg| Leg::new(snow, self, &trunk, far, brisk, leg));
                trunk.middle.y -= legs.iter().map(Leg::overreach).fold(0., f32::max);
            }
            f32::max(most, level - trunk.middle.y)
        })
    }
    /// Where along the way a hoof is, less its root's place on the trunk, and how high it is lifted.
    fn hoof(&self, far: f32, turn: f32) -> (f32, f32) {
        // It stops with its forelegs side by side and its hind legs a little apart.
        let first = self.stop - 0.07 * STRIDE;
        let (stands, lifted) = hoof(far - first, turn);
        (first + stands, lifted)
    }
    fn let_down(&self, far: f32) -> f32 {
        let at = (far / STEP * FINER as f32).max(0.);
        let i = (at as usize).min(self.let_down.len() - 2);
        let [a, b] = [self.let_down[i], self.let_down[i + 1]];
        a + (b - a) * (at - i as f32).min(1.)
    }
    fn length(&self) -> f32 {
        (self.points.len() - 1) as f32 * STEP
    }
    /// Where it is and which way it leads, beyond its ends too.
    fn at(&self, far: f32) -> (Vec2, Vec2) {
        let i = ((far / STEP).max(0.) as usize).min(self.points.len() - 2);
        let [a, b] = [self.points[i], self.points[i + 1]];
        (a + (b - a) * (far / STEP - i as f32), (b - a).normalize())
    }
}

/// The roots of the legs: ahead of the middle, up, and to the side.
const FORE: Vec3 = vec3(0.56, 1.02, 0.13);
const HIND: Vec3 = vec3(-0.66, 1.20, 0.14);
/// Root, side and share of a stride ahead. Each hind hoof falls a quarter stride before the fore
/// hoof of its side, as elk walk.
const LEGS: [(Vec3, f32, f32); 4] = [
    (HIND, 1., 0.),
    (FORE, 1., 0.75),
    (HIND, -1., 0.5),
    (FORE, -1., 0.25),
];

/// The bones above and below the bend of a foreleg and of a hind leg, and from hock to ankle.
const FORELEG: (f32, f32) = (0.51, 0.51);
const HIND_LEG: (f32, f32) = (0.42, 0.44);
const CANNON: f32 = 0.43;

/// Where along the way a hoof is, how high it is lifted, up to one.
fn hoof(far: f32, turn: f32) -> (f32, f32) {
    let strides = far / STRIDE + turn;
    let (whole, part) = (strides.floor(), strides.rem_euclid(1.));
    let stand = (whole - turn + STANDING / 2.) * STRIDE;
    let swing = ((part - STANDING) / (1. - STANDING)).max(0.);
    (
        stand + STRIDE * smoothstep(0., 1., swing),
        (swing * PI).sin(),
    )
}

/// The joint between two bones that reach from one point to another, bent toward some side.
fn joint(from: Vec3, to: Vec3, bones: (f32, f32), toward: Vec3) -> Vec3 {
    let reach = to - from;
    let length = reach.length().clamp(0.05, (bones.0 + bones.1) * 0.999);
    let along = (bones.0 * bones.0 - bones.1 * bones.1 + length * length) / (2. * length);
    let out = (bones.0 * bones.0 - along * along).max(0.).sqrt();
    let on = reach.normalize();
    from + on * along + (toward - on * toward.dot(on)).normalize() * out
}

const COAT: Vec3 = vec3(0.105, 0.115, 0.125);
const MANE: Vec3 = vec3(0.050, 0.056, 0.064);
const SHANK: Vec3 = vec3(0.045, 0.051, 0.060);
const RUMP: Vec3 = vec3(0.30, 0.32, 0.34);
const ANTLER: Vec3 = vec3(0.17, 0.18, 0.18);

const FLOATS: usize = 9;

/// Its skin, and the thick of its body as bones that cast its shadow.
#[derive(Default)]
struct Body {
    skin: Chunk,
    bones: Vec<(Vec3, Vec3, f32)>,
}
/// One ring of a limb: its middle, half its height, half its width, its color.
type Ring = (Vec3, f32, f32, Vec3);

impl Body {
    /// Skin drawn over rings, flat ones standing upright.
    fn limb(&mut self, rings: &[Ring], sides: usize, up: Vec3) {
        let mut vertices = vec![];
        for (i, &(middle, high, wide, tint)) in rings.iter().enumerate() {
            let before = rings[i.saturating_sub(1)];
            let after = rings[(i + 1).min(rings.len() - 1)];
            let on = (after.0 - before.0).normalize();
            let aside = on.cross(up).normalize();
            let up = aside.cross(on);
            // Skin leans the way the limb narrows.
            let narrows = (before.1 - after.1) / (after.0 - before.0).length();
            for side in 0..=sides {
                let round = Vec2::from_angle(side as f32 / sides as f32 * TAU);
                let point = middle + aside * round.x * wide + up * round.y * high;
                let normal = aside * round.x / wide.max(0.004) + up * round.y / high.max(0.004);
                let normal = (normal.normalize() + on * narrows).normalize();
                let mut vertex = [0.; FLOATS];
                vertex[..3].copy_from_slice(&point.to_array());
                vertex[3..6].copy_from_slice(&normal.to_array());
                vertex[6..].copy_from_slice(&tint.to_array());
                vertices.push(vertex);
            }
        }
        let mut chunks = vec![std::mem::take(&mut self.skin)];
        sheet(&mut chunks, &vertices, sides + 1);
        self.skin = chunks.pop().unwrap();
        for pair in rings.windows(2) {
            let thick = (pair[0].1 + pair[0].2 + pair[1].1 + pair[1].2) / 4.;
            if thick > 0.02 {
                self.bones.push((pair[0].0, pair[1].0, thick));
            }
        }
    }
}

/// Where its trunk is and how it is turned.
struct Trunk {
    middle: Vec3,
    on: Vec3,
    up: Vec3,
    aside: Vec3,
}
impl Trunk {
    fn new(snow: &Snow, way: &Way, far: f32, brisk: f32) -> Self {
        // Its legs give where the ground is rough.
        let level = |ahead: f32| {
            let footing = |i: i32| {
                let p = way.at(far + ahead + i as f32 * 0.16).0;
                snow.footing(p)
            };
            (-4..=4).map(footing).sum::<f32>() / 9.
        };
        let (hind, fore) = (level(HIND.x), level(FORE.x));
        let ahead = (way.at(far + 0.6).0 - way.at(far - 0.6).0).normalize();
        let rise = 0.55 * (fore - hind) / (FORE.x - HIND.x);
        let on = vec3(ahead.x, rise, ahead.y).normalize();
        let aside = on.cross(Vec3::Y).normalize();
        let strides = far / STRIDE * TAU;
        let bob = 0.018 * brisk * (2. * strides + 0.6).sin();
        let sway = 0.022 * brisk * strides.sin();
        let p = way.at(far).0;
        Self {
            middle: vec3(p.x, (hind + fore) / 2. + bob, p.y) + aside * sway,
            on,
            up: aside.cross(on),
            aside,
        }
    }
    /// The spot some way ahead of its middle, up from the ground, and to its right.
    fn place(&self, p: Vec3) -> Vec3 {
        self.middle + self.on * p.x + self.up * p.y + self.aside * p.z
    }
    /// The way something points, pitched up from the way the trunk does and turned to the right.
    fn facing(&self, pitch: f32, turn: f32) -> Vec3 {
        let level = self.on * turn.cos() + self.aside * turn.sin();
        level * pitch.cos() + self.up * pitch.sin()
    }
}

/// The joints of a leg from the trunk down.
struct Leg {
    hip: Vec3,
    /// The knee of a foreleg, the stifle of a hind one.
    bend: Vec3,
    /// In a hind leg.
    hock: Option<Vec3>,
    ankle: Vec3,
    sole: Vec3,
}
impl Leg {
    fn new(
        snow: &Snow,
        way: &Way,
        trunk: &Trunk,
        far: f32,
        brisk: f32,
        leg: (Vec3, f32, f32),
    ) -> Self {
        let (root, side, turn) = leg;
        let (on, up) = (trunk.on, trunk.up);
        let (stands, lifted) = way.hoof(far, turn);
        let lifted = lifted * brisk;
        let (p, ahead) = way.at(stands + root.x);
        let p = p + ahead.perp() * side * (root.z - 0.02);
        let sole = vec3(p.x, snow.footing(p) + 0.17 * lifted, p.y);
        let hip = trunk.place(vec3(root.x, root.y, root.z * side));
        // The pastern slopes forward to the hoof, and folds back as it is lifted.
        let ankle = sole + up * 0.11 + on * (0.12 * lifted - 0.05);
        if root.x > 0. {
            let bend = joint(hip, ankle, FORELEG, on * (0.2 + lifted));
            return Self {
                hip,
                bend,
                hock: None,
                ankle,
                sole,
            };
        }
        let behind = (hip - sole).dot(on);
        let back = (0.13 - 0.5 * behind + 0.12 * lifted).clamp(-0.16, 0.34);
        let hock = ankle + up * (CANNON * CANNON - back * back).sqrt() - on * back;
        Self {
            hip,
            bend: joint(hip, hock, HIND_LEG, on),
            hock: Some(hock),
            ankle,
            sole,
        }
    }
    /// How much too far off the ground is for its bones.
    fn overreach(&self) -> f32 {
        let (bones, end) = match self.hock {
            None => (FORELEG, self.ankle),
            Some(hock) => (HIND_LEG, hock),
        };
        self.hip.distance(end) - 0.99 * (bones.0 + bones.1)
    }
    fn rings(&self, trunk: &Trunk) -> Vec<Ring> {
        let Self {
            hip,
            bend,
            ankle,
            sole,
            ..
        } = *self;
        let (up, on) = (trunk.up, trunk.on);
        let mut rings = match self.hock {
            None => vec![
                (hip + on * 0.08 + up * 0.32, 0.10, 0.06, COAT),
                (hip, 0.145, 0.085, COAT),
                (hip.lerp(bend, 0.6), 0.075, 0.055, SHANK),
                (bend, 0.058, 0.048, SHANK),
                (bend.lerp(ankle, 0.3), 0.038, 0.034, SHANK),
            ],
            Some(hock) => vec![
                (hip - on * 0.06 + up * 0.14, 0.16, 0.08, COAT),
                (hip.lerp(bend, 0.4), 0.19, 0.11, COAT),
                (bend, 0.13, 0.085, COAT),
                (bend.lerp(hock, 0.6), 0.075, 0.05, SHANK),
                (hock, 0.058, 0.045, SHANK),
                (hock.lerp(ankle, 0.3), 0.040, 0.036, SHANK),
            ],
        };
        rings.extend([
            (ankle, 0.043, 0.037, SHANK),
            (sole + up * 0.03, 0.05, 0.045, SHANK),
            (sole, 0.055, 0.05, SHANK),
        ]);
        rings
    }
}

fn stand(snow: &Snow, way: &Way, far: f32, brisk: f32) -> (Trunk, [Leg; 4]) {
    let mut trunk = Trunk::new(snow, way, far, brisk);
    trunk.middle.y -= way.let_down(far);
    let legs = LEGS.map(|leg| Leg::new(snow, way, &trunk, far, brisk, leg));
    (trunk, legs)
}

/// Where its neck begins, and how long that is.
const THROAT: Vec3 = vec3(0.62, 1.31, 0.);
const NECK: f32 = 1.02;
/// How far its muzzle is from its poll.
const FACE: f32 = 0.52;

/// How it carries its head: the pitch of its neck and of its face, and how far it looks aside.
struct Carriage {
    neck: f32,
    face: f32,
    aside: f32,
}
impl Carriage {
    fn new(way: &Way, trunk: &Trunk, seconds: f32) -> Self {
        let (far, brisk) = walked(seconds, way.stop);
        let (slowing, standing, _) = STOP;
        let since = seconds - way.stop / PACE - slowing / 2.;
        let between = |from: f32, to: f32| {
            smoothstep(from, from + 1.7, since) * (1. - smoothstep(to - 1.5, to, since))
        };
        let drinks = between(0.2, standing * 0.58);
        let looks = between(standing * 0.55, standing + 0.8);
        let nod = (far / STRIDE * 2. * TAU).sin() * brisk;
        // Whoever watches is to the right of it on its way out.
        let aside = if way.back { -looks } else { looks };
        let mut head = Self {
            neck: 0.72 + 0.045 * nod + 0.25 * looks,
            face: -0.42 + 0.03 * nod - 0.75 * drinks + 0.22 * looks,
            aside,
        };
        let sip = 0.015 * (since * 5.).sin();
        let (mut low, mut high) = (-1.5, head.neck);
        for _ in 0..12 {
            let neck = (low + high) / 2.;
            if (Self { neck, ..head }).muzzle(trunk).y > WATER + sip {
                high = neck;
            } else {
                low = neck;
            }
        }
        head.neck += (high - head.neck) * drinks;
        head
    }
    fn poll(&self, trunk: &Trunk) -> Vec3 {
        trunk.place(THROAT) + trunk.facing(self.neck, 0.35 * self.aside) * NECK
    }
    fn muzzle(&self, trunk: &Trunk) -> Vec3 {
        self.poll(trunk) + trunk.facing(self.face, self.aside) * FACE
    }
}

/// The elk some seconds into its visit.
fn pose(snow: &Snow, way: &Way, seconds: f32) -> Body {
    let (far, brisk) = walked(seconds, way.stop);
    let (trunk, legs) = stand(snow, way, far, brisk);
    let (on, up) = (trunk.on, trunk.up);
    let place = |p: Vec3| trunk.place(p);
    let mut body = Body::default();
    let barrel = [
        (-1.05, 1.24, 0.03, 0.03, RUMP),
        (-1.00, 1.24, 0.17, 0.13, RUMP),
        (-0.86, 1.26, 0.25, 0.21, RUMP),
        (-0.70, 1.27, 0.29, 0.25, COAT),
        (-0.40, 1.25, 0.29, 0.27, COAT),
        (0.00, 1.22, 0.31, 0.30, COAT),
        (0.34, 1.23, 0.34, 0.29, COAT),
        (0.60, 1.27, 0.34, 0.24, COAT),
        (0.80, 1.29, 0.27, 0.17, MANE),
        (0.94, 1.29, 0.12, 0.08, MANE),
    ];
    body.limb(
        &barrel.map(|(x, y, high, wide, tint)| (place(vec3(x, y, 0.)), high, wide, tint)),
        12,
        up,
    );

    let head = Carriage::new(way, &trunk, seconds);
    let (throat, poll) = (place(THROAT), head.poll(&trunk));
    let bend = throat.lerp(poll, 0.5) + (on * 0.10 - up * 0.05) * head.neck.cos();
    let neck = [
        (0., 0.31, 0.19, MANE),
        (0.25, 0.27, 0.16, MANE),
        (0.5, 0.225, 0.13, MANE),
        (0.75, 0.17, 0.11, MANE),
        (1., 0.115, 0.09, MANE),
    ];
    body.limb(
        &neck.map(|(t, high, wide, tint)| {
            let point = throat.lerp(bend, t).lerp(bend.lerp(poll, t), t);
            (point, high, wide, tint)
        }),
        10,
        trunk.facing(head.neck + PI / 2., 0.35 * head.aside),
    );

    let face = trunk.facing(head.face, head.aside);
    let crown = trunk.facing(head.face + PI / 2., head.aside);
    let beside = face.cross(crown);
    let skull = |p: Vec3| poll + face * p.x + crown * p.y + beside * p.z;
    let profile = [
        (-0.10, 0.02, 0.03, 0.03),
        (-0.05, 0.02, 0.11, 0.085),
        (0.10, 0.01, 0.125, 0.095),
        (0.24, -0.01, 0.10, 0.075),
        (0.40, -0.03, 0.07, 0.055),
        (0.51, -0.04, 0.06, 0.05),
        (0.55, -0.04, 0.02, 0.02),
    ];
    body.limb(
        &profile.map(|(x, y, high, wide)| (skull(vec3(x, y, 0.)), high, wide, MANE)),
        8,
        crown,
    );
    for side in [1., -1.] {
        let mirrored = |p: Vec3| skull(vec3(p.x, p.y, p.z * side));
        let ear = [
            (vec3(-0.03, 0.08, 0.07), 0.03),
            (vec3(-0.08, 0.13, 0.17), 0.055),
            (vec3(-0.13, 0.17, 0.27), 0.008),
        ];
        body.limb(
            &ear.map(|(p, wide)| (mirrored(p), wide, 0.02, MANE)),
            5,
            crown,
        );
        let beam = [
            vec3(0.02, 0.09, 0.05),
            vec3(-0.06, 0.26, 0.15),
            vec3(-0.20, 0.50, 0.29),
            vec3(-0.40, 0.72, 0.38),
            vec3(-0.62, 0.90, 0.40),
            vec3(-0.80, 1.10, 0.34),
        ];
        let mut thick = 0.042;
        body.limb(
            &beam.map(|p| {
                thick -= 0.005;
                (mirrored(p), thick, thick, ANTLER)
            }),
            5,
            crown,
        );
        let tines = [
            (0, vec3(0.20, 0.10, 0.04), vec3(0.34, 0.27, 0.05)),
            (1, vec3(0.18, 0.08, 0.06), vec3(0.32, 0.28, 0.10)),
            (2, vec3(0.13, 0.14, 0.06), vec3(0.18, 0.34, 0.08)),
            (3, vec3(0.06, 0.18, 0.03), vec3(0.08, 0.40, 0.02)),
            (4, vec3(-0.12, 0.05, 0.02), vec3(-0.27, 0.12, 0.00)),
        ];
        for (from, bend, tip) in tines {
            let root = beam[from];
            let rings = [(root, 0.024), (root + bend, 0.019), (root + tip, 0.006)];
            body.limb(
                &rings.map(|(p, thick)| (mirrored(p), thick, thick, ANTLER)),
                4,
                beside,
            );
        }
    }

    for leg in legs {
        body.limb(&leg.rings(&trunk), 7, on);
    }
    let tail = [
        (vec3(-0.96, 1.40, 0.), 0.04),
        (vec3(-1.04, 1.32, 0.), 0.045),
        (vec3(-1.05, 1.20, 0.), 0.01),
    ];
    body.limb(
        &tail.map(|(p, thick)| (place(p), thick, thick, RUMP)),
        5,
        on,
    );
    body
}

pub struct Elk {
    snow: Snow,
    /// It goes one way on one visit and comes back on the next.
    ways: [Way; 2],
    skin: MovingGeometry,
    cast: MovingGeometry,
    /// When its hooves were last followed.
    followed: f64,
}

/// Where a hoof falls, and whether into the stream.
pub struct Hoof {
    pub at: Vec2,
    pub wet: bool,
}

impl Elk {
    pub fn new(terrain: &Terrain, shadow: &Drawing) -> Self {
        let snow = Snow::new(terrain);
        let ways = [false, true].map(|back| Way::new(&snow, back));
        let place = VertexAttribute::new("position", VertexFormat::Float3);
        let upload = |sources: [&str; 2], own: &[VertexAttribute], blend, chunk| {
            let [vertex, fragment] = shaders("", sources[0], sources[1]);
            MovingGeometry::upload(
                &Look {
                    vertex: &vertex,
                    fragment: &fragment,
                    attributes: &[std::slice::from_ref(&place), own].concat(),
                    textures: &[("Shadow", Texture::Drawn(shadow))],
                    blend,
                },
                chunk,
            )
        };
        let body = pose(&snow, &ways[0], 0.);
        let mut ground = vec![];
        sheet(&mut ground, &shade(&snow, &body, Vec2::ZERO), CAST.0);
        let skin = upload(
            [include_str!("fur.vert"), include_str!("fur.frag")],
            &[
                VertexAttribute::new("normal", VertexFormat::Float3),
                VertexAttribute::new("tint", VertexFormat::Float3),
            ],
            Blend::Opaque,
            body.skin,
        );
        let cast = upload(
            [include_str!("cast.vert"), include_str!("cast.frag")],
            &[VertexAttribute::new("shade", VertexFormat::Float1)],
            Blend::Over,
            ground.pop().unwrap(),
        );
        Self {
            snow,
            ways,
            skin,
            cast,
            followed: 0.,
        }
    }

    /// The hooves that have fallen since it was last asked, if that was just before.
    pub fn hooves(&mut self, seconds: f64) -> Vec<Hoof> {
        let before = std::mem::replace(&mut self.followed, seconds);
        if seconds - before > 1. {
            return vec![];
        }
        let (Some((visit, into)), Some((same, from))) = (visit(seconds), visit(before)) else {
            return vec![];
        };
        if visit != same {
            return vec![];
        }
        fallen(&self.ways[visit as usize % 2], from, into)
    }

    pub fn draw(&self, seconds: f64, view: &View) {
        let Some((visit, into)) = visit(seconds) else {
            return;
        };
        let way = &self.ways[visit as usize % 2];
        let (far, _) = walked(into, way.stop);
        if far > way.length() {
            return;
        }
        let body = pose(&self.snow, way, into);
        let ground = shade(&self.snow, &body, way.at(far).0);
        self.cast.draw(ground.as_flattened(), view);
        self.skin.draw(&body.skin.vertices, view);
    }
}

/// The hooves that fall between two moments of a visit.
fn fallen(way: &Way, from: f32, into: f32) -> Vec<Hoof> {
    let [before, now] = [from, into].map(|seconds| walked(seconds, way.stop).0);
    let falls = |&(root, _, turn): &(Vec3, f32, f32)| {
        let (stands, lifted) = way.hoof(now, turn);
        (lifted == 0. && way.hoof(before, turn).1 > 0.).then(|| {
            let at = way.at(stands + root.x).0;
            let wet = inland(at) < 0.;
            Hoof { at, wet }
        })
    };
    if now > way.length() {
        return vec![];
    }
    LEGS.iter().filter_map(falls).collect()
}

/// The snow about it, and how much of the moon it takes from each spot.
fn shade(snow: &Snow, body: &Body, at: Vec2) -> Vec<[f32; 4]> {
    let first = (at - vec2(0.45 + CAST.0 as f32 * STEP / 2., 0.6) - snow.from) / STEP;
    let first = first.max(Vec2::ZERO).as_uvec2();
    // As the moon sees them, so that near is a distance across its light.
    let (right, up) = MOON.any_orthonormal_pair();
    let seen = |p: Vec3| vec2(p.dot(right), p.dot(up));
    let bones: Vec<_> = body
        .bones
        .iter()
        .map(|&(from, to, thick)| {
            let (from, to, soft) = (seen(from), seen(to), Vec2::splat(thick + 0.12));
            let bounds = (from.min(to) - soft, from.max(to) + soft);
            (bounds, from, to - from, thick)
        })
        .collect();
    let mut vertices = vec![];
    for row in 0..CAST.1 {
        for column in 0..CAST.0 {
            let spot = snow.corner(first.x as usize + column, first.y as usize + row);
            let at = seen(spot);
            let light: f32 = bones
                .iter()
                .filter(|((low, high), ..)| at.cmpge(*low).all() && at.cmple(*high).all())
                .map(|&(_, from, reach, thick)| {
                    let away = at - from;
                    let t = away.dot(reach) / reach.length_squared().max(1e-6);
                    let distance = (away - reach * t.clamp(0., 1.)).length();
                    smoothstep(thick * 0.5, thick + 0.12, distance)
                })
                .product();
            let shade = if spot.y > WATER + 0.02 { 0.8 } else { 0.5 };
            // Its antlers may cast farther than the grid reaches.
            let shade = shade * ((CAST.1 - 1 - row) as f32 / 4.).min(1.);
            // Lifted toward the eye, clear of the coarser snow that is drawn.
            let p = spot + (EYE - spot).normalize() * 0.35;
            vertices.push([p.x, p.y, p.z, shade * (1. - light)]);
        }
    }
    vertices
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pieces::forest::{air, snow, trees};

    fn snow() -> Snow {
        let (trees, stones) = (trees(), snow::stones());
        Snow::new(&Terrain::new(&trees, &stones))
    }
    fn ways(snow: &Snow) -> [Way; 2] {
        [false, true].map(|back| Way::new(snow, back))
    }
    /// The seconds a sixtieth apart that a visit takes.
    fn visit_along(way: &Way) -> Vec<f32> {
        (0..60 * 60)
            .map(|i| i as f32 / 60.)
            .take_while(|&seconds| walked(seconds, way.stop).0 <= way.length())
            .collect()
    }

    #[test]
    fn it_is_rare_and_comes_back_the_other_way() {
        let ways = ways(&snow());
        for way in &ways {
            let there = *visit_along(way).last().unwrap() as f64;
            assert!((25. ..0.08 * EVERY).contains(&there), "{there} s");
        }
        assert_eq!(visit(FIRST - 1e-14 * FIRST), None);
        assert_eq!(visit(FIRST), Some((0, 0.)));
        assert_eq!(visit(FIRST + EVERY - 1.), Some((0, EVERY as f32 - 1.)));
        assert_eq!(visit(FIRST + EVERY + 2.), Some((1, 2.)));
        let [out, back] = &ways;
        assert!(out.points[0].distance(*back.points.last().unwrap()) < 1e-3);
    }

    #[test]
    fn each_side_steps_hind_then_fore_and_two_hooves_or_more_stand() {
        for side in [1., -1.] {
            let turn = |ahead: f32| {
                let its = |leg: &&(Vec3, f32, f32)| leg.1 == side && leg.0.x * ahead > 0.;
                LEGS.iter().find(its).unwrap().2
            };
            assert_eq!((turn(-1.) - turn(1.)).rem_euclid(1.), 0.25);
        }
        for i in 0..400 {
            let far = i as f32 * 0.01;
            let stands = LEGS.iter().filter(|leg| hoof(far, leg.2).1 == 0.).count();
            assert!(stands >= 2, "{stands} at {far}");
        }
    }

    #[test]
    fn hooves_stay_where_they_stand_and_legs_keep_their_length() {
        let snow = snow();
        for way in ways(&snow) {
            let mut last: Option<[Vec3; 4]> = None;
            let mut stood = [false; 4];
            for seconds in visit_along(&way) {
                let (far, brisk) = walked(seconds, way.stop);
                let (_, legs) = stand(&snow, &way, far, brisk);
                let mut i = 0;
                let soles = legs.map(|leg| {
                    let stands = way.hoof(far, LEGS[i].2).1 == 0.;
                    let slid = last.map_or(0., |last| last[i].distance(leg.sole));
                    assert!(!(stands && stood[i]) || slid < 1e-3, "{seconds}: {slid}");
                    stood[i] = stands;
                    assert!(leg.overreach() < 0.009, "{} {seconds}", way.back);
                    i += 1;
                    leg.sole
                });
                last = Some(soles);
            }
        }
    }

    #[test]
    fn it_carries_itself_smoothly() {
        let snow = snow();
        for way in ways(&snow) {
            let heights: Vec<[f32; 2]> = visit_along(&way)
                .into_iter()
                .map(|seconds| {
                    let (far, brisk) = walked(seconds, way.stop);
                    let trunk = stand(&snow, &way, far, brisk).0;
                    let muzzle = Carriage::new(&way, &trunk, seconds).muzzle(&trunk);
                    [trunk.middle.y, muzzle.y]
                })
                .collect();
            for (i, pair) in heights.windows(2).enumerate() {
                let speed = [0, 1].map(|k| (pair[1][k] - pair[0][k]).abs() * 60.);
                let when = i as f32 / 60.;
                assert!(speed[0] < 1., "{} {when}: trunk {} m/s", way.back, speed[0]);
                assert!(speed[1] < 2., "{} {when}: head {} m/s", way.back, speed[1]);
            }
        }
    }

    #[test]
    fn it_stands_with_its_forelegs_in_the_stream_and_drinks_there() {
        let snow = snow();
        for way in ways(&snow) {
            let halted = way.stop / PACE + STOP.0 / 2.;
            let (far, brisk) = walked(halted + 0.1, way.stop);
            assert!(brisk < 1e-3 && (walked(halted + STOP.1 - 0.1, way.stop).0 - far).abs() < 1e-3);
            let (trunk, legs) = stand(&snow, &way, far, brisk);
            for leg in legs.iter().filter(|leg| leg.hock.is_none()) {
                assert!(leg.sole.y < WATER, "{} {}", way.back, leg.sole);
            }
            let [_, right, _, left] = legs.map(|leg| vec2(leg.sole.x, leg.sole.z));
            let apart = (right - left).dot(vec2(trunk.on.x, trunk.on.z)).abs();
            assert!(apart < 0.1, "{} forelegs {apart} apart", way.back);
            let lowest = (0..100)
                .map(|i| Carriage::new(&way, &trunk, halted + i as f32 * 0.1).muzzle(&trunk))
                .min_by(|a, b| a.y.total_cmp(&b.y))
                .unwrap();
            assert!((lowest.y - WATER).abs() < 0.05, "{} {lowest}", way.back);
            assert!(
                inland(vec2(lowest.x, lowest.z)) < -0.1,
                "{} {lowest}",
                way.back
            );
        }
    }

    #[test]
    fn every_hoof_is_heard_as_it_falls_in_snow_or_water() {
        let snow = snow();
        for way in ways(&snow) {
            let mut fell = vec![];
            for pair in visit_along(&way).windows(2) {
                let (far, brisk) = walked(pair[1], way.stop);
                let soles = stand(&snow, &way, far, brisk).1.map(|leg| leg.sole);
                for hoof in fallen(&way, pair[0], pair[1]) {
                    let near = soles
                        .iter()
                        .filter(|sole| sole.y - snow.footing(vec2(sole.x, sole.z)) < 1e-4)
                        .map(|sole| vec2(sole.x, sole.z).distance(hoof.at))
                        .fold(f32::MAX, f32::min);
                    assert!(near < 0.15, "a hoof heard {near} m from any that stands");
                    fell.push(hoof);
                }
            }
            let strides = way.length() / STRIDE;
            assert!(
                (fell.len() as f32 - 4. * strides).abs() < 5.,
                "{}",
                fell.len()
            );
            let wading = fell.iter().filter(|hoof| hoof.wet).count();
            assert!((6..40).contains(&wading), "{wading} of {}", fell.len());
        }
    }

    #[test]
    fn nothing_stands_in_its_way() {
        let (trees, stones) = (trees(), snow::stones());
        for p in Way::new(&snow(), false).points {
            for sheet in air::SHEETS {
                let away = (EYE.z - p.y - sheet).abs();
                assert!(away > air::BOW + 0.4, "mist {away} from {p}");
            }
            for tree in &trees {
                let room = if tree.height < 4. { tree.radius } else { 0.6 };
                let away = p.distance(vec2(tree.foot.x, tree.foot.z));
                assert!(away > room + 0.35, "tree {} {away} from {p}", tree.foot);
            }
            for stone in &stones {
                let away = p.distance(stone.at);
                assert!(away > stone.radius + 0.35, "stone {away} from {p}");
            }
        }
    }
}
