//! The lie of the land: the creek's course, its banks, and what has always stood there. The eye
//! looks along -z, so `away` is -z. All lengths are decimetres.
use super::shape::{Shape, Stuff};
use lull::noise::{fractal, mix, noise, smoothstep};
use macroquad::prelude::{vec3, Vec3};
use std::f32::consts::TAU;

pub const EYE: Vec3 = vec3(0., 5.9, 0.);
/// Where the middle of the creek is, by how far away.
const COURSE: [(f32, f32); 12] = [
    (-4., 7.2),
    (3., 4.6),
    (7., 2.7),
    (10., 0.9),
    (13., -0.7),
    (17., -1.3),
    (21., 0.3),
    (25., 2.3),
    (30., 3.2),
    (38., 2.6),
    (50., 5.5),
    (70., 9.),
];
/// Where it falls, over how long a run, and how far.
pub const FALLS: [(f32, f32, f32); 2] = [(14.4, 0.45, 0.62), (24.6, 0.5, 0.7)];
pub const SLOPE: f32 = 0.012;
/// How far away the water is drawn from and to.
pub const REACH: (f32, f32) = (3.5, 44.);

pub fn course(away: f32) -> f32 {
    let i = COURSE
        .iter()
        .rposition(|(a, _)| *a <= away)
        .unwrap_or(0)
        .clamp(1, COURSE.len() - 3);
    let [p, q, r, s] = [i - 1, i, i + 1, i + 2].map(|i| COURSE[i]);
    let t = ((away - q.0) / (r.0 - q.0)).clamp(0., 1.);
    let slope = |a: (f32, f32), b: (f32, f32)| (b.1 - a.1) / (b.0 - a.0) * (r.0 - q.0);
    let (m, n) = (slope(p, r), slope(q, s));
    let (t2, t3) = (t * t, t * t * t);
    (2. * t3 - 3. * t2 + 1.) * q.1
        + (t3 - 2. * t2 + t) * m
        + (3. * t2 - 2. * t3) * r.1
        + (t3 - t2) * n
}

/// Half as wide as the creek is.
pub fn breadth(away: f32) -> f32 {
    let narrows: f32 = FALLS
        .iter()
        .map(|(at, _, _)| 0.35 * (-((away - at) / 1.2).powi(2)).exp())
        .sum();
    1.38 + 0.30 * smoothstep(17., 9., away)
        + 0.5 * (noise(away * 0.31, 5.5) - 0.5)
        + 0.25 * (noise(away * 0.9, 1.5) - 0.5)
        - narrows
}

/// How far past each bank the water is told.
const MARGIN: f32 = 0.75;
pub fn half_width(away: f32) -> f32 {
    breadth(away) + MARGIN
}
/// Where a place, across and away, lies on the water, in 0..1 each.
pub fn cell_of(x: f32, away: f32) -> [f32; 2] {
    [
        (x - course(away)) / half_width(away) * 0.5 + 0.5,
        (away - REACH.0) / (REACH.1 - REACH.0),
    ]
}
pub fn place_of(u: f32, v: f32) -> (f32, f32) {
    let away = REACH.0 + (REACH.1 - REACH.0) * v;
    (course(away) + (u * 2. - 1.) * half_width(away), away)
}

/// Where the water stands.
pub fn level(away: f32) -> f32 {
    SLOPE * away
        + FALLS
            .iter()
            .map(|(at, run, drop)| drop * smoothstep(*at, at + run, away))
            .sum::<f32>()
}

fn rise(x: f32, away: f32, cx: f32, ca: f32, wide: f32) -> f32 {
    (-((x - cx).powi(2) + (away - ca).powi(2)) / (wide * wide)).exp()
}

pub fn height(x: f32, away: f32) -> f32 {
    let level = level(away);
    let edge = noise(x * 1.1 + 40., away * 1.1) - 0.5
        + 0.55 * (noise(x * 3.3 + 11., away * 3.3) - 0.5)
        + 0.30 * (noise(x * 8.1, away * 8.1 + 23.) - 0.5);
    let from = (x - course(away)).abs() - breadth(away) + 0.5 * edge;
    let rolling = 1.9 * (fractal(x * 0.13 + 3., away * 0.13, 3) - 0.42);
    let small = 0.42 * (fractal(x * 0.8 + 9., away * 0.8, 3) - 0.5);
    let land = level.mul_add(0.8, 0.95)
        + rolling
        + small
        + 1.5 * rise(x, away, -6.5, 14., 4.5)
        + 1.9 * rise(x, away, 9.5, 20., 7.)
        + 0.8 * rise(x, away, 6.5, 9., 3.)
        + 1.3 * rise(x, away, -12., 27., 7.)
        + 0.045 * (away - 34.).max(0.)
        + 0.06 * (x.abs() - 0.5 * away - 6.).max(0.);
    let bed = level - 0.34 + 0.16 * noise(x * 2.3, away * 2.3);
    let bank = level + 0.30 + 0.25 * noise(away * 0.7, x * 0.7 + 8.);
    let near = mix(bed, bank, smoothstep(-0.55, 0.12, from));
    mix(near, land.max(level + 0.32), smoothstep(0.05, 2.1, from))
}

pub fn up(x: f32, away: f32) -> Vec3 {
    let e = 0.15;
    vec3(
        height(x - e, away) - height(x + e, away),
        2. * e,
        height(x, away + e) - height(x, away - e),
    )
    .normalize()
}

/// The ground, in cells that look about as big wherever they are.
pub fn land() -> Shape {
    let far = 150_f32;
    let near = 3.2_f32;
    Shape::sheet(Stuff::Soil, 250, 220, |u, v| {
        let away = near * (far / near).powf(v) - 1.;
        let x = (u - 0.5) * 2. * (away * 1.05 + 5.);
        let grit =
            0.05 * (noise(x * 5., away * 5.) - 0.5) + 0.025 * (noise(x * 13., away * 13.) - 0.5);
        vec3(x, height(x, away) + grit, -away)
    })
}

/// The water's skin where nothing stirs it. Across it is told in 0..1, along it by how far away.
pub fn water() -> Shape {
    Shape::sheet(Stuff::Water, 14, 420, |u, v| {
        let (x, away) = place_of(u, v);
        vec3(x, level(away), -away)
    })
}

fn ridged(x: f32, y: f32) -> f32 {
    1. - (2. * fractal(x, y, 4) - 1.).abs() * 2.2
}

/// Tells the shader how to run bark along a tube so many points around: how far along it each
/// point is, over `LENGTHS`, and in the faces' fraction a radius, over 4.
fn barked(mut shape: Shape, around: usize, radius: f32) -> Shape {
    const LENGTHS: f32 = 64.;
    let row = around + 1;
    // From the far end, where a trunk is round, so that the grain spreads out over its roots.
    for i in (0..shape.points.len()).rev() {
        shape.points[i].on[1] = shape.points.get(i + row).map_or(0., |next| {
            next.on[1] + next.at.distance(shape.points[i].at) / LENGTHS
        });
    }
    for (_, stuff) in &mut shape.faces {
        *stuff += radius / 4.;
    }
    shape
}

/// A standing trunk, whose foot spreads into so many roots.
pub fn trunk(radius: f32, tall: f32, roots: usize, seed: f32, fine: usize) -> Shape {
    let lean = vec3(0.04 * (seed * 7.1).sin(), 1., 0.04 * (seed * 3.3).cos());
    let shape = Shape::tube(
        Stuff::Bark,
        fine,
        fine / 2,
        |v| {
            let h = tall * v.powf(1.8) - 5.;
            (lean * h, radius * (1. - 0.012 * h.max(0.)))
        },
        |u, v| {
            let h = tall * v.powf(1.8) - 5.;
            let turn = u * TAU;
            let lobe = (0.5
                + 0.5 * (turn * roots as f32 + seed * 5. + (turn * 2. + seed).sin()).cos())
            .powi(3);
            let foot = (-(h + 0.4).max(0.) * 1.1 / radius.sqrt()).exp();
            // Bark that closes on itself round the trunk.
            let (s, c) = turn.sin_cos();
            let around = radius * 2.2;
            let bark = ridged(c * around + seed * 9., s * around + 0.14 * h) * 0.6
                + ridged(c * around * 2.7 + 5., s * around * 2.7 + 0.5 * h) * 0.4;
            // Where the ground falls away under it, a foot goes on down and out.
            let below = 0.90 * (-h - 0.4).max(0.) / radius;
            // It runs out over the ground, or it would end like a hoof.
            let toe = 0.32 * lobe.powi(2) * smoothstep(0.9, -0.5, h).powi(2);
            radius * (foot * (0.20 + (1.15 + below) * lobe) + toe)
                + 0.17 * radius.sqrt() * (bark - 0.4)
        },
    );
    barked(shape, fine, radius)
}

/// A root that creeps over the ground from a foot, thinning.
pub fn root(from: Vec3, turn: f32, long: f32, thick: f32, seed: f32) -> Shape {
    let path = move |v: f32| {
        let along = v * long;
        let bent =
            turn + 0.55 * (along * 0.55 + seed).sin() + 0.25 * (along * 1.7 + seed * 3.).sin();
        let (x, away) = (from.x + along * bent.cos(), -from.z + along * bent.sin());
        let hump = 0.30 * (along * 1.3 + seed * 5.).sin() - 0.55 * v;
        vec3(x, height(x, away) + thick * hump, -away)
    };
    let shape = Shape::tube(
        Stuff::Bark,
        22,
        90,
        |v| (path(v), thick * (1. - 0.85 * v) * (1. - v.powi(24))),
        |u, v| thick * 0.22 * (fractal(u * 7. + seed, v * long * 1.3, 3) - 0.5),
    );
    barked(shape, 22, thick)
}

/// From where to where the fallen trunk lies, and how thick it is.
const LOG: (Vec3, Vec3, f32) = (vec3(-15., 0., -23.5), vec3(8.6, 0., -29.5), 1.35);

/// Its middle and its radius, by how far along it.
pub fn log_at(v: f32) -> (Vec3, f32) {
    let (from, to, radius) = LOG;
    let p = from.lerp(to, v);
    let sag = 0.15 * (v * 9.).sin();
    (
        vec3(p.x, 3.05 + 0.25 * v + sag * 0.4, p.z + sag),
        radius * (1.08 - 0.22 * v),
    )
}
/// A place on it and which way that faces, so far round from its top toward the eye.
pub fn log_skin(v: f32, turn: f32) -> (Vec3, Vec3) {
    let normal = vec3(0.24 * turn.sin(), turn.cos(), turn.sin()).normalize();
    let (middle, radius) = log_at(v);
    (middle + normal * (radius - 0.03), normal)
}
/// How far along it lies what is so far across.
pub fn along_log(x: f32) -> f32 {
    (x - LOG.0.x) / (LOG.1.x - LOG.0.x)
}
/// Where its top is over a place, if it lies there.
pub fn on_log(x: f32, away: f32) -> Option<f32> {
    let v = along_log(x);
    if !(0.0..=1.).contains(&v) {
        return None;
    }
    let (middle, radius) = log_at(v);
    let off = away + middle.z;
    (off.abs() < radius * 0.75).then(|| middle.y + (radius * radius - off * off).sqrt())
}

pub fn log() -> Shape {
    let mut shape = Shape::tube(Stuff::Bark, 96, 340, log_at, |u, v| {
        let (s, c) = (u * TAU).sin_cos();
        let bark =
            ridged(c * 3. + v * 2., s * 3. + 7.) * 0.5 + ridged(c * 6. + v * 23., s * 6.) * 0.5;
        let stripped = smoothstep(0.55, 0.62, fractal(c * 1.2 + v * 13., s * 1.2 + 3., 2));
        0.13 * (bark - 0.4) * (1. - stripped) - 0.10 * stripped
    });
    shape = barked(shape, 96, LOG.2);
    // Its broken end.
    let (end, radius) = log_at(1.);
    let axis = (end - log_at(0.98).0).normalize();
    let side = axis.cross(Vec3::Y).normalize();
    let over = side.cross(axis);
    shape.add(
        &Shape::sheet(Stuff::Wood, 60, 16, |u, v| {
            let (s, c) = (u.fract() * TAU).sin_cos();
            let r = v * radius * 1.02;
            let splinter = 0.5 * noise(c * r * 9. + 3., s * r * 9.) * (1. - 0.6 * v);
            end + (side * c + over * s) * r + axis * (splinter - 0.2)
        })
        .bare(),
        macroquad::prelude::Mat4::IDENTITY,
    );
    shape
}

fn rock(seed: f32, cuts: usize) -> Shape {
    let flat = vec3(
        1.,
        0.58 + 0.2 * (seed * 3.).sin(),
        0.78 + 0.2 * (seed * 5.).cos(),
    );
    Shape::ball(Stuff::Rock, cuts, |p| {
        let q = p * 1.1 + seed * 7.3;
        let broad = fractal(q.x + q.y * 0.7, q.z - q.y * 0.6, 2) + fractal(q.y + 11., q.x - q.z, 2);
        // Broken along planes, then worn.
        let planes = (0..7).fold(1.25_f32, |least, i| {
            let k = i as f32 + seed * 13.;
            let way = vec3((k * 2.4).sin(), (k * 1.3).cos() * 0.7, (k * 3.7).sin()).normalize();
            least.min((0.72 + 0.22 * (k * 5.1).sin().abs()) / way.dot(p).max(0.05))
        });
        let fine = fractal(p.x * 5. + p.y * 4. + seed, p.z * 5. - p.y * 3., 4) - 0.5;
        let split =
            ridged(p.x * 1.1 + p.y * 0.9 + seed * 3., p.z * 1.1 - p.y * 0.7).max(0.75) - 0.75;
        planes.min(1.15) * (0.75 + 0.25 * broad) + 0.11 * fine - 0.30 * split
    })
    .moved(|p| p * flat)
}

pub fn rocks() -> Vec<Shape> {
    (0..6)
        .map(|i| {
            let mut shape = rock(i as f32 * 0.37 + 0.2, 36);
            shape.round();
            shape
        })
        .collect()
}

/// How high deep snow lies: the land as the wind smooths it.
pub fn snowed(x: f32, away: f32) -> f32 {
    let ring = (0..8).map(|i| {
        let (s, c) = (i as f32 * TAU / 8.).sin_cos();
        height(x + 0.55 * c, away + 0.55 * s)
    });
    let round = (ring.sum::<f32>() + height(x, away)) / 9.;
    0.12 + round + 0.34 * (fractal(x * 0.42 + 70., away * 0.42, 3) - 0.42)
}

/// The top of deep snow: it rounds off what lies under it, thins out raggedly before the creek's
/// banks and shrinks back from trunks. It is laid lower when there is less.
pub fn drift(trunks: impl Iterator<Item = (f32, f32, f32)>) -> Shape {
    let trunks: Vec<_> = trunks.collect();
    let far = 120_f32;
    let near = 3.2_f32;
    Shape::sheet(Stuff::Snow, 260, 230, |u, v| {
        let away = near * (far / near).powf(v) - 1.;
        // Its columns run along the banks, closest together there, or its edge would be a saw.
        let (side, off) = ((u - 0.5).signum(), (u - 0.5).abs() * 2.);
        let (middle, half) = (course(away), breadth(away));
        let wide = (away * 0.95 + 4. - side * middle - half).max(1.);
        let t = ((off - 0.1) / 0.9).max(0.);
        let from = -half * (1. - off / 0.1).max(0.) + wide * t * (0.4 + 0.6 * t);
        let x = middle + side * (half + from);
        let melted: f32 = trunks
            .iter()
            .map(|(tx, ta, r)| (-(((x - tx).hypot(away - ta) / r - 1.05).max(0.) * 2.6)).exp())
            .sum();
        let fine =
            0.035 * (noise(x * 3.1, away * 3.1) - 0.5) + 0.012 * (noise(x * 11., away * 11.) - 0.5);
        // What has dropped from the crowns has pitted it, and lies on it in clods.
        let fell = noise(x * 4.3 + 11., away * 4.3) - 0.10 * noise(x * 13., away * 13.);
        let fine =
            fine - 0.10 * smoothstep(0.62, 0.84, fell) + 0.07 * smoothstep(0.24, 0.16, fell + 0.12);
        let ragged = from + 0.55 * (fractal(x * 1.3 + 5., away * 1.3, 3) - 0.5);
        let y = mix(
            height(x, away) - 0.80,
            snowed(x, away) + fine,
            smoothstep(0.02, 0.42, ragged) * smoothstep(0., 0.2, from),
        ) + 0.10 * (-((ragged - 0.55) / 0.30).powi(2)).exp()
            - 0.9 * melted.min(1.);
        vec3(x, y, -away)
    })
}
