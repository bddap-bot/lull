//! Shapes made of triangles, and how to grow them.
use lull::noise::noise;
use macroquad::prelude::{vec3, Mat4, Vec3};
use std::collections::{BTreeMap, HashMap};
use std::f32::consts::TAU;

/// What a face is made of; `stuff.glsl` paints each by its number.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u8)]
pub enum Stuff {
    Soil = 0,
    Leaf = 1,
    Moss = 2,
    Bark = 3,
    Wood = 4,
    Rock = 5,
    Cap = 6,
    Gill = 7,
    Stem = 8,
    Green = 9,
    Snow = 10,
    Petal = 11,
    Nut = 12,
    Bracket = 13,
    Wart = 14,
    Bell = 15,
    /// A leaflet of sorrel.
    Heart = 16,
    /// Not solid: rays go on through it.
    Water = 100,
}
impl Stuff {
    pub fn told(self) -> f32 {
        self as u8 as f32
    }
}

#[derive(Clone, Copy)]
pub struct Point {
    pub at: Vec3,
    pub normal: Vec3,
    /// Where on its surface, in 0..1 each.
    pub on: [f32; 2],
}
impl Point {
    /// The same for all that are in one place.
    fn place(&self) -> [i32; 3] {
        self.at.to_array().map(|x| (x * 4096.).round() as i32)
    }
}

#[derive(Clone, Default)]
pub struct Shape {
    pub points: Vec<Point>,
    /// Three points, and the number of the stuff, whose fraction tells one part from another, or how thick bark is.
    pub faces: Vec<([u32; 3], f32)>,
}

impl Shape {
    /// Of wood that never had a rind, or lost it.
    pub fn bare(mut self) -> Self {
        self.points.iter_mut().for_each(|p| p.on[1] = 1.);
        self
    }

    /// A sheet of `across` by `along` cells, each point told by where it lies in 0..1.
    pub fn sheet(
        stuff: Stuff,
        across: usize,
        along: usize,
        place: impl Fn(f32, f32) -> Vec3,
    ) -> Self {
        let mut points = Vec::with_capacity((across + 1) * (along + 1));
        for j in 0..=along {
            for i in 0..=across {
                let on = [i as f32 / across as f32, j as f32 / along as f32];
                points.push(Point {
                    at: place(on[0], on[1]),
                    normal: Vec3::ZERO,
                    on,
                });
            }
        }
        let mut faces = Vec::with_capacity(across * along * 2);
        for j in 0..along {
            for i in 0..across {
                let a = (j * (across + 1) + i) as u32;
                let c = a + across as u32 + 1;
                faces.push(([a, a + 1, c], stuff.told()));
                faces.push(([a + 1, c + 1, c], stuff.told()));
            }
        }
        let mut shape = Self { points, faces };
        shape.faces.retain(|(face, _)| {
            let [a, b, c] = face.map(|i| shape.points[i as usize].at);
            (b - a).cross(c - a).length_squared() > 1e-14
        });
        shape.round();
        shape
    }

    /// Normals as the faces around each point lie.
    pub fn round(&mut self) {
        for point in &mut self.points {
            point.normal = Vec3::ZERO;
        }
        for (face, _) in &self.faces {
            let [a, b, c] = face.map(|i| self.points[i as usize].at);
            let normal = (b - a).cross(c - a);
            for i in face {
                self.points[*i as usize].normal += normal;
            }
        }
        // A sheet that closes on itself has its first and last column, or all of a row, in the same place.
        let ends = |point: &Point| point.on.iter().any(|on| *on == 0. || *on == 1.);
        let mut seams: HashMap<[i32; 3], Vec3> = HashMap::new();
        for point in self.points.iter().filter(|point| ends(point)) {
            *seams.entry(point.place()).or_default() += point.normal;
        }
        for point in &mut self.points {
            if ends(point) {
                point.normal = seams[&point.place()];
            }
            point.normal = point.normal.normalize_or_zero();
        }
    }

    /// A tube along `spine`, whose points tell their middle and radius; `rough` moves its skin in
    /// or out, told by the turn and the way along.
    pub fn tube(
        stuff: Stuff,
        around: usize,
        along: usize,
        spine: impl Fn(f32) -> (Vec3, f32),
        rough: impl Fn(f32, f32) -> f32,
    ) -> Self {
        let frames: Vec<_> = (0..=along)
            .map(|j| {
                let v = j as f32 / along as f32;
                let ahead =
                    (spine((v + 0.01).min(1.)).0 - spine((v - 0.01).max(0.)).0).normalize_or_zero();
                let side = ahead.cross(if ahead.y.abs() < 0.9 {
                    Vec3::Y
                } else {
                    Vec3::X
                });
                let side = side.normalize_or_zero();
                (spine(v), side, ahead.cross(side))
            })
            .collect();
        Self::sheet(stuff, around, along, |u, v| {
            let ((middle, radius), side, up) = frames[(v * along as f32).round() as usize];
            let (sin, cos) = (u.fract() * TAU).sin_cos();
            middle + (side * cos + up * sin) * (radius + rough(u.fract(), v))
        })
    }

    /// Turned on a lathe: the outline tells the distance from the axis and the height.
    pub fn lathe(
        stuff: Stuff,
        around: usize,
        along: usize,
        outline: impl Fn(f32) -> (f32, f32),
        bend: impl Fn(Vec3, f32, f32) -> Vec3,
    ) -> Self {
        Self::sheet(stuff, around, along, |u, v| {
            let (radius, height) = outline(v);
            let (sin, cos) = (u.fract() * TAU).sin_cos();
            bend(vec3(radius * cos, height, -radius * sin), u.fract(), v)
        })
    }

    /// A ball of so many cuts, its points moved out by `swell`.
    pub fn ball(stuff: Stuff, cuts: usize, swell: impl Fn(Vec3) -> f32) -> Self {
        Self::lathe(
            stuff,
            cuts * 2,
            cuts,
            |v| {
                let (sin, cos) = (v * TAU * 0.5).sin_cos();
                (sin, -cos)
            },
            |p, _, _| p * swell(p),
        )
    }

    pub fn add(&mut self, other: &Shape, placed: Mat4) {
        let first = self.points.len() as u32;
        let turned = placed.inverse().transpose();
        self.points.extend(other.points.iter().map(|point| Point {
            at: placed.transform_point3(point.at),
            normal: turned.transform_vector3(point.normal).normalize_or_zero(),
            on: point.on,
        }));
        let flipped = placed.determinant() < 0.;
        self.faces
            .extend(other.faces.iter().map(|([a, b, c], stuff)| {
                let face = if flipped { [*a, *c, *b] } else { [*a, *b, *c] };
                (face.map(|i| i + first), *stuff)
            }));
    }

    /// Each part of a patch gets a number of its own, in 0..1.
    pub fn numbered(mut self, number: f32) -> Self {
        for (_, stuff) in &mut self.faces {
            *stuff = stuff.floor() + 0.4 * number.fract();
        }
        self
    }

    pub fn moved(mut self, by: impl Fn(Vec3) -> Vec3) -> Self {
        for point in &mut self.points {
            point.at = by(point.at);
        }
        self
    }

    /// What of this is where `keep` is over 0, cut clean along where it is 0. Its new normals are as
    /// long as the way between two makes them.
    pub fn cut(&self, keep: impl Fn(&Point) -> f32) -> Self {
        let kept: Vec<f32> = self.points.iter().map(keep).collect();
        let mut points = self.points.clone();
        let mut faces = Vec::new();
        let mut between: HashMap<(u32, u32), u32> = HashMap::new();
        for (face, stuff) in &self.faces {
            let mut rest: Vec<u32> = Vec::new();
            for i in 0..3 {
                let (a, b) = (face[i], face[(i + 1) % 3]);
                let (over, under) = (kept[a as usize], kept[b as usize]);
                if over > 0. {
                    rest.push(a);
                }
                if (over > 0.) != (under > 0.) {
                    let edge = (a.min(b), a.max(b));
                    rest.push(*between.entry(edge).or_insert_with(|| {
                        let (p, q) = (points[a as usize], points[b as usize]);
                        let t = over / (over - under);
                        points.push(Point {
                            at: p.at.lerp(q.at, t),
                            normal: p.normal.lerp(q.normal, t),
                            on: [0, 1].map(|i| p.on[i] + (q.on[i] - p.on[i]) * t),
                        });
                        points.len() as u32 - 1
                    }));
                }
            }
            faces.extend((2..rest.len()).map(|i| ([rest[0], rest[i - 1], rest[i]], *stuff)));
        }
        // No point is left that no face has.
        let mut left = Vec::new();
        let mut number = vec![None; points.len()];
        for i in faces.iter_mut().flat_map(|(face, _)| face) {
            let was = *i as usize;
            *i = *number[was].get_or_insert_with(|| {
                left.push(points[was]);
                left.len() as u32 - 1
            });
        }
        Self {
            points: left,
            faces,
        }
    }

    /// Evens out dents and bumps, and its rim only along itself.
    fn relax(&mut self, times: usize) {
        // A sheet that closes on itself has points in one place, which stay together.
        let mut first = HashMap::new();
        let one: Vec<u32> = (self.points.iter().zip(0..))
            .map(|(point, i)| *first.entry(point.place()).or_insert(i))
            .collect();
        let mut edges: BTreeMap<(u32, u32), i32> = BTreeMap::new();
        for (face, _) in &self.faces {
            let face = face.map(|i| one[i as usize]);
            if face[0] == face[1] || face[1] == face[2] || face[2] == face[0] {
                continue;
            }
            for i in 0..3 {
                let (a, b) = (face[i], face[(i + 1) % 3]);
                *edges.entry((a.min(b), a.max(b))).or_default() += 1;
            }
        }
        let mut rim = vec![false; self.points.len()];
        for ((a, b), _) in edges.iter().filter(|(_, sides)| **sides == 1) {
            rim[*a as usize] = true;
            rim[*b as usize] = true;
        }
        edges.retain(|(a, b), sides| *sides == 1 || !rim[*a as usize] || !rim[*b as usize]);
        for _ in 0..times {
            let mut round = vec![(Vec3::ZERO, 0.); self.points.len()];
            for (a, b) in edges.keys() {
                for (i, j) in [(*a as usize, *b as usize), (*b as usize, *a as usize)] {
                    if !rim[i] || rim[j] {
                        round[i] = (round[i].0 + self.points[j].at, round[i].1 + 1.);
                    }
                }
            }
            for (point, (sum, many)) in self.points.iter_mut().zip(round) {
                if many > 0. {
                    point.at = point.at.lerp(sum / many, 0.6);
                }
            }
        }
        for (i, one) in one.into_iter().enumerate() {
            self.points[i].at = self.points[one as usize].at;
        }
    }

    /// The snow that lies on this: the faces no steeper than that, raised by about so much.
    pub fn snowed(&self, thick: f32, level: f32) -> Self {
        // Where it can lie is told by the large shape, or its rim would follow every dent.
        let mut under = self.clone();
        under.relax(10);
        under.round();
        let mut snow = under.cut(|point| point.normal.y - level);
        for (_, stuff) in &mut snow.faces {
            *stuff = Stuff::Snow.told();
        }
        let wave = 0.9 / thick.sqrt();
        for point in &mut snow.points {
            // Its lip is round and soon clears the dents beneath, or those would fray it.
            let flat = ((point.normal.y - level - 0.01) / 0.24).clamp(0., 1.);
            let (x, z) = (point.at.x * wave, point.at.z * wave);
            let much = 0.75 + 0.5 * noise(x + 7., z);
            point.at.y += thick * much * flat * (2. - flat) - 0.15 * thick * (1. - flat);
        }
        // It bridges what is small under it, and only its rim keeps to that.
        snow.relax(12);
        snow.round();
        snow
    }
}
