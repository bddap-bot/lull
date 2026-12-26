//! The lie of the snow: wind forms, drifts, boulders and the fine relief that lights them.
use super::{conifer::Tree, ground, noise, stream, Random, EYE, MOON, WIND};
use crate::geometry::{Chunk, Look, Painting, Shadow, StaticGeometry, Texture};
use macroquad::prelude::*;
use miniquad::{TextureWrap, VertexAttribute, VertexFormat};
use std::f32::consts::{PI, TAU};

/// The middle of the ground the shadow map covers, and half its size.
const COVERED: (Vec2, Vec2) = (vec2(0., -46.), vec2(66., 68.));

/// Projects along the moonlight, so that every point of a ray lands on one spot.
pub fn from_moon() -> Mat4 {
    let (middle, half) = COVERED;
    let slide = vec2(MOON.x, MOON.z) / MOON.y / half;
    Mat4::from_cols(
        vec4(1. / half.x, 0., 0., 0.),
        vec4(-slide.x, -slide.y, 0., 0.),
        vec4(0., 1. / half.y, 0., 0.),
        vec4(-middle.x / half.x, -middle.y / half.y, 0., 1.),
    )
}

fn smoothstep(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn bell(x: f32) -> f32 {
    (-x * x).exp()
}

fn field(p: Vec2, seed: u32) -> f32 {
    noise(p, 4096, seed)
}

/// Downwind and along the crests.
fn downwind(p: Vec2) -> Vec2 {
    let wind = vec2(WIND.x, WIND.z);
    vec2(p.dot(wind), p.dot(wind.perp()))
}

struct Stone {
    at: Vec2,
    /// Height of its middle.
    level: f32,
    radius: f32,
    seed: u32,
}

impl Stone {
    fn new(at: Vec2, radius: f32, seed: u32) -> Self {
        let level = Terrain::open(at.x, at.y);
        // On a slope it lies in the snow below it, not perched on the edge.
        let lowest = (0..8)
            .map(|i| at + Vec2::from_angle(i as f32 * TAU / 8.) * radius)
            .map(|p| Terrain::open(p.x, p.y))
            .fold(level, f32::min);
        Self {
            at,
            level: level + 0.3 * (lowest - level) - SUNK * radius,
            radius,
            seed,
        }
    }
    /// Raises the snow around it to a ragged line on its sides, whichever way the ground falls.
    fn bank(&self, p: Vec2, snow: f32) -> f32 {
        let d = (p - self.at) / self.radius;
        let away = d.length();
        if away > 7. {
            return snow;
        }
        let way = downwind(d) / away.max(0.01);
        let ragged = field(way * 1.7 + vec2(self.seed as f32 * 7.3, 40.), 31) - 0.5;
        // Highest toward the eye, where it hides the hard line between stone and snow.
        let seen = d.dot((vec2(EYE.x, EYE.z) - self.at).normalize()) / away.max(0.01);
        // Snow lies about as deep against every stone, so it leaves more of a large one bare.
        let usual = 0.98 - 0.4 * self.radius;
        let climb = (usual + 0.18 * way.x + 0.24 * seen + 0.3 * ragged).clamp(0.6, 1.2);
        let line = self.level + self.radius * climb;
        // The water keeps the snow from closing over it.
        let ashore = smoothstep(1.2, 1.6, (p.x - stream(p.y)).abs());
        // Steepest where it meets the stone; a level bank would look like a floor it stands on.
        // Downwind it trails off far.
        let trail = 0.42 + 0.75 * smoothstep(0.1, 1., way.x);
        let spread = ashore * (-(away - 1.05).max(0.) / trail).exp();
        snow + (line - snow).max(0.) * spread
    }
    /// The moonlight and sky it leaves to the snow around it.
    fn shade(&self, p: Vec2) -> f32 {
        let (radius, height) = (self.radius, self.radius * 0.45);
        let d = p - self.at;
        if d.length_squared() > (radius * 3.).powi(2) {
            return 1.;
        }
        let level = vec2(MOON.x, MOON.z);
        let away = -level.normalize();
        let along = d.dot(away);
        let reach = radius * 0.8 + height * level.length() / MOON.y;
        let width = radius * (1. - 0.35 * (along / reach).clamp(0., 1.));
        let across = d.perp_dot(away).abs();
        let cast = (1. - smoothstep(width * 0.75, width * 1.15, across))
            * (1. - smoothstep(reach * 0.75, reach * 1.2, along))
            * smoothstep(-radius, 0., along);
        let contact = 1. - smoothstep(radius * 0.9, radius * 1.25, d.length());
        (1. - 0.5 * cast) * (1. - 0.1 * contact)
    }
}

fn stones() -> Vec<Stone> {
    let mut strewn: Vec<Stone> = (0..80u32)
        .map(|i| {
            let mut random = Random::new(i + 9100);
            let z = 10.5 - random.range(0., 1.).powf(1.3) * 78.;
            let side = if i % 2 == 0 { -1. } else { 1. };
            let inland = 2.25 * random.range(0., 1.).powi(2);
            let radius = 0.34 + 0.44 * random.range(0., 1.).powi(3);
            // Back from the water, where snow can lie all round it.
            let away = 1.7 + 2.8 * radius + inland;
            Stone::new(vec2(stream(z) + side * away, z), radius, i)
        })
        // Looked down on from close by, a bank shows no height and the stone seems laid on the snow.
        .filter(|stone| stone.at.distance(vec2(EYE.x, EYE.z)) > 9.)
        // Nor on the hare's way.
        .filter(|stone| trail(stone.at)[1].abs() > 1.)
        .collect();
    // Each needs room for snow to heap against it, the largest first.
    strewn.sort_by(|a, b| b.radius.total_cmp(&a.radius));
    let mut stones: Vec<Stone> = vec![];
    for stone in strewn {
        let apart =
            |other: &Stone| stone.at.distance(other.at) > 1.6 * (stone.radius + other.radius);
        if stones.iter().all(apart) {
            stones.push(stone);
        }
    }
    stones
}

/// Something the wind goes around.
struct Obstacle {
    at: Vec2,
    /// Radius of the hollow scoured around it, by which its drift is measured too.
    hollow: f32,
    depth: f32,
    /// Height of the rim where the scoured snow lands.
    shoulders: f32,
    /// Height and length of the drift in its lee.
    drift: f32,
    tail: f32,

    /// How high snow is banked against it.
    collar: f32,

    turn: f32,
}
impl Obstacle {
    fn tree(tree: &Tree) -> Self {
        let mut random = Random::new(tree.seed + 5200);
        let size = (tree.height / 10.).min(1.4);
        Self {
            at: vec2(tree.foot.x, tree.foot.z),
            hollow: 0.24 + 0.42 * size * random.range(0.8, 1.25),
            depth: 0.02 + 0.05 * size * random.range(0.7, 1.2),
            shoulders: 0.1 + 0.27 * size,
            drift: 0.16 + 0.46 * size * random.range(0.7, 1.3),
            tail: tree.radius * random.range(1., 1.5) + 1.,

            collar: 0.16 + 0.18 * size,

            turn: random.range(-0.35, 0.35),
        }
    }
    fn stone(stone: &Stone) -> Self {
        let mut random = Random::new(stone.seed + 6100);
        let r = stone.radius;
        Self {
            at: stone.at,
            hollow: r * 1.4,
            depth: 0.,
            shoulders: 0.,
            drift: r * random.range(0.8, 1.05),
            tail: r * random.range(3., 4.8),

            // `Stone::bank` heaps snow around a stone instead.
            collar: 0.,

            turn: random.range(-0.35, 0.35),
        }
    }
    /// How the snow rises or falls here on its account.
    fn relief(&self, p: Vec2) -> f32 {
        let d = p - self.at;
        let reach = self.hollow * 3. + self.tail;
        if d.length_squared() > reach * reach {
            return 0.;
        }
        let d = Vec2::from_angle(self.turn).rotate(downwind(d));
        let away = d.length();
        let lee = d.x / away.max(0.01);
        let h = self.hollow;
        let scour = -self.depth * bell(away / h) * (1. - 0.45 * lee);
        // The lee drift narrows and sinks to a point, along a crest.
        let past = d.x - h * 0.6;
        let run = (past / self.tail).max(0.);
        let spine = if past < 0. {
            bell(past / (h * 0.7))
        } else {
            (1. - run).max(0.).powf(1.4)
        };
        let width = h * (0.8 - 0.5 * run.min(1.));
        let tongue = self.drift * spine * (-1.6 * (d.y / width).abs().powf(1.5)).exp();
        let shoulders = self.shoulders * bell((away - 1.55 * h) / (0.5 * h)) * (0.75 - 0.5 * lee);
        let collar =
            self.collar * bell(away / (0.85 * h)) * (0.8 + 0.35 * (d.y / h + self.turn * 9.).sin());
        scour + tongue + shoulders + collar
    }
}

/// What the snow is like at a spot.
struct Cover {
    rippled: f32,
    /// Pocked by what falls off the boughs.
    pocked: f32,
    /// Moonlight and sky that boulders leave.
    open: f32,
    /// Bare stone at one, snow at zero, and at minus one snow blown against a stone's foot.
    bare: f32,
}

struct Terrain<'a> {
    trees: &'a [Tree],
    stones: &'a [Stone],
    obstacles: Vec<Obstacle>,
}
impl<'a> Terrain<'a> {
    fn new(trees: &'a [Tree], stones: &'a [Stone]) -> Self {
        let obstacles = trees.iter().map(Obstacle::tree);
        Self {
            trees,
            stones,
            obstacles: obstacles
                .chain(stones.iter().map(Obstacle::stone))
                .collect(),
        }
    }
    /// The water's edge keeps its own line.
    fn bank(x: f32, z: f32) -> f32 {
        smoothstep(1.2, 3., (x - stream(z)).abs())
    }
    /// Open snow, shaped by the wind alone.
    fn open(x: f32, z: f32) -> f32 {
        let p = vec2(x, z);
        let w = downwind(p);

        let bank = Self::bank(x, z);
        // Gentle, since a sharper bend smears the forms into streaks.
        let bend = 0.7 * field(p * 0.3, 1);
        // Each crest leans downwind over its own lee.
        let drifted = |x: f32, y: f32, seed: u32| {
            let upwind = field(vec2(x, y), seed);
            field(vec2(x - 0.75 * upwind, y), seed)
        };
        let pillow = drifted(w.x / 1.5 + bend, w.y / 3.4, 2);
        let ridge = drifted(w.x / 0.62 + bend * 2., w.y / 1.9, 3);
        let swell = field(p / 6., 4);
        let blown = 0.32 * (pillow - 0.5) * (0.5 + swell) + 0.22 * (ridge - 0.5) * swell;
        // Too small for the coarse mesh far off, where it would only shimmer.
        let near = 1. - smoothstep(9., 26., (p - vec2(EYE.x, EYE.z)).length());
        let hummock = 0.11 * near * (drifted(w.x / 0.4 + bend * 2., w.y / 0.8, 7) - 0.5);
        ground(x, z) + bank * (blown + hummock)
    }
    fn height(&self, x: f32, z: f32) -> f32 {
        let p = vec2(x, z);
        let bank = Self::bank(x, z);
        let drifts: f32 = self.obstacles.iter().map(|o| o.relief(p)).sum();
        let snow = Self::open(x, z) + drifts * (0.35 + 0.65 * bank);
        self.stones
            .iter()
            .fold(snow, |snow, stone| stone.bank(p, snow))
    }
    fn normal(&self, x: f32, z: f32) -> Vec3 {
        let e = 0.08;
        let rise = |dx: f32, dz: f32| self.height(x + dx, z + dz) - self.height(x - dx, z - dz);
        vec3(-rise(e, 0.), 2. * e, -rise(0., e)).normalize()
    }
    fn cover(&self, x: f32, z: f32) -> Cover {
        let p = vec2(x, z);
        let beneath = self
            .trees
            .iter()
            .map(|tree| {
                let away = p - vec2(tree.foot.x, tree.foot.z);
                let edge = tree.radius * 2. + 0.6;
                if away.length_squared() > edge * edge {
                    return 0.;
                }
                1. - smoothstep(tree.radius, edge, away.length())
            })
            .fold(0., f32::max);
        let calm = smoothstep(
            0.12,
            0.5,
            field(p / 3.1, 5) * 0.65 + field(p / 1.1, 6) * 0.35,
        );

        Cover {
            rippled: (0.5 + 0.5 * calm) * (1. - 0.75 * beneath),
            pocked: 0.06 + 0.94 * beneath,
            open: self.stones.iter().map(|stone| stone.shade(p)).product(),
            bare: 0.,
        }
    }
}

/// Distance along the trail of a hare from the water to shelter under the nearest tree, and
/// distance to its side, and the way it leads there.
fn trail(p: Vec2) -> [f32; 4] {
    let path = |s: f32| {
        let (a, b, c) = (vec2(-2.6, -4.5), vec2(-2.4, 3.2), vec2(-7.6, 3.6));
        a.lerp(b, s).lerp(b.lerp(c, s), s)
    };
    let mut best = NO_TRAIL;
    // Too far to matter, and most of the ground is.
    if (p - vec2(-4.8, -0.5)).length() > 7. {
        return best;
    }
    let mut nearest = 1.2;
    let mut run = 0.;
    for i in 0..48 {
        let (from, to) = (path(i as f32 / 48.), path((i + 1) as f32 / 48.));
        let length = (to - from).length();
        let heading = (to - from) / length;
        let along = (p - from).dot(heading).clamp(0., length);
        let done = (i as f32 + along / length) / 48.;
        let off = p - from - heading * along;
        if off.length() < nearest {
            nearest = off.length();
            let ends = smoothstep(0., 0.07, done) * (1. - smoothstep(0.93, 1., done));
            let fading = heading * ends * (1. - smoothstep(0.45, 0.8, nearest));
            let side = nearest.copysign(heading.perp_dot(off));
            best = [run + along, side, fading.x, fading.y];
        }
        run += length;
    }
    best
}

/// The heading fades to nothing beside the trail, since the side flips sign between vertices there.
const NO_TRAIL: [f32; 4] = [0., 9., 0., 0.];

const FLOATS: usize = 14;

/// A sheet of vertices, `columns` of them to a row, cut into chunks that share a row.
fn sheet(chunks: &mut Vec<Chunk>, vertices: &[[f32; FLOATS]], columns: usize) {
    let rows = vertices.len() / columns;
    let per = (u16::MAX as usize / columns - 1).min(rows - 1);
    for start in (0..rows - 1).step_by(per) {
        let end = (start + per).min(rows - 1);
        let count = (end - start + 1) * columns;
        if chunks
            .last()
            .is_none_or(|c| c.vertices.len() / FLOATS + count > u16::MAX as usize)
        {
            chunks.push(Chunk::default());
        }
        let chunk = chunks.last_mut().unwrap();
        let first = chunk.vertices.len() / FLOATS;
        let part = &vertices[start * columns..(end + 1) * columns];
        chunk.vertices.extend(part.iter().flatten());
        for row in 0..end - start {
            for column in 0..columns - 1 {
                let a = (first + row * columns + column) as u16;
                let below = a + columns as u16;
                chunk
                    .indices
                    .extend([a, a + 1, below, a + 1, below + 1, below]);
            }
        }
    }
}

fn vertex(p: Vec3, normal: Vec3, cover: Cover, trail: [f32; 4]) -> [f32; FLOATS] {
    let [e, f, g, h] = trail;
    [
        p.x,
        p.y,
        p.z,
        normal.x,
        normal.y,
        normal.z,
        cover.rippled,
        cover.pocked,
        cover.open,
        cover.bare,
        e,
        f,
        g,
        h,
    ]
}

/// The ground, as rows across the view whose spacing grows with distance.
fn blanket(terrain: &Terrain, chunks: &mut Vec<Chunk>) {
    const COLUMNS: usize = 281;
    let mut points = vec![];
    let mut far = 1.2;
    while far < 128. {
        let z = EYE.z - far;
        let wide = 2.1 * far + 6.;
        for column in 0..COLUMNS {
            let s = column as f32 / (COLUMNS - 1) as f32 * 2. - 1.;
            // Columns follow the stream, so that its edge runs along them.
            let x = stream(z) + wide * (0.42 * s + 0.58 * s * s * s);
            points.push(vec3(x, terrain.height(x, z), z));
        }
        far *= 1.0135;
    }
    let rows = points.len() / COLUMNS;
    let vertices: Vec<_> = points
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let (row, column) = (i / COLUMNS, i % COLUMNS);
            let at = |r: usize, c: usize| points[r * COLUMNS + c];
            let across = at(row, (column + 1).min(COLUMNS - 1)) - at(row, column.saturating_sub(1));
            let along = at((row + 1).min(rows - 1), column) - at(row.saturating_sub(1), column);
            let normal = across.cross(along).normalize();
            vertex(*p, normal, terrain.cover(p.x, p.z), trail(vec2(p.x, p.z)))
        })
        .collect();
    sheet(chunks, &vertices, COLUMNS);
}

/// How far below level snow the middle of a boulder lies, in radii.
const SUNK: f32 = 0.42;

/// A boulder broken along a few planes, sunk in the snow and capped with it.
fn boulder(terrain: &Terrain, stone: &Stone, chunks: &mut Vec<Chunk>) {
    let mut random = Random::new(stone.seed + 7300);
    let planes: Vec<(Vec3, f32)> = (0..11)
        .map(|_| {
            let y: f32 = random.range(-0.7, 1.);
            let turn = random.range(0., TAU);
            let level = (1. - y * y).max(0.).sqrt();
            let face = vec3(level * turn.cos(), y, level * turn.sin());
            (face, random.range(0.72, 1.))
        })
        .collect();
    let r = stone.radius;
    let stretch = Vec2::from_angle(random.range(0., TAU));
    let long = random.range(1., 1.12);
    let squat = random.range(0.7, 1.);
    let bare = |n: Vec3| {
        let cut: f32 = planes
            .iter()
            .map(|(face, d)| (n.dot(*face).max(0.) / d).powi(9))
            .sum::<f32>()
            .powf(1. / 9.);
        let rough = 0.05 * (n.x * 9. + n.y * 7.).sin() * (n.z * 11. - n.y * 5.).sin();
        n * (r * (1. / cut.max(0.75) + rough))
    };
    let depth = random.range(0.28, 0.42) * r;
    let lean = -vec2(WIND.x, WIND.z) * 0.18;
    let phase = random.range(0., TAU);
    let e = 0.06;
    let at = |u: f32, v: f32| {
        let (turn, fall) = (u * TAU, v * PI);
        vec3(fall.sin() * turn.cos(), fall.cos(), fall.sin() * turn.sin())
    };
    let normal = |shape: &dyn Fn(f32, f32) -> Vec3, u: f32, v: f32| {
        let v = v.clamp(0.02, 0.98);
        let around = shape(u + e, v) - shape(u - e, v);
        let down = shape(u, v + e * 0.5) - shape(u, v - e * 0.5);
        around.cross(down).normalize_or_zero()
    };
    let lodged = |u: f32, v: f32| {
        // Leaning toward the rounded shape keeps small ledges on its sides bare.
        let n = normal(&|u, v| bare(at(u, v)), u, v);
        let n = (n + 0.9 * at(u, v)).normalize_or_zero();
        let ragged = 0.1 * (u * TAU * 2. + phase).sin() + 0.03 * (u * TAU * 5. + phase * 3.).sin();
        smoothstep(0.76, 0.98, n.y + lean.dot(vec2(n.x, n.z)) + ragged)
    };
    // Averaged, since a cap is thicker than the ledges it hides.
    let snowed = |u: f32, v: f32| {
        let near = [(0., 0.), (0.03, 0.05), (-0.03, -0.05)];
        let sum: f32 = near
            .iter()
            .map(|(du, dv)| lodged(u + du, (v + dv).abs()))
            .sum();
        sum / near.len() as f32
    };
    let middle = vec3(stone.at.x, stone.level, stone.at.y);
    let whole = |u: f32, v: f32| {
        let p = bare(at(u, v));
        let level = vec2(p.x, p.z);
        let level = level + stretch * (level.dot(stretch) * (long - 1.));
        let p = vec3(level.x, p.y * squat, level.y);
        // Snow rounds off what it covers.
        let snow = snowed(u, v);
        let round = r * vec3(at(u, v).x, at(u, v).y * squat, at(u, v).z);
        middle + p.lerp(round, 0.6 * snow) + Vec3::Y * (depth * snow)
    };
    let far = vec2(stone.at.x - EYE.x, stone.at.y - EYE.z).length();
    let (rows, columns) = match r / far {
        0.03.. => (54, 85),
        0.012.. => (18, 27),
        _ => (8, 13),
    };

    let mut vertices = vec![];
    let mut seen = false;
    for row in 0..=rows {
        let v = row as f32 / rows as f32;
        for column in 0..columns {
            let u = column as f32 / (columns - 1) as f32;
            let p = whole(u, v);
            let buried = p.y - terrain.height(p.x, p.z);
            seen |= buried > 0.1 * r;
            let dark = smoothstep(-0.05, 0.6 * r, buried);
            let ragged = 0.06 * (u * TAU * 3. + phase).sin() + 0.05 * (u * TAU * 7. - phase).sin();
            let clear = smoothstep(-0.1, 0.1, buried / r + ragged);
            let bare = clear * (2. - snowed(u, v)) - 1.;
            let snowy = 1. - bare.max(0.);
            let (mut normal, mut open) = (normal(&whole, u, v), 0.85 + 0.15 * dark);
            if bare < 0. && buried > -0.3 * r {
                // Lit as the bank it leaves, so that no edge shows there.
                let out = vec2(p.x, p.z) - stone.at;
                let beside = stone.at + out.clamp_length_min(1.3 * r);
                normal = normal
                    .lerp(terrain.normal(beside.x, beside.y), -bare)
                    .normalize();
                open += (terrain.cover(beside.x, beside.y).open - open) * -bare;
            }
            vertices.push(vertex(
                p,
                normal,
                Cover {
                    rippled: 0.8 * snowy,
                    pocked: 0.3 + 0.35 * snowy,
                    open,
                    bare,
                },
                NO_TRAIL,
            ));
        }
    }
    // Snow may have covered it.
    if seen {
        sheet(chunks, &vertices, columns);
    }
}

/// Snow blown up the foot of a bare trunk, too narrow for the ground's own mesh.
fn plaster(terrain: &Terrain, tree: &Tree, chunks: &mut Vec<Chunk>) {
    const COLUMNS: usize = 41;
    const ROWS: usize = 12;
    let foot = vec2(tree.foot.x, tree.foot.z);
    let girth = tree.girth();
    let at = |row: f32, column: f32| {
        let way = Vec2::from_angle(column / (COLUMNS - 1) as f32 * TAU);
        let out = row / (ROWS - 1) as f32;
        // Heaped in the lee, and thin where the wind strikes.
        let lee = 0.5 + 0.5 * downwind(way).x;
        let p = foot + way * (girth * 0.8 + (girth + 0.35 + 1.3 * lee * lee) * out);
        let ragged = field(way * 1.9 + vec2(tree.seed as f32 * 3.1, 9.), 32);
        let climb = 0.02 + 0.26 * ragged + 0.28 * lee;
        let snow = terrain.height(p.x, p.y) + climb * (1. - out).max(0.).powf(1.8) - 0.03 * out;
        vec3(p.x, snow, p.y)
    };
    let mut vertices = vec![];
    for row in 0..ROWS {
        for column in 0..COLUMNS {
            let (row, column) = (row as f32, column as f32);
            let p = at(row, column);
            let around = at(row, column + 0.5) - at(row, column - 0.5);
            let outward = at(row + 0.5, column) - at(row - 0.5, column);
            let normal = around.cross(outward).normalize();
            vertices.push(vertex(p, normal, terrain.cover(p.x, p.z), NO_TRAIL));
        }
    }
    sheet(chunks, &vertices, COLUMNS);
}

const TEXELS: usize = 1024;
/// Metres the relief covers before it repeats.
const TILE: f32 = 4.;

/// Slopes of rippled, grainy snow in red and green, downwind and along the crests, and of snow
/// pocked by what falls off the boughs in blue and alpha.
fn paint_slopes() -> Vec<u8> {
    let texel = TILE / TEXELS as f32;
    let place = |i: usize| vec2((i % TEXELS) as f32, (i / TEXELS) as f32) * texel;
    let tiled = |p: Vec2, cells: i32, seed: u32| noise(p * (cells as f32 / TILE), cells, seed);
    let ripples = |p: Vec2| {
        let wander = 1.5 * tiled(p, 3, 11) + 1.2 * tiled(p, 7, 12) + 0.5 * tiled(p, 19, 13);
        let crest = |waves: f32, shift: f32| {
            let phase = (p.x * waves / TILE + wander * shift).rem_euclid(1.);
            // A long climb and a short lee face.
            if phase < 0.62 {
                smoothstep(0., 0.62, phase)
            } else {
                1. - smoothstep(0.62, 1., phase)
            }
        };
        let gathered = smoothstep(0.3, 0.7, tiled(p, 5, 14));
        let broken = 0.5 + 0.5 * smoothstep(0.35, 0.65, tiled(p, 9, 15));
        broken * (0.015 * crest(13., 1.) * gathered + 0.0105 * crest(19., 1.4) * (1. - gathered))
    };
    let grain = |p: Vec2| {
        0.0016 * tiled(p, 120, 16) + 0.0017 * tiled(p, 260, 17) + 0.0013 * tiled(p, 512, 18)
    };
    let mut random = Random::new(4400);
    let mut pits = vec![0f32; TEXELS * TEXELS];
    for _ in 0..420 {
        let at = vec2(random.range(0., TILE), random.range(0., TILE));
        if tiled(at, 4, 19) < random.range(0.15, 0.75) {
            continue;
        }
        let radius = 0.022 + 0.14 * random.range(0., 1.).powi(3);
        let depth = radius * random.range(0.2, 0.36);
        let crumb = random.range(0., 1.) < 0.45;
        let reach = (radius * 2.2 / texel) as i32;
        let middle = (at / texel).as_ivec2();
        let turn = random.range(0., TAU);
        for y in -reach..=reach {
            for x in -reach..=reach {
                let d = vec2(x as f32, y as f32) * texel;
                let angle = d.y.atan2(d.x);
                let edge = 1. + 0.16 * (angle * 3. + turn).sin() + 0.09 * (angle * 7. - turn).cos();
                let out = d.length() / (radius * edge);
                let dent = -depth * bell(out.powi(2) * 1.1)
                    + 0.28 * depth * bell((out - 1.25) / 0.3)
                    + if crumb {
                        0.5 * depth * bell(out / 0.42)
                    } else {
                        0.
                    };
                let wrap = |v: i32| v.rem_euclid(TEXELS as i32) as usize;
                pits[wrap(middle.y + y) * TEXELS + wrap(middle.x + x)] += dent;
            }
        }
    }
    let heights: Vec<(f32, f32)> = (0..TEXELS * TEXELS)
        .map(|i| {
            let p = place(i);
            let grain = grain(p);
            let lumps = 0.02 * tiled(p, 23, 20) + 0.008 * tiled(p, 61, 21);
            let crust = 0.007 * tiled(p, 6, 22) * tiled(p, 37, 23) + 0.003 * tiled(p, 79, 24);
            (ripples(p) + crust + grain, pits[i] + lumps + grain)
        })
        .collect();
    let mut texels = vec![0; TEXELS * TEXELS * 4];
    for (i, texel4) in texels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (x, y) = (i % TEXELS, i / TEXELS);
        let at = |x: usize, y: usize| heights[y % TEXELS * TEXELS + x % TEXELS];
        let (left, right) = (at(x + TEXELS - 1, y), at(x + 1, y));
        let (back, front) = (at(x, y + TEXELS - 1), at(x, y + 1));
        let slope = |rise: f32| ((rise / (2. * texel) * 0.5 + 0.5) * 255.).round() as u8;
        *texel4 = [
            slope(right.0 - left.0),
            slope(front.0 - back.0),
            slope(right.1 - left.1),
            slope(front.1 - back.1),
        ];
    }
    texels
}

pub fn upload(trees: &[Tree], shadow: &Shadow) -> StaticGeometry {
    let stones = stones();
    let terrain = Terrain::new(trees, &stones);
    let mut chunks = vec![];
    blanket(&terrain, &mut chunks);
    for stone in &stones {
        boulder(&terrain, stone, &mut chunks);
    }
    for tree in trees
        .iter()
        .filter(|tree| tree.bare() && (tree.foot - EYE).length() < 30.)
    {
        plaster(&terrain, tree, &mut chunks);
    }
    let glsl = |v: &[f32]| {
        let list: Vec<String> = v.iter().map(|x| format!("{x:?}")).collect();
        list.join(",")
    };
    let constants = format!(
        "#version 100\nprecision highp float;\n\
         const mat4 FROM_MOON=mat4({});\nconst vec3 MOON=vec3({});\nconst vec3 EYE=vec3({});\n\
         const vec2 WIND=vec2({});\nconst float TILE={TILE:?};\n",
        glsl(&from_moon().to_cols_array()),
        glsl(&MOON.to_array()),
        glsl(&EYE.to_array()),
        glsl(&[WIND.x, WIND.z]),
    );
    StaticGeometry::upload(
        &Look {
            vertex: &(constants.clone() + include_str!("snow.vert")),
            fragment: &(constants + include_str!("snow.frag")),
            attributes: &[
                VertexAttribute::new("position", VertexFormat::Float3),
                VertexAttribute::new("normal", VertexFormat::Float3),
                VertexAttribute::new("cover", VertexFormat::Float4),
                VertexAttribute::new("trail", VertexFormat::Float4),
            ],
            textures: &[
                (
                    "Relief",
                    Texture::Painted(Painting {
                        texels: paint_slopes(),
                        size: TEXELS as u32,
                        wrap: TextureWrap::Repeat,
                    }),
                ),
                ("Shadow", Texture::Projected(shadow)),
            ],
            cutout: false,
        },
        chunks,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_moon_ray_lands_on_one_spot_of_the_shadow_map() {
        let p = vec3(-7., 1.2, 3.);
        for climb in [0., 2., 9.] {
            let spot = from_moon().project_point3(p + MOON * climb);
            let foot = from_moon().project_point3(p);
            assert!((spot - foot).length() < 1e-4, "{spot} {foot}");
        }
        for tree in super::super::trees() {
            let along = vec3(MOON.x, 0., MOON.z).normalize() * tree.radius;
            for edge in [along, -along] {
                let spot = from_moon().project_point3(tree.foot + edge);
                assert!(spot.x.abs() < 1. && spot.y.abs() < 1., "{spot}");
            }
        }
    }

    #[test]
    fn relief_repeats_without_a_seam() {
        let texels = paint_slopes();
        let at = |x: usize, y: usize, k: usize| texels[(y * TEXELS + x) * 4 + k] as f32;
        let step = |a: usize, b: usize| {
            let mut sum = 0.;
            for i in 0..TEXELS {
                for k in 0..4 {
                    sum += (at(a, i, k) - at(b, i, k)).abs() + (at(i, a, k) - at(i, b, k)).abs();
                }
            }
            sum
        };
        let within: f32 = (100..900).step_by(100).map(|x| step(x, x + 1)).sum::<f32>() / 8.;
        let seam = step(TEXELS - 1, 0);
        assert!(seam < 1.3 * within, "{seam} against {within}");
    }

    #[test]
    fn noise_repeats_after_its_period() {
        for (i, period) in [3, 37, 512, 4096].into_iter().enumerate() {
            let p = vec2(0.3 + i as f32, period as f32 - 0.4);
            let whole = Vec2::splat(period as f32);
            assert!((noise(p, period, 5) - noise(p - whole, period, 5)).abs() < 2e-3);
            let edge = vec2(period as f32, 0.3);
            let short = noise(edge - vec2(1e-3, 0.), period, 5);
            assert!((short - noise(edge - vec2(edge.x, 0.), period, 5)).abs() < 2e-3);
        }
    }

    #[test]
    fn no_paw_print_falls_beside_the_trail() {
        for i in 0..200 {
            for k in 0..200 {
                let p = vec2(-13. + i as f32 * 0.1, -9. + k as f32 * 0.1);
                for q in [p + vec2(0.28, 0.), p + vec2(0., 0.28), p + vec2(0.2, 0.2)] {
                    let (from, to) = (trail(p), trail(q));
                    let astray = from[1].abs().max(to[1].abs()) > 0.6;
                    if astray && from[1] * to[1] < 0. {
                        let s = from[1] / (from[1] - to[1]);
                        let fresh = vec2(from[2], from[3]).lerp(vec2(to[2], to[3]), s).length();
                        assert!(fresh < 0.01, "{p} {q} {fresh}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_ground_faces_up_and_drifts_lie_downwind() {
        let (trees, stones) = (super::super::trees(), stones());
        let terrain = Terrain::new(&trees, &stones);
        let mut chunks = vec![];
        blanket(&terrain, &mut chunks);
        for chunk in &chunks {
            let point = |i: u16| {
                let v = &chunk.vertices[i as usize * FLOATS..][..FLOATS];
                (vec3(v[0], v[1], v[2]), v[4])
            };
            for corners in chunk.indices.as_chunks::<3>().0 {
                let [(a, up), (b, _), (c, _)] = corners.map(point);
                let normal = (b - a).cross(c - a);
                assert!(up > 0. && normal.y > 0.);
                assert!(
                    (b - a).length() < 16. && (c - a).length() < 16.,
                    "{a} {b} {c}"
                );
            }
        }
        let lee = Vec2::new(WIND.x, WIND.z).normalize();
        for obstacle in &terrain.obstacles {
            let lee = Vec2::from_angle(-obstacle.turn).rotate(lee);
            let behind = obstacle.hollow * 0.6 + obstacle.tail * 0.4;
            let behind = obstacle.relief(obstacle.at + lee * behind);
            let before = obstacle.relief(obstacle.at - lee * obstacle.hollow * 2.3);
            assert!(behind > 0.15 * obstacle.drift && behind > before);
        }
    }

    #[test]
    fn boulders_are_bedded_in_the_snow() {
        let (trees, stones) = (super::super::trees(), stones());
        let terrain = Terrain::new(&trees, &stones);
        for i in 0..400 {
            let z = 10. - i as f32 * 0.2;
            for side in [-1.2, 0., 1.2] {
                let p = vec2(stream(z) + side, z);
                assert!(stones.iter().all(|stone| stone.bank(p, -1.) == -1.));
            }
        }
        let mut drawn = 0;
        for stone in &stones {
            let mut chunks = vec![];
            boulder(&terrain, stone, &mut chunks);
            let Some(chunk) = chunks.first() else {
                continue;
            };
            drawn += 1;
            let clearance: Vec<(f32, f32)> = chunk
                .vertices
                .chunks(FLOATS)
                .map(|v| (v[1], v[1] - terrain.height(v[0], v[2])))
                .collect();
            let middle = stone.level;
            let hanging = clearance
                .iter()
                .filter(|(y, over)| *y < middle && *over > 0.);
            let below = clearance.iter().filter(|(y, _)| *y < middle).count();
            assert!(hanging.count() * 4 < below, "boulder {} hangs", stone.seed);
            for i in 0..16 {
                let edge = stone.at + Vec2::from_angle(i as f32 * TAU / 16.) * stone.radius * 0.9;
                let banked = terrain.height(edge.x, edge.y) - middle;
                assert!(
                    banked > 0.3 * stone.radius,
                    "boulder {} is bare",
                    stone.seed
                );
            }
        }
        assert!(
            drawn * 6 > stones.len() * 5,
            "{drawn} of {} show",
            stones.len()
        );
    }
}
