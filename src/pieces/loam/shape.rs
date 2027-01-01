//! Shapes made of triangles, and how to grow them.
use lull::noise::noise;
use macroquad::prelude::{vec3, Mat4, Vec3};
use std::collections::HashMap;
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
        // A sheet that closes on itself has its first and last column in the same place.
        let ends = |point: &Point| point.on[0] == 0. || point.on[0] == 1.;
        let place = |point: &Point| point.at.to_array().map(|x| (x * 4096.).round() as i32);
        let mut seams: HashMap<[i32; 3], Vec3> = HashMap::new();
        for point in self.points.iter().filter(|point| ends(point)) {
            *seams.entry(place(point)).or_default() += point.normal;
        }
        for point in &mut self.points {
            if ends(point) {
                point.normal = seams[&place(point)];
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
    fn cut(&self, keep: impl Fn(&Point) -> f32) -> Self {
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
        Self { points, faces }
    }

    /// The snow that lies on this: the faces no steeper than that, raised by about so much.
    pub fn snowed(&self, thick: f32, level: f32) -> Self {
        let mut snow = self.cut(|point| point.normal.y - level);
        for (_, stuff) in &mut snow.faces {
            *stuff = Stuff::Snow.told();
        }
        let wave = 0.9 / thick.sqrt();
        for point in &mut snow.points {
            let flat = ((point.normal.y - level - 0.01) / 0.5).clamp(0., 1.);
            let (x, z) = (point.at.x * wave, point.at.z * wave);
            let much = 0.75 + 0.5 * noise(x + 7., z);
            point.at.y += thick * much * flat * (2. - flat) - 0.012;
        }
        snow.round();
        snow
    }

    /// The same with the hole in the middle of its top filled.
    pub fn stopped(mut self) -> Self {
        let top = self.points.iter().map(|p| p.at.y).fold(f32::MIN, f32::max);
        let wide = self
            .points
            .iter()
            .map(|p| p.at.x.hypot(p.at.z))
            .fold(0., f32::max);
        let out = |p: Vec3| p.x.hypot(p.z) / wide.max(1e-3);
        let above = |p: Vec3| p.y > top - 0.5 * wide;
        // The dome goes on over it as it curves around it.
        let around: Vec<f32> = (self.points.iter())
            .filter(|p| above(p.at) && (0.38..0.50).contains(&out(p.at)))
            .map(|p| p.at.y)
            .collect();
        let shoulder = around.iter().sum::<f32>() / around.len().max(1) as f32;
        for point in &mut self.points {
            let out = out(point.at);
            if out < 0.44 && above(point.at) {
                let dome = shoulder + wide * 0.40 * (0.44 * 0.44 - out * out);
                point.at.y = point.at.y.max(dome);
            }
        }
        self.round();
        self
    }
}
