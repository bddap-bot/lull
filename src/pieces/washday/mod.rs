mod grass;
mod sound;

use crate::gpu::{self, uniforms, Canvas, Mesh, Program, Shader};
use crate::slowly::slowly;
use lull::noise::{hash, mix};
use lull::washday_cloth::{Cut, Sheet, Washing, SHEETS, STEPS};
use lull::washday_state::{Air, Light, HOUR, MET, SLOW, WAY};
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

const SCENE: [(&str, UniformType); 7] = [
    ("View", UniformType::Mat4),
    ("Eye", UniformType::Float3),
    ("Sun", UniformType::Float3),
    ("Gold", UniformType::Float3),
    ("Blue", UniformType::Float3),
    ("Arch", UniformType::Float3),
    ("Hem", UniformType::Float4),
];
const SCENE_FLOATS: usize = 16 + 15 + 4;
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
/// The wind is told from so many seconds before it meets the near sheet.
const EARLY: f32 = 3.;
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
    let told: [(&str, &[f32]); 12] = [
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
    cast: Mesh,
    casts: usize,
    vertices: Vec<f32>,
}

pub struct Washday {
    washing: Washing,
    hung: [Hung; 2],
    square: Mesh,
    grain: TextureId,
    weave: TextureId,
    weaving: Coroutine,
    stems: Mesh,
    stand: usize,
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

/// A box or a ribbon among the small things.
#[derive(Default)]
struct Things {
    vertices: Vec<f32>,
}
/// Floats to a vertex.
const SMALL: usize = 9;
impl Things {
    fn vertex(&mut self, p: Vec3, n: Vec3, tint: Vec3) {
        for v in [p, n, tint] {
            self.vertices.extend(v.to_array());
        }
    }
    fn face(&mut self, corners: [Vec3; 4], n: Vec3, tint: Vec3) {
        for i in [0, 1, 2, 0, 2, 3] {
            self.vertex(corners[i], n, tint);
        }
    }
    fn block(&mut self, middle: Vec3, axes: [Vec3; 3], tint: Vec3) {
        for k in 0..3 {
            let (a, b, c) = (axes[k], axes[(k + 1) % 3], axes[(k + 2) % 3]);
            for side in [-1., 1.] {
                let m = middle + a * side;
                self.face(
                    [m - b - c, m + b - c, m + b + c, m - b + c],
                    a.normalize() * side,
                    tint,
                );
            }
        }
    }
    /// A cord, seen as a ribbon that always faces the eye, and never thinner than a hair of the picture.
    fn cord(&mut self, points: &[Vec3], thick: f32, tint: Vec3) {
        for pair in points.windows(2) {
            let along = pair[1] - pair[0];
            let side = |p: Vec3| {
                along.cross(p - EYE).normalize() * (0.5 * thick).max(0.00045 * (p - EYE).length())
            };
            let (a, b) = (side(pair[0]), side(pair[1]));
            let n = (EYE - pair[0]).normalize();
            self.face(
                [pair[0] - a, pair[1] - b, pair[1] + b, pair[0] + a],
                (n + vec3(0., 0.6, 0.)).normalize(),
                tint,
            );
        }
    }
}

/// The line, the pegs and the post.
fn small(washing: &Washing, share: f32) -> Vec<f32> {
    let mut things = Things::default();
    let (cord, wood) = (vec3(0.42, 0.40, 0.36), vec3(0.46, 0.36, 0.25));
    let (grey, post) = (vec3(0.30, 0.28, 0.25), vec3(3.34, 0., 4.18));
    for sheet in &washing.sheets {
        let [left, right] = sheet.cut.line;
        let pegs = sheet.pegs(share);
        let mut points = vec![left];
        points.extend(&pegs);
        // Bare line sags under nothing but itself.
        let last = pegs[pegs.len() - 1];
        for i in 1..=14 {
            let t = i as f32 / 14.;
            points.push(last.lerp(right, t) - vec3(0., 0.10 * t * (1. - t), 0.));
        }
        things.cord(&points, 0.0045, cord);
        let spare = sheet.cut.spare.iter().map(|share| last.lerp(right, *share));
        for (i, peg) in pegs.iter().copied().chain(spare).enumerate() {
            let along = (right - left).normalize();
            let tilt = 0.16 * (hash(i as i32, sheet.cut.own as i32) - 0.5);
            let down = (vec3(0., 1., 0.) + along * tilt).normalize();
            let through = along.cross(down).normalize();
            for side in [-1., 1.] {
                things.block(
                    peg + down * -0.006 + through * 0.0055 * side,
                    [along * 0.0050, down * 0.036, through * 0.0038],
                    wood,
                );
            }
        }
    }
    things.block(
        post + vec3(0., 1.06, 0.),
        [vec3(0.042, 0., 0.), vec3(0., 1.06, 0.), vec3(0., 0., 0.042)],
        grey,
    );
    things.block(
        post + vec3(0., 2.05, 0.),
        [vec3(0.032, 0., 0.), vec3(0., 0.032, 0.), vec3(0., 0., 0.48)],
        grey,
    );
    things.vertices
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
            VertexAttribute::new("place", VertexFormat::Float3),
        ];
        let tinted = [
            cotton[0].clone(),
            cotton[1].clone(),
            VertexAttribute::new("tint", VertexFormat::Float3),
        ];
        let stem = [
            VertexAttribute::new("position", VertexFormat::Float2),
            VertexAttribute::with_buffer("root", VertexFormat::Float4, 1),
            VertexAttribute::with_buffer("kind", VertexFormat::Float4, 1),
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
                    .any(|attribute| attribute.buffer_index == 1),
                uniforms,
                textures,
                params,
            })
        };
        let stems = grass::stems();
        let (strip, strips) = grass::strip(PARTS);
        let field = Mesh::new(&strip, &strips).with_instances(stems.len() * grass::FLOATS);
        field.place(stems.as_flattened());
        let hung = SHEETS.each_ref().map(|cut| {
            let sheet = Sheet::new(cut);
            let mut vertices = vec![];
            sheet.vertices(1., &mut vertices);
            let casts = grass::behind(cut, &stems);
            let cast = Mesh::new(&strip, &strips).with_instances(casts.len() * grass::FLOATS);
            cast.place(casts.as_flattened());
            Hung {
                mesh: Mesh::moving(vertices.len(), &sheet.indices()),
                shade: Canvas::new((SHADE, SHADE), FilterMode::Linear, false),
                cast,
                casts: casts.len(),
                vertices,
            }
        });
        let epoch = crate::wall_time();
        let washing = Washing::new(epoch);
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
            stand: stems.len(),
            stems: field,
            things: Mesh::moving(
                things.len(),
                &(0..(things.len() / SMALL) as u16).collect::<Vec<_>>(),
            ),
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
                // Nothing is tested that does not write; they stand in order, so what is soft of them may.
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
                &[],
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
        let wheel = |every: f64| (epoch / every).fract() as f32;
        let turns = [wheel(5.3), wheel(3.1), wheel(0.57)];
        let hem = self.washing.sheets[0].hem::<4>(share);
        let wind: [f32; 16] = std::array::from_fn(|i| air.blows((i as f32 - EARLY) as f64));
        let scene: [f32; SCENE_FLOATS] = uniforms(&[
            &view.to_cols_array(),
            &EYE.to_array(),
            &lit.sun.to_array(),
            &lit.gold.to_array(),
            &lit.blue.to_array(),
            &lit.arch.to_array(),
            &hem,
        ]);
        let blown: [f32; BLOWN_FLOATS] = uniforms(&[&turns, &wind]);

        gpu::flush();
        for (sheet, hung) in self.washing.sheets.iter().zip(&mut self.hung) {
            sheet.vertices(share, &mut hung.vertices);
            hung.mesh.lay(&hung.vertices);
            let own = Self::sheet(sheet.cut, dot);
            hung.shade.begin(Some([0.; 4]));
            let told: [f32; SCENE_FLOATS + SHEET_FLOATS] = uniforms(&[&scene, &own]);
            self.shade.draw(&hung.mesh, &[], &told, 1);
            let told: [f32; SCENE_FLOATS + BLOWN_FLOATS + SHEET_FLOATS] =
                uniforms(&[&scene, &blown, &own]);
            self.cast.draw(&hung.cast, &[], &told, hung.casts);
            gpu::end();
        }
        self.things.lay(&small(&self.washing, share));

        gpu::begin_screen((w as u32, h as u32));
        unsafe { get_internal_gl() }
            .quad_context
            .clear(None, Some(1.), None);
        self.thing.draw(&self.things, &[], &scene, 1);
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
        self.blade.draw(&self.stems, &[], &told, self.stand);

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
