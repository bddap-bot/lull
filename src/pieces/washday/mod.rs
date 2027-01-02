mod sound;

use crate::gpu::{self, uniforms, Canvas, Mesh, Program, Shader};
use crate::slowly::slowly;
use lull::noise::{hash, mix};
use lull::washday_brush::{turns, winds};
use lull::washday_cloth::{Cut, Sheet, Washing, MEND, SHEETS, STEPS};
use lull::washday_grass::{self as grass, Yard};
use lull::washday_state::{Air, Light, EARLY, HOUR, MET, SLOW, WAY};
use macroquad::experimental::coroutines::{start_coroutine, Coroutine};
use macroquad::miniquad::*;
use macroquad::prelude::{
    draw_rectangle, get_internal_gl, screen_height, screen_width, vec3, Color, Mat4, Vec3,
};
use sound::Sound;

const EYE: Vec3 = vec3(0., 0.32, 0.);
/// Radians the eye looks up, and how much it takes in from the bottom to the top.
const UP: f32 = 0.205;
const TAKES_IN: f32 = 0.873;
/// No narrower than this many times as wide as tall: a phone held upright sees less of the grass, not less
/// of the sheets.
const NARROWEST: f32 = 1.05;

const SCENE: [(&str, UniformType); 9] = [
    ("View", UniformType::Mat4),
    ("Eye", UniformType::Float3),
    ("Sun", UniformType::Float3),
    ("Gold", UniformType::Float3),
    ("Blue", UniformType::Float3),
    ("Arch", UniformType::Float3),
    ("Hem", UniformType::Float4),
    ("Swing", UniformType::Float4),
    ("Slant", UniformType::Float4),
];
const SCENE_FLOATS: usize = 16 + 15 + 12;
/// What bends the grass.
const BLOWN: [(&str, UniformType); 2] =
    [("Turns", UniformType::Float3), ("Wind", UniformType::Mat4)];
const BLOWN_FLOATS: usize = 3 + 16;
const SHEET: [(&str, UniformType); 3] = [
    ("Plane", UniformType::Float4),
    ("Across", UniformType::Float4),
    ("Cloth", UniformType::Float4),
];
const SHEET_FLOATS: usize = 12;
const SHADE: u32 = 1024;
/// The ring, in hundreds of kilometres: its radius, how high the walls stand, and how far off the one is
/// over which the light comes. And the radians by which it turns to the right of straight ahead.
const RING: f32 = 10.;
const WALL: f32 = 1.;
const LIGHTWARD: f32 = 3.2;
const TURNED: f32 = 0.611;
const PARTS: usize = 7;

fn over(source: BlendFactor, target: BlendFactor) -> Option<BlendState> {
    Some(BlendState::new(Equation::Add, source, target))
}

/// The light of the moment, as the shaders are told of it.
struct Lit {
    sun: Vec3,
    gold: Vec3,
    blue: Vec3,
    arch: Vec3,
    hour: [f32; 4],
}

/// How high the rim of the wall stands over the yard, this far round from the way the ring turns.
fn rim(aside: f32) -> f32 {
    let off = LIGHTWARD / aside.sin();
    let high = RING - ((RING - WALL).powi(2) - (off * aside.cos()).powi(2)).sqrt();
    (high / off).atan()
}

/// What the shaders and the rest must agree on.
fn numbers() -> String {
    let [near, far] = &SHEETS;
    let slope = (near.to.z - near.from.z) / (near.to.x - near.from.x);
    let cells = |gone: usize, points: usize| gone as f32 / (points - 1) as f32;
    let told: [(&str, &[f32]); 13] = [
        ("R", &[RING]),
        ("WALL", &[WALL]),
        ("LIGHTWARD", &[LIGHTWARD]),
        ("TURN", &[TURNED.sin(), 0., TURNED.cos()]),
        ("SHADE", &[SHADE as f32]),
        (
            "GONE",
            &[cells(far.gone.0, far.columns), cells(far.gone.1, far.rows)],
        ),
        // The near sheet's line: how far off where x is nothing, and how much more for each metre of it.
        ("LINE", &[near.depth(0.), slope]),
        (
            "SPAN",
            &[
                near.from.x,
                near.to.x - near.from.x,
                0.5 * (near.from.y + near.to.y),
            ],
        ),
        ("MEND", &MEND),
        ("WAY", &WAY),
        ("MET", &[MET]),
        ("SLOW", &[SLOW]),
        ("EARLY", &[EARLY]),
    ];
    let line = |(name, of): &(&str, &[f32])| {
        let list: Vec<String> = of.iter().map(|x| format!("{x:?}")).collect();
        let kind = ["float", "vec2", "vec3"][of.len() - 1];
        format!("const {kind} {name}={kind}({});\n", list.join(","))
    };
    told.iter().map(line).collect()
}

impl Lit {
    fn at(epoch: f64) -> Self {
        let light = Light::at(epoch);
        // From the way the ring turns toward the wall, and from straight ahead.
        let turned = 1.16 + light.aside;
        let left = turned - TURNED;
        let up =
            rim(turned) + 0.0174 * (2.4 * light.clear - 1.2 + 3.4 * (1. - light.low) * light.clear);
        let sun = vec3(-left.sin() * up.cos(), up.sin(), left.cos() * up.cos());
        let warm = vec3(1., mix(0.84, 0.66, light.low), mix(0.60, 0.30, light.low));
        let gold = warm * 4.6 * light.clear * mix(1., 0.80, light.low);
        let blue = vec3(0.50, 0.68, 0.98).lerp(vec3(0.20, 0.33, 0.66), light.dusk)
            * mix(0.92, 0.80, light.dusk);
        let arch = vec3(1., 0.76, 0.48) * mix(0.05, 0.20, light.dusk);
        let h = (epoch / HOUR).fract() as f32;
        Self {
            sun,
            gold,
            blue,
            arch,
            hour: [
                light.dusk,
                (26. * (epoch / 20_000. * std::f64::consts::TAU).sin()) as f32,
                light.low,
                ((h - 0.16) / 0.80).clamp(0., 1.),
            ],
        }
    }
}

struct Hung {
    mesh: Mesh,
    shade: Canvas,
    /// What grows there, which throws its shadow on it.
    grass: Mesh,
    /// Where those are among all of it.
    beside: Vec<usize>,
    vertices: Vec<f32>,
}

pub struct Washday {
    washing: Washing,
    hung: [Hung; 2],
    square: Mesh,
    grain: TextureId,
    weave: TextureId,
    weaving: Coroutine,
    /// Farthest first, and how far the cloth has each of it over.
    grass: Mesh,
    pushed: Vec<[f32; 2]>,
    things: Mesh,
    sky: Program,
    cloth: Program,
    shade: Program,
    cast: Program,
    blade: Program,
    thing: Program,
    glare: Program,
    epoch: f64,
    /// How far the picture has come out of the haze, and the seconds it has waited to.
    risen: f32,
    waited: f32,
    sound: Sound,
}

const SIDE: usize = 512;
/// What a wash leaves in cotton: slopes of its creases, the thickness of its threads, and noise.
async fn woven() -> Vec<u8> {
    let field = |x: i32, y: i32| -> f32 {
        // It repeats, being noise over a ring in each direction.
        let mut sum = 0.;
        let mut weight = 0.5;
        for octave in 0..5 {
            let cells = 6 << octave;
            let (u, v) = (
                x as f32 / SIDE as f32 * cells as f32,
                y as f32 / SIDE as f32 * cells as f32,
            );
            let (i, j) = (u.floor() as i32, v.floor() as i32);
            let (f, g) = (
                lull::noise::smooth(u - i as f32),
                lull::noise::smooth(v - j as f32),
            );
            let at =
                |i: i32, j: i32| hash(i.rem_euclid(cells) + 900 * octave, j.rem_euclid(cells) + 31);
            let value = mix(
                mix(at(i, j), at(i + 1, j), f),
                mix(at(i, j + 1), at(i + 1, j + 1), f),
                g,
            );
            // Creases are sharp on one side.
            sum += weight * (1. - (2. * value - 1.).abs()).powf(1.6);
            weight *= 0.52;
        }
        sum
    };
    let mut heights = Vec::with_capacity(SIDE * SIDE);
    for y in 0..SIDE as i32 {
        heights.extend((0..SIDE as i32).map(|x| field(x, y)));
        lull::rest().await;
    }
    let of = |x: usize, y: usize| heights[(y % SIDE) * SIDE + x % SIDE];
    let mut texels = Vec::with_capacity(SIDE * SIDE * 4);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let slope = |a: f32, b: f32| (127.5 + 127.5 * ((a - b) * 9.).clamp(-1., 1.)) as u8;
            texels.extend([
                slope(of(x + SIDE - 1, y), of(x + 1, y)),
                slope(of(x, y + SIDE - 1), of(x, y + 1)),
                (hash(x as i32 + 77, y as i32) * 255.) as u8,
                (hash(x as i32, y as i32 + 999) * 255.) as u8,
            ]);
        }
        lull::rest().await;
    }
    texels
}

impl super::Place for Washday {
    async fn open() -> Self {
        Self::new(crate::device_rate())
    }
    fn frame(&mut self, _: f64, heard: bool) {
        self.draw(macroquad::prelude::get_frame_time(), heard);
    }
    fn hush(&mut self) {
        self.sound.hush();
    }
}

/// What is made of wood, of wire and of cord.
#[derive(Default)]
struct Things {
    vertices: Vec<f32>,
    indices: Vec<u16>,
}
/// Floats to a vertex.
const SMALL: usize = 12;
#[derive(Clone, Copy)]
struct Stuff {
    tint: Vec3,
    /// From fresh wood, which is nothing, to wood long out in the rain. Less than nothing is not wood.
    weathered: f32,
}
const CORD: Stuff = Stuff {
    tint: vec3(0.42, 0.40, 0.36),
    weathered: -1.,
};
const STEEL: Stuff = Stuff {
    tint: vec3(0.30, 0.30, 0.31),
    weathered: -2.,
};
/// A cut through a rod: its middle, and half of it each way.
type Ring = (Vec3, Vec3, Vec3);
impl Things {
    /// A point of it, with how far round and along the wood it lies.
    fn vertex(&mut self, p: Vec3, n: Vec3, [round, along]: [f32; 2], of: Stuff) -> u16 {
        let place = vec3(round, along, of.weathered);
        for v in [p, n, of.tint, place] {
            self.vertices.extend(v.to_array());
        }
        (self.vertices.len() / SMALL - 1) as u16
    }
    /// Lofted through its rings and closed at both ends. The corners are rounder the smaller `square` is,
    /// and two would be a round one. No two with another `own` have the same grain.
    fn rod(&mut self, rings: &[Ring], sides: usize, square: f32, own: f32, of: Stuff) {
        let turn = |i: usize| (i as f32 / sides as f32 * std::f32::consts::TAU).sin_cos();
        let mut along = own;
        let mut before = rings[0].0;
        let mut last = None;
        for (middle, a, b) in rings {
            along += middle.distance(before);
            before = *middle;
            let mut round = own * 7.;
            let mut from = None;
            for i in 0..=sides {
                let (sin, cos) = turn(i);
                let far = (cos.abs().powf(square) + sin.abs().powf(square)).powf(-1. / square);
                let p = *middle + (*a * cos + *b * sin) * far;
                let steep = |x: f32| x.signum() * x.abs().powf(square - 1.);
                let n = a.normalize() * steep(cos) / a.length()
                    + b.normalize() * steep(sin) / b.length();
                round += from.map_or(0., |from: Vec3| from.distance(p));
                from = Some(p);
                let at = self.vertex(p, n.normalize(), [round, along], of);
                if let (Some(last), 1..) = (last, i) {
                    let under = last + i as u16;
                    self.indices
                        .extend([under - 1, under, at - 1, under, at, at - 1]);
                }
            }
            last = Some((self.vertices.len() / SMALL - sides - 1) as u16);
        }
        for (end, next) in [(0, 1), (rings.len() - 1, rings.len() - 2)] {
            let (middle, a, b) = rings[end];
            let n = (middle - rings[next].0).normalize();
            let hub = self.vertex(middle, n, [own, 0.], of);
            for i in 0..=sides {
                let (sin, cos) = turn(i);
                let far = (cos.abs().powf(square) + sin.abs().powf(square)).powf(-1. / square);
                let p = (a * cos + b * sin) * far;
                let at = self.vertex(middle + p, n, [own + p.length(), 0.], of);
                if i > 0 {
                    self.indices.extend([hub, at - 1, at]);
                }
            }
        }
    }
    /// A cord, seen as a ribbon that always faces the eye, and never thinner than a hair of the picture.
    fn cord(&mut self, points: &[Vec3], thick: f32) {
        let mut along = 0.;
        for pair in points.windows(2) {
            let way = pair[1] - pair[0];
            let n = ((EYE - pair[0]).normalize() + vec3(0., 0.6, 0.)).normalize();
            let mut corners = [0; 4];
            for (k, p) in pair.iter().enumerate() {
                let off = *p - EYE;
                let side = way.cross(off).normalize() * (0.5 * thick).max(0.00045 * off.length());
                corners[2 * k] = self.vertex(*p - side, n, [0., along], CORD);
                corners[2 * k + 1] = self.vertex(*p + side, n, [1., along], CORD);
                along += way.length();
            }
            along -= way.length();
            let [a, b, c, d] = corners;
            self.indices.extend([a, c, d, a, d, b]);
        }
    }

    /// Two slats and a spring. The jaws are where it holds on, and they are drawn down the way it is pulled.
    fn peg(&mut self, at: Vec3, along: Vec3, down: Vec3, own: f32) {
        let through = along.cross(down).normalize();
        let along = down.cross(through);
        // How far from the tip of the jaws, where a slat ends inside and outside, and how wide it is.
        const SLAT: [[f32; 4]; 8] = [
            [0.000, 0.0006, 0.0030, 0.0042],
            [0.004, 0.0006, 0.0054, 0.0054],
            [0.016, 0.0006, 0.0066, 0.0058],
            [0.022, 0.0024, 0.0068, 0.0058],
            [0.036, 0.0012, 0.0076, 0.0058],
            [0.052, 0.0036, 0.0088, 0.0058],
            [0.076, 0.0070, 0.0106, 0.0054],
            [0.081, 0.0078, 0.0098, 0.0040],
        ];
        let tip = at + down * 0.020;
        let old = hash((own * 91.) as i32, 5);
        let wood = Stuff {
            tint: vec3(0.54, 0.41, 0.27).lerp(vec3(0.40, 0.36, 0.31), old),
            weathered: 0.25 + 0.3 * old,
        };
        for side in [-1., 1.] {
            let ring = |[up, inside, outside, wide]: [f32; 4]| {
                let middle = tip - down * up + through * side * 0.5 * (inside + outside);
                (middle, along * wide, through * 0.5 * (outside - inside))
            };
            self.rod(&SLAT.map(ring), 8, 3.5, own + side, wood);
            // The spring comes round over the back of the slat.
            for up in [0.031, 0.041] {
                let wire = tip - down * up + through * side * 0.0082;
                self.wire(wire - along * 0.0066, wire + along * 0.0066, 0.0011);
            }
        }
        let coil = tip - down * 0.036;
        self.wire(coil - along * 0.0076, coil + along * 0.0076, 0.0034);
    }
    /// A straight piece of steel, or a bolt.
    fn wire(&mut self, from: Vec3, to: Vec3, thick: f32) {
        let a = (to - from).any_orthogonal_vector().normalize() * thick;
        let b = (to - from).cross(a).normalize() * thick;
        self.rod(&[(from, a, b), (to, a, b)], 6, 2., 0., STEEL);
    }
}

/// The post stands here, its arm is so high, and reaches so far to either side.
const POST: Vec3 = vec3(3.34, 0., 4.18);
const ARM: f32 = 2.13;
const REACH: f32 = 0.50;
/// Metres the post gives for each part of a line's pull.
const GIVES: f32 = 1.8e-6;

/// The lines, the pegs and the post.
fn small(washing: &Washing, share: f32) -> Things {
    let mut things = Things::default();
    let lines = washing
        .sheets
        .each_ref()
        .map(|sheet| (sheet, sheet.line.between(share)));
    let gives = lines
        .iter()
        .map(|(sheet, points)| sheet.line.hauls(points) * GIVES)
        .sum::<Vec3>()
        * vec3(1., 0., 1.);
    for (sheet, mut points) in lines {
        let (line, own) = (&sheet.line, sheet.cut.own);
        for (i, point) in points.iter_mut().enumerate() {
            *point += gives * line.beyond(i);
        }
        let along = (sheet.cut.line[1] - sheet.cut.line[0]).normalize();
        // No one pins them all alike.
        let turned = |i: usize, down: Vec3| {
            let by = |k: i32| hash(i as i32 + 17 * k, own as i32) - 0.5;
            let turn = 1.1 * by(1);
            let side = along * turn.cos() + along.cross(Vec3::Y) * turn.sin();
            (side, (down + along * 0.14 * by(2)).normalize())
        };
        for (i, pull) in line.pegged.iter().zip(sheet.pulls(share)) {
            let (side, down) = turned(*i, pull);
            things.peg(points[*i], side, down, own + *i as f32);
        }
        for i in &line.spare {
            // One that holds nothing stands on the line, and leans as the line is carried off.
            let (side, down) = turned(*i, Vec3::NEG_Y + line.aside(points[*i]) * 7.);
            things.peg(points[*i], side, down, own + *i as f32);
        }
        // Wound round the arm, and what is left over hangs down.
        let end = points[points.len() - 1];
        let arm = vec3(end.x, ARM + gives.y, end.z);
        let wound = |i: i32| {
            let (sin, cos) = (i as f32 * 0.7).sin_cos();
            let far = (cos.powi(4) + sin.powi(4)).powf(-0.25);
            arm + vec3(-0.032 * cos * far, 0.041 * sin * far, 0.0012 * i as f32)
        };
        points.extend((1..32).map(wound));
        let loose = points[points.len() - 1];
        let swung = line.aside(points[line.spare[0]]) * 1.5;
        points.extend([0.3, 0.6, 1.].map(|t: f32| {
            loose + vec3(-0.012 * t, -0.17 * t, 0.014 * (t * 5. + own).sin()) + swung * t * t
        }));
        things.cord(&points, 0.0045);
    }

    let wood = Stuff {
        tint: vec3(0.40, 0.35, 0.29),
        weathered: 1.,
    };
    let (x, z) = (Vec3::X, Vec3::Z);
    // It was never quite straight, and bends from the ground up.
    let stands = |y: f32| {
        let t = y / ARM;
        POST + vec3(0.016 * (t * 2.2).sin(), y, -0.012 * (t * 2.9).sin()) + gives * t * t
    };
    let upright = [0., 0.22, 0.5, 0.8, 1.1, 1.4, 1.7, 1.98, 2.245, 2.27, 2.28].map(|y: f32| {
        let worn = 1. + 0.07 * (hash((y * 100.) as i32, 3) - 0.5);
        let half = (0.050 - 0.0045 * y)
            * worn
            * if y > 2.275 {
                0.5
            } else if y > 2.26 {
                0.86
            } else {
                1.
            };
        (stands(y), x * half, z * half)
    });
    things.rod(&upright, 20, 5., 0., wood);
    let top = stands(ARM);
    let arm = [-1., -0.985, -0.7, -0.35, 0., 0.35, 0.7, 0.985, 1.].map(|t: f32| {
        let worn = if t.abs() > 0.99 {
            0.72
        } else {
            1. - 0.06 * t.abs()
        };
        let droops = vec3(0., -0.006 * t * t, REACH * t);
        (top + droops, x * 0.030 * worn, Vec3::Y * 0.038 * worn)
    });
    things.rod(&arm, 16, 5., 3., wood);
    for side in [-1., 1.] {
        let (low, high) = (
            stands(1.68) + z * side * 0.03,
            top + vec3(0., -0.02, side * 0.34),
        );
        let way = (high - low).normalize();
        let across = way.cross(x) * 0.021;
        let strut = [0., 0.5, 1.].map(|t| (low.lerp(high, t), x * 0.017, across));
        things.rod(&strut, 12, 5., 5. + side, wood);
        let bolt = high - way * 0.055 - x * 0.016;
        things.wire(bolt, bolt - x * 0.012, 0.0075);
    }
    let bolt = top - x * 0.036;
    things.wire(bolt, bolt - x * 0.016, 0.010);
    things
}

impl Washday {
    fn new(sound_rate: u32) -> Self {
        let common = &(numbers() + include_str!("common.glsl"));
        let on = include_str!("sheet.glsl");
        let blade = include_str!("blade.glsl");
        let with =
            |parts: &[&str]| format!("#version 100\nprecision highp float;\n{}", parts.concat());
        let cotton = [
            VertexAttribute::new("position", VertexFormat::Float3),
            VertexAttribute::new("normal", VertexFormat::Float3),
            VertexAttribute::new("place", VertexFormat::Float4),
        ];
        let tinted = [
            cotton[0].clone(),
            cotton[1].clone(),
            VertexAttribute::new("tint", VertexFormat::Float3),
            VertexAttribute::new("place", VertexFormat::Float3),
        ];
        let stem = [
            VertexAttribute::new("position", VertexFormat::Float2),
            VertexAttribute::with_buffer("root", VertexFormat::Float4, 1),
            VertexAttribute::with_buffer("kind", VertexFormat::Float4, 1),
            VertexAttribute::with_buffer("push", VertexFormat::Float2, 2),
        ];
        let flat = [VertexAttribute::new("position", VertexFormat::Float2)];
        let solid = PipelineParams {
            depth_test: Comparison::LessOrEqual,
            depth_write: true,
            ..Default::default()
        };
        let sum = PipelineParams {
            color_blend: over(BlendFactor::One, BlendFactor::One),
            ..Default::default()
        };
        // The page shows through a canvas whose alpha is not whole.
        let kept = over(BlendFactor::Zero, BlendFactor::One);
        let program = |vertex: &str,
                       fragment: &str,
                       attributes: &[VertexAttribute],
                       uniforms: &[(&str, UniformType)],
                       textures: &[&str],
                       params: PipelineParams| {
            Program::new(Shader {
                vertex,
                fragment,
                attributes,
                instanced: attributes
                    .iter()
                    .any(|attribute| attribute.buffer_index > 0),
                uniforms,
                textures,
                params,
            })
        };
        let yard = Yard::grown();
        let (strip, strips) = grass::strip(PARTS);
        let grown = |stems: &[grass::Stem]| {
            let mesh = Mesh::new(&strip, &strips)
                .with_instances(stems.as_flattened().len())
                .with_instances(2 * stems.len());
            mesh.place(stems.as_flattened());
            mesh
        };
        let tall = yard.tall();
        let hung = [0, 1].map(|i| {
            let cut = &SHEETS[i];
            let sheet = Sheet::new(cut);
            let mut vertices = vec![];
            sheet.vertices(1., &mut vertices);
            Hung {
                mesh: Mesh::moving(vertices.len(), &sheet.indices()),
                shade: Canvas::new((SHADE, SHADE), FilterMode::Linear, false),
                grass: grown(&tall[i]),
                beside: yard.beside[i].clone(),
                vertices,
            }
        });
        let epoch = crate::wall_time();
        let washing = Washing::new(epoch, tall);
        let things = small(&washing, 1.);
        let weave = gpu::texture(
            (SIDE as u32, SIDE as u32),
            &vec![128; SIDE * SIDE * 4],
            FilterMode::Linear,
            TextureWrap::Repeat,
        );
        Self {
            washing,
            hung,
            square: Mesh::square(),
            grain: gpu::texture(
                (256, 256),
                &lull::noise::grain(),
                FilterMode::Linear,
                TextureWrap::Repeat,
            ),
            weave,
            // The yard does not wait for it, or a slow device would show nothing meanwhile.
            weaving: start_coroutine(async move {
                gpu::update(weave, &slowly(0.3, woven()).await);
            }),
            grass: grown(&yard.stems),
            pushed: vec![[0.; 2]; yard.stems.len()],
            things: Mesh::moving(things.vertices.len(), &things.indices),
            sky: program(
                &with(&[include_str!("sky.vert")]),
                &with(&[common, include_str!("sky.frag")]),
                &flat,
                &[
                    &SCENE[..],
                    &[("Hour", UniformType::Float4), ("Back", UniformType::Mat4)],
                ]
                .concat(),
                &["Grain"],
                solid,
            ),
            cloth: program(
                &with(&[common, include_str!("cloth.vert")]),
                &with(&[common, on, include_str!("cloth.frag")]),
                &cotton,
                &[&SCENE[..], &SHEET].concat(),
                &["Shade", "Weave"],
                solid,
            ),
            shade: program(
                &with(&[common, on, include_str!("shade.vert")]),
                &with(&[include_str!("shade.frag")]),
                &cotton,
                &[&SCENE[..], &SHEET].concat(),
                &[],
                sum,
            ),
            cast: program(
                &with(&[common, blade, on, include_str!("cast.vert")]),
                &with(&[include_str!("cast.frag")]),
                &stem,
                &[&SCENE[..], &BLOWN, &SHEET].concat(),
                &[],
                sum,
            ),
            blade: program(
                &with(&[common, blade, include_str!("blade.vert")]),
                &with(&[common, include_str!("blade.frag")]),
                &stem,
                &[&SCENE[..], &BLOWN].concat(),
                &[],
                PipelineParams {
                    depth_test: Comparison::LessOrEqual,
                    depth_write: true,
                    color_blend: over(
                        BlendFactor::Value(BlendValue::SourceAlpha),
                        BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                    ),
                    alpha_blend: kept,
                    ..Default::default()
                },
            ),
            thing: program(
                &with(&[common, include_str!("thing.vert")]),
                &with(&[common, include_str!("thing.frag")]),
                &tinted,
                &SCENE,
                &["Grain"],
                solid,
            ),
            glare: program(
                &with(&[include_str!("sky.vert")]),
                &with(&[common, include_str!("glare.frag")]),
                &flat,
                &[&SCENE[..], &[("Back", UniformType::Mat4)]].concat(),
                &[],
                PipelineParams {
                    alpha_blend: kept,
                    ..sum
                },
            ),
            epoch,
            risen: 0.,
            waited: 0.,
            sound: Sound::new(sound_rate),
        }
    }

    fn sheet(cut: &Cut, dot: f32) -> [f32; SHEET_FLOATS] {
        let way = cut.to - cut.from;
        uniforms(&[
            &cut.from.to_array(),
            &[way.length()],
            &way.normalize().to_array(),
            &[dot],
            &[cut.wide, cut.tall, cut.dense, (cut.gone.0 > 0) as u8 as f32],
        ])
    }

    pub fn draw(&mut self, took: f32, heard: bool) {
        // What frames take is steadier than what the clock says, and the clock is right in the end.
        let wall = crate::wall_time();
        self.epoch += took.clamp(0., 0.25) as f64;
        let off = wall - self.epoch;
        // It never goes back by itself.
        let most = 0.5 * took as f64;
        self.epoch += if off.abs() > 0.4 {
            off
        } else {
            (off * 0.04).clamp(-most, most)
        };
        // A slow device's frame may itself take seconds, but none goes back.
        if !(-2. ..=5.).contains(&off) {
            (self.risen, self.waited) = (0., 0.);
        }
        let epoch = self.epoch;
        let air = Air::at(epoch);
        self.sound.frame(epoch, &air, took, heard);

        // A device too slow to step them in time still shows them, a little behind.
        let steps = if self.risen > 0. {
            8 + (took * STEPS as f32) as usize
        } else {
            36
        };
        let share = self.washing.follow(epoch, steps.min(36));
        self.waited += took.clamp(0., 0.25);
        let whole = share.is_some() && self.weaving.is_done();
        if whole || self.risen > 0. || self.waited > 2. {
            self.risen = (self.risen + took.clamp(0., 0.25) / 2.2).min(1.);
        }
        let share = share.unwrap_or(1.);

        let (w, h) = window::screen_size();
        let aspect = w / h;
        let half = (0.5 * TAKES_IN).tan() * (NARROWEST / aspect).max(1.).sqrt();
        let dot = 2. * half / h;
        // An upright screen has more above and below, and there is more to see above.
        let up = UP + 0.16 * (1. - aspect).clamp(0., 0.6);
        let ahead = vec3(0., up.sin(), up.cos());
        let flat = Mat4::perspective_lh(2. * half.atan(), aspect, 0.15, 400.);
        let view = flat * Mat4::look_to_lh(EYE, ahead, Vec3::Y);
        let back = view.inverse();
        let lit = Lit::at(epoch);
        let [scene, other] = self
            .washing
            .sheets
            .each_ref()
            .map(|sheet| -> [f32; SCENE_FLOATS] {
                uniforms(&[
                    &view.to_cols_array(),
                    &EYE.to_array(),
                    &lit.sun.to_array(),
                    &lit.gold.to_array(),
                    &lit.blue.to_array(),
                    &lit.arch.to_array(),
                    sheet.hangs::<4>(share).as_flattened(),
                ])
            });
        // The grass keeps to the cloth, where that is still behind.
        let felt = epoch.min(self.washing.reached());
        let blown: [f32; BLOWN_FLOATS] = uniforms(&[&turns(felt), &winds(&Air::at(felt))]);

        gpu::flush();
        for (((sheet, grass), hung), scene) in (self.washing.sheets.iter())
            .zip(&self.washing.grass)
            .zip(&mut self.hung)
            .zip([&scene, &other])
        {
            let pushed: Vec<[f32; 2]> = grass.pushed(sheet.cut, share).collect();
            hung.grass.place_in(1, pushed.as_flattened());
            for (i, push) in hung.beside.iter().zip(pushed) {
                self.pushed[*i] = push;
            }
            sheet.vertices(share, &mut hung.vertices);
            hung.mesh.lay(&hung.vertices);
            let own = Self::sheet(sheet.cut, dot);
            hung.shade.begin(Some([0.; 4]));
            let told: [f32; SCENE_FLOATS + SHEET_FLOATS] = uniforms(&[scene, &own]);
            self.shade.draw(&hung.mesh, &[], &told, 1);
            let told: [f32; SCENE_FLOATS + BLOWN_FLOATS + SHEET_FLOATS] =
                uniforms(&[scene, &blown, &own]);
            self.cast.draw(&hung.grass, &[], &told, hung.beside.len());
            gpu::end();
        }
        self.grass.place_in(1, self.pushed.as_flattened());
        self.things.lay(&small(&self.washing, share).vertices);

        gpu::begin_screen((w as u32, h as u32));
        unsafe { get_internal_gl() }
            .quad_context
            .clear(None, Some(1.), None);
        self.thing.draw(&self.things, &[self.grain], &scene, 1);
        for (cut, hung) in SHEETS.iter().zip(&self.hung) {
            let told: [f32; SCENE_FLOATS + SHEET_FLOATS] =
                uniforms(&[&scene, &Self::sheet(cut, dot)]);
            self.cloth
                .draw(&hung.mesh, &[hung.shade.texture, self.weave], &told, 1);
        }
        // Only where nothing has come before it, for it is most of the work.
        let told: [f32; SCENE_FLOATS + 20] = uniforms(&[&scene, &lit.hour, &back.to_cols_array()]);
        self.sky.draw(&self.square, &[self.grain], &told, 1);
        let told: [f32; SCENE_FLOATS + BLOWN_FLOATS] = uniforms(&[&scene, &blown]);
        // They stand in order, and what is soft of one would hide what shows through it.
        gpu::leaving_depth(|| self.blade.draw(&self.grass, &[], &told, self.pushed.len()));

        let told: [f32; SCENE_FLOATS + 16] = uniforms(&[&scene, &back.to_cols_array()]);
        self.glare.draw(&self.square, &[], &told, 1);
        gpu::end();

        if self.risen < 1. {
            // The yard shows through from the first frame, while the sheets settle.
            let haze = 0.6 * (1. - lull::noise::smooth(self.risen));
            draw_rectangle(
                0.,
                0.,
                screen_width(),
                screen_height(),
                Color::new(0.30, 0.34, 0.40, haze),
            );
        }
    }
}
