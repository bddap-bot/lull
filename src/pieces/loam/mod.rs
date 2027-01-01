//! A forest floor, and the creek that crosses it, through the year.
mod air;
mod flutter;
mod fungi;
mod ground;
mod grow;
mod light;
mod plate;
mod rise;
mod scene;
mod shape;
mod sound;
mod stream;
mod tree;

use crate::gpu::{self, uniforms, Canvas, Mesh, Numbers, Program, Shader};
use crate::slowly::slowly;
use light::{light, Light, LIGHT, LIGHT_FLOATS};
use lull::loam_state::{gust, Year, PASSAGE};
use lull::noise::{mix, smoothstep};
use macroquad::miniquad::*;
use macroquad::prelude::{get_frame_time, screen_dpi_scale};
use plate::{Blank, Darkroom, Develop, Finishing, Plate};
use rise::{Cut, Rise, SOFT};
use scene::{Library, Moving, Texels, Told, ACROSS, MOST};
use shape::Stuff;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll, Waker};
use stream::{Stream, Waters};

/// Rows of texels kept for what stands in the scene.
const TOP_ROWS: u32 = 128;
/// Degrees from the top of the picture to its foot, and as much more as a tall screen gets.
const TALL: (f32, f32) = (40., 9.);
const APERTURE: f32 = 0.085;
const SHARP: f32 = 12.5;

/// Seconds of turns after which the first picture is shown, if it has had so many by then.
const SOON: f32 = 6.;
const FIRST: u32 = 40;
/// So few will do for it once it has taken this many seconds.
const FEWEST: u32 = 3;
const PATIENCE: f32 = 20.;
/// Turns of a picture that is waited for, because the screen has changed its shape or the jump is
/// past, and as few as will do once that has taken so many seconds.
const AGAIN: u32 = 48;
const LEAST: u32 = 6;
const LATE: f32 = 40.;
/// Seconds before a jump after which a draft stays until then.
const DRAFTED: f64 = 75.;
/// Seconds a card has for the first picture, which is a draft if it cannot be all done by then. It
/// has so many turns at least, and is smaller than the screen if even those would take longer. Then
/// the same for each after it.
const DRAFT: (f32, u32) = (8., 3);
const LASTING: (f32, u32) = (110., 12);
/// The same for a slow card, whose pictures would be too small otherwise.
const LASTING_SLOW: (f32, u32) = (70., LEAST);
/// Seconds after which it is told how much of the first picture is made.
const TOLD: f32 = 3.;
/// Turns after which more would not show.
const ENOUGH: u32 = 160;
/// Seconds before a jump by which the next picture has to be put together.
const READY: f64 = 11.;
/// Turns of the ground without its new mushrooms, which is seen from dusk until the dawn.
const GROUND: u32 = 48;
/// So few will do for it once it has taken this many seconds.
const GROUND_LATE: f32 = 25.;
/// Seconds before a jump after which there is no time for it.
const GROUND_LAST: f64 = 50.;
/// Seconds a picture takes to come out over an earlier one of the same stop.
const FADE: f32 = 5.;
/// Seconds the mist takes to lift from the first picture.
const RISING: f32 = 7.;
/// Seconds a screen has to keep a new shape before pictures are made for it.
const SETTLED: f32 = 0.4;
/// Seconds between two frames that tell of a page nobody looked at.
const UNSEEN: f32 = 60.;
/// How far a passage has got when dusk begins, when it is night, and when dawn begins and is over.
const NIGHT: [f32; 4] = [0., 0.21, 0.46, 0.82];
/// When the first leaf of the next stop's ground takes its place, and by when the last has.
const TURNS: [f32; 2] = [0.17, NIGHT[2]];
/// While the darkest cloud passes, in which old mushrooms and plants go and those that stayed are seen as
/// they are now.
const CLOUD: [f32; 4] = [0.26, 0.32, 0.345, 0.42];
/// What share of that time one leaf or stone takes.
const TURNING: f32 = 0.5;
/// When the shadows of what comes up begin to lie round it, and when they are all there.
const SHADED: [f32; 2] = [0.62, 0.95];
/// How much of a frame may go into what is not yet seen, and on a slow card.
const SHARE: f32 = 0.30;
const SLOW_SHARE: f32 = 0.60;
/// Pixels of one turn in a second, under which a card is slow.
const SLOW: f32 = 6e5;
/// Pixels that no card does in one frame.
const MOST_SPENT: f32 = 4e7;

const VIEW: [(&str, UniformType); 6] = [
    ("Lens", UniformType::Float4),
    ("Size", UniformType::Float2),
    ("Eye", UniformType::Float3),
    ("Right", UniformType::Float3),
    ("Up", UniformType::Float3),
    ("Ahead", UniformType::Float3),
];
const VIEW_FLOATS: usize = 18;

fn view(size: (u32, u32)) -> [f32; VIEW_FLOATS] {
    let aspect = size.0 as f32 / size.1 as f32;
    let tall = TALL.0 + TALL.1 * smoothstep(1.2, 0.6, aspect);
    // Its top stays just under the level, wherever its foot is.
    let (sin, cos) = (tall * 0.5 + 0.5).to_radians().sin_cos();
    let half = (tall.to_radians() * 0.5).tan();
    uniforms(&[
        &[half * aspect, half, APERTURE, SHARP],
        &[size.0 as f32, size.1 as f32],
        &ground::EYE.to_array(),
        &[1., 0., 0.],
        &[0., cos, -sin],
        &[0., -sin, -cos],
    ])
}

/// How big a picture to make for a screen. Where pixels are too small to be told apart fewer will do,
/// and what has such a screen is slower: least of all is made for one held in the hand.
fn pictured(screen: [f32; 2], scale: f32) -> (u32, u32) {
    let most: f32 = match scale > 1. {
        false => 3840. * 2160.,
        true if screen[0].min(screen[1]) < 600. => 0.9e6,
        true => 1920. * 1200.,
    };
    let less = (most / (screen[0] * screen[1])).sqrt().min(scale);
    let [w, h] = screen.map(|side| ((side * less) as u32).max(16));
    (w, h)
}

/// How much of a picture made for one size shows on another without its edges coming in sight.
fn crop(made: (u32, u32), on: (u32, u32)) -> [f32; 2] {
    let ratio = (on.0 as f32 / on.1 as f32) / (made.0 as f32 / made.1 as f32);
    [ratio.min(1.), (1. / ratio).min(1.)]
}

/// Noise whose second and fourth channels are the first and third a layer further up.
fn grain() -> Vec<u8> {
    let at = |x: i32, y: i32, k: i32| {
        (lull::noise::hash((x & 255) + k * 1000 + 7000, y & 255) * 255.) as u8
    };
    let texel = |i: i32| {
        let (x, y) = (i % 256, i / 256);
        [
            at(x, y, 0),
            at(x + 37, y + 17, 0),
            at(x, y, 1),
            at(x + 37, y + 17, 1),
        ]
    };
    (0..256 * 256).flat_map(texel).collect()
}

/// How often light is thrown on before what is left of it is let go, or guessed on a slow card.
const BOUNCES: u32 = 5;
const FEW_BOUNCES: u32 = 2;
/// Seconds spent on what the first picture needs for each that frames take without it.
const HASTE: f64 = 3.;

const DAPPLED: f32 = 34.;
/// Discs of sun: each small gap in the crowns throws one.
fn dapples() -> Vec<u8> {
    use lull::loam_state::chance;
    let side = 256usize;
    let mut fields = vec![[0_f32; 2]; side * side];
    for (which, count, wide) in [(0_u64, 150, 0.8), (1, 60, 3.2)] {
        for i in 0..count {
            let c = |k: u64| chance(i + which * 1000, k + 400);
            let (cx, cy) = (c(0) * side as f32, c(1) * side as f32);
            let r = wide * (0.7 + 0.9 * c(2)) * side as f32 / DAPPLED;
            let bright = 0.35 + 0.65 * c(3);
            let reach = (r * 1.4) as i32 + 1;
            for dy in -reach..=reach {
                for dx in -reach..=reach {
                    let d = ((dx * dx + dy * dy) as f32).sqrt() / r;
                    let light = bright * (1. - smoothstep(0.55, 1.25, d));
                    let x = (cx as i32 + dx).rem_euclid(side as i32) as usize;
                    let y = (cy as i32 + dy).rem_euclid(side as i32) as usize;
                    fields[y * side + x][which as usize] += light;
                }
            }
        }
    }
    // The first once more, as it is where the shadows of twigs run together.
    let line = |from: &[f32], along: usize| -> Vec<f32> {
        const REACH: i32 = 9;
        let at = |i: usize, by: i32| {
            let (x, y) = (i % side, i / side);
            let move_ = |a: usize| (a as i32 + by).rem_euclid(side as i32) as usize;
            if along == 0 {
                y * side + move_(x)
            } else {
                move_(y) * side + x
            }
        };
        let mean = |i| (-REACH..=REACH).map(|by| from[at(i, by)]).sum::<f32>();
        (0..side * side)
            .map(|i| mean(i) / (2 * REACH + 1) as f32)
            .collect()
    };
    let first: Vec<f32> = fields.iter().map(|f| f[0]).collect();
    let soft = line(&line(&first, 0), 1);
    let level = |f: f32| ((1. - (-1.3 * f).exp()) * 255.) as u8;
    let texel = |(f, soft): (&[f32; 2], &f32)| [level(f[0]), level(f[1]), level(*soft), 255];
    fields.iter().zip(&soft).flat_map(texel).collect()
}

fn listed(name: &str, colors: impl Iterator<Item = [f32; 4]>) -> String {
    let lines: String = colors
        .enumerate()
        .map(|(i, [r, g, b, a])| format!(" if(i<{i}.5) return vec4({r:?},{g:?},{b:?},{a:?});\n"))
        .collect();
    format!("vec4 {name}(float i) {{\n{lines} return vec4(1);\n}}\n")
}

fn padded(mut texels: Vec<f32>) -> Vec<f32> {
    texels.resize(texels.len().next_multiple_of(ACROSS * 4), 0.);
    texels
}

/// What is made over many frames, and only in those of this piece.
struct Slowly<T>(Pin<Box<dyn Future<Output = T>>>);
impl<T: 'static> Slowly<T> {
    /// In so great a share of each.
    fn begin(share: f64, making: impl Future<Output = T> + 'static) -> Self {
        Self(Box::pin(slowly(share, making)))
    }
    /// Goes on with it for this frame. Once it is made there is no more to ask for.
    fn go_on(&mut self) -> Option<T> {
        match self
            .0
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
        {
            Poll::Ready(made) => Some(made),
            Poll::Pending => None,
        }
    }
}

/// A stop's scene, before it is developed.
struct Scene {
    told: Told,
    cells: Vec<f32>,
}

enum Stage {
    Standing(Slowly<Scene>),
    /// Rows of it that the card has been told.
    Telling(Scene, usize),
    /// The ground without the mushrooms that are to come up on it, and bands of that made
    /// once it is begun.
    Bare(Vec<f32>, Vec<Moving>, Option<u32>),
    Developing(Vec<f32>, Vec<Moving>),
    Finishing(Box<Finishing>),
}
struct Making {
    stop: u64,
    size: (u32, u32),
    light: Light,
    stage: Stage,
    /// Seconds it has been developing.
    spent: f32,
}

/// How many pixels a frame has time for, first told by how long frames take that do nothing else.
struct Pace {
    /// Pixels of one turn done in a second by a card that does nothing else.
    rate: f32,
    spend: f32,
    /// How many the last frame was given, which is told in whole tiles.
    given: f32,
    /// How long frames take at their best, and lately.
    usual: f32,
    mean: f32,
    ease: f32,
    /// Pixels and seconds of frames that came late, which tell most truly what a card can do, and
    /// how many those were.
    late: (f32, f32, u32),
    /// Of all frames, the last counting most.
    lately: (f32, f32),
}
impl Pace {
    fn new() -> Self {
        Self {
            rate: 0.,
            spend: 8_000.,
            given: 0.,
            usual: 1. / 60.,
            mean: 1. / 60.,
            ease: 1.,
            late: (0., 0., 0),
            lately: (0., 0.),
        }
    }
    /// Pixels a second, once enough frames have told it.
    fn known(&self) -> Option<f32> {
        // The first ones still wait for what was there before them.
        const TELLING: u32 = 7;
        let (done, seconds, frames) = self.late;
        (frames >= TELLING).then_some(done / seconds)
    }
    fn slow(&self) -> bool {
        self.known().is_some_and(|rate| rate < SLOW)
    }
    /// How many pixels a picture may have to be done in so many seconds and turns.
    fn fits(&self, (seconds, turns): (f32, u32), share: f32) -> Option<f32> {
        // With fewer legs to walk it does more.
        let eased = if self.slow() { 1.9 } else { 1. };
        Some(self.known()? * eased * share * seconds / (plate::TURN * turns as f32))
    }
    /// While nothing moves: as much as fits in a long frame.
    fn hurried(&mut self, dt: f32) -> f32 {
        // No frame is this short: the clock has not moved. One this long tells nothing: nobody looked.
        if !(0.004..3.).contains(&dt) || self.given == 0. {
            if dt >= 3. {
                self.spend = (self.spend * 0.6).max(1_000.);
            }
            return self.spend;
        }
        let (done, seconds) = &mut self.lately;
        (*done, *seconds) = (*done * 0.85 + self.given, *seconds * 0.85 + dt);
        let rate = *done / *seconds;
        if dt > 0.035 && self.known().is_none() {
            let (done, seconds, frames) = self.late;
            self.late = match frames < 2 {
                true => (0., 0., frames + 1),
                false => (done + self.given, seconds + dt, frames + 1),
            };
        }
        self.rate = if dt < 0.035 && self.spend < MOST_SPENT && !self.slow() {
            // The card has waited for the screen, so it does at least so many.
            self.rate.max(rate)
        } else {
            rate
        };
        // Short frames keep little of a slow card busy.
        let long = if self.slow() { 0.12 } else { 0.05 };
        // What a frame was given shows only some frames later, so it goes by all of them.
        let aim = if dt < 0.035 { f32::MAX } else { rate * long };
        self.spend = aim
            .clamp(self.given * 0.6, self.given * 1.3)
            .clamp(1_000., MOST_SPENT);
        self.spend
    }
    /// While the creek runs: a share of each frame, and less as soon as frames come late. Late frames
    /// never buy more time than one in time does.
    fn beside(&mut self, dt: f32) -> f32 {
        if dt > 0.004 {
            // One late frame may be anything, and a browser's clock is not even.
            self.mean = mix(self.mean, dt.min(0.1), 0.15);
            self.usual = self.mean.clamp(self.usual * 0.95, self.usual * 1.01);
        }
        // A slow card may take somewhat longer, or it would be done with nothing in time.
        let best = self.usual.max(if self.slow() { 0.022 } else { 0. });
        self.ease = if self.mean > best * 1.35 {
            (self.ease * 0.8).max(0.15)
        } else {
            (self.ease * 1.004).min(1.)
        };
        let share = if self.slow() { SLOW_SHARE } else { SHARE };
        (self.rate.max(5_000.) * best.min(1. / 60.) * share * self.ease).min(MOST_SPENT)
    }
}

struct Tools {
    library: Arc<Library>,
    /// The stop whose scene the card has been told.
    told_of: Option<u64>,
    _shapes: [Numbers; 2],
    tops: Numbers,
    develop: Develop,
    stream: Stream,
    air: air::Air,
    rise: Rise,
}

const SHOWN: usize = VIEW_FLOATS + LIGHT_FLOATS + 15;
const PASSED: usize = SHOWN + 14;

/// Strips of a layer smoothed in a frame: two seconds in all if there are sixty in one.
fn bands(dt: f32) -> u32 {
    ((dt * 120.).round() as u32).clamp(1, 2)
}

/// What shows the picture, and the mist before there is one.
struct Front {
    grain: TextureId,
    dapples: TextureId,
    show: Program,
    pass: Program,
    square: Mesh,
    /// What the shaders know of light and weather.
    air: String,
}

impl Front {
    fn new() -> Self {
        let air = format!(
            "const float DAPPLED={DAPPLED:?};
uniform highp sampler2D Dapples;
uniform highp sampler2D Grain;
{}{}",
            include_str!("depth.glsl"),
            include_str!("season.glsl")
        );
        let start = "#version 100\nprecision highp float;\n";
        let filled = |texels: &[u8]| {
            gpu::texture((256, 256), texels, FilterMode::Linear, TextureWrap::Repeat)
        };
        let (grain, dapples) = (filled(&grain()), filled(&dapples()));
        let mut told = VIEW.to_vec();
        told.extend(LIGHT);
        told.extend([
            ("Sway", UniformType::Float4),
            ("Air", UniformType::Float4),
            ("Crop", UniformType::Float4),
            ("Time", UniformType::Float1),
            ("Made", UniformType::Float2),
        ]);
        let shown = |define: &str, told: &[(&str, UniformType)], textures: &[&str]| {
            Program::new(Shader {
                vertex: include_str!("square.vert"),
                fragment: &format!("{start}{define}{air}{}", include_str!("show.frag")),
                attributes: &[VertexAttribute::new("position", VertexFormat::Float2)],
                instanced: false,
                uniforms: told,
                textures,
                params: Default::default(),
            })
        };
        let show = shown(
            "",
            &told,
            &["Sky", "Lit", "Stream", "Dapples", "Grain", "Flying", "Seen"],
        );
        told.extend([
            ("SunA", UniformType::Float3),
            ("SunlightA", UniformType::Float3),
            ("AboveA", UniformType::Float3),
            ("AirA", UniformType::Float2),
            ("Passed", UniformType::Float3),
        ]);
        let pass = shown(
            &{
                let [begins, over] =
                    [CLOUD[1], CLOUD[2]].map(|at| (at - TURNS[0]) / (TURNS[1] - TURNS[0]));
                format!(
                    "#define PASSING\nconst float SOFT={SOFT:?},TURNING={TURNING:?};\nconst vec2 DARKEST=vec2({begins:?},{over:?});\n"
                )
            },
            &told,
            &[
                "Sky", "Lit", "Stream", "Dapples", "Grain", "Flying", "Seen", "SkyA", "LitA",
                "StreamA", "SeenA", "Order",
            ],
        );
        Self {
            grain,
            dapples,
            show,
            pass,
            square: Mesh::square(),
            air,
        }
    }
}

impl Tools {
    fn new(library: Library, texels: Texels, front: &Front) -> Self {
        let Front {
            grain,
            dapples,
            air,
            ..
        } = front;
        let keep = |texels: Vec<f32>| {
            let texels = padded(texels);
            let numbers = Numbers::new(ACROSS as u32, (texels.len() / ACROSS / 4) as u32);
            numbers.fill(0, &texels);
            numbers
        };
        let (nodes, faces) = (keep(texels.nodes), keep(texels.faces));
        let level: String = ground::FALLS
            .iter()
            .map(|(at, run, drop)| format!("+{drop:?}*smoothstep({at:?},{:?},away)", at + run))
            .collect();
        let water = &library.shapes[library.water];
        let low = water.measure.low;
        let rgb = |[r, g, b]: [f32; 3]| [r, g, b, 1.];
        let start = "#version 100\nprecision highp float;\n";
        let world = format!(
            "{start}
const float ACROSS={:?};
const float NODE_ROWS={:?};
const float FACE_ROWS={:?};
const float TOP_ROWS={:?};
const float WATER_ROOT={:?};
const vec3 WATER_LOW=vec3({:?},{:?},{:?});
const float WATER_FINE={:?};
const float END={:?};
const float STEPS={:?};
const float OVER={:?};
const float SLACK={:?};
const float WATER={:?};
const float SOIL={:?},BARK={:?},ROCK={:?},SNOW={:?};
const float CAP={:?},GILL={:?},STEM={:?},BRACKET={:?},WART={:?};
const int BOUNCES={BOUNCES};
const float GUESS=0.37; // What so few bounces lack, for the light from above.
const int MOST={MOST};
uniform vec4 Measured; // Where the scene begins, and how fine its boxes are told.
#define LOW Measured.xyz
#define FINE Measured.w
float level(float away) {{ return {:?}*away{level}; }}
float wetline(vec3 p) {{ return level(-p.z); }}
{}{}{}{}{air}",
            ACROSS as f32,
            nodes.rows as f32,
            faces.rows as f32,
            TOP_ROWS as f32,
            water.root as f32,
            low.x,
            low.y,
            low.z,
            1. / water.measure.step,
            scene::END,
            scene::STEPS,
            scene::OVER,
            scene::SLACK,
            Stuff::Water.told(),
            Stuff::Soil.told(),
            Stuff::Bark.told(),
            Stuff::Rock.told(),
            Stuff::Snow.told(),
            Stuff::Cap.told(),
            Stuff::Gill.told(),
            Stuff::Stem.told(),
            Stuff::Bracket.told(),
            Stuff::Wart.told(),
            ground::SLOPE,
            listed("kind", fungi::KINDS.iter().map(|k| k.skin)),
            listed(
                "under",
                fungi::KINDS.iter().map(|k| [
                    k.gills[0],
                    k.gills[1],
                    k.gills[2],
                    k.slim() as u32 as f32
                ])
            ),
            listed("stalk", fungi::KINDS.iter().map(|k| rgb(k.stalk))),
            include_str!("walk.glsl"),
        );
        let tops = Numbers::new(ACROSS as u32, TOP_ROWS);
        let developing = format!(
            "{world}{}{}",
            include_str!("stuff.glsl"),
            include_str!("develop.frag")
        );
        Self {
            develop: Develop {
                square: Mesh::square(),
                program: Develop::program(&developing, true, "Dapples"),
                finish: Develop::finisher(),
                order: Develop::program(
                    &format!("{world}{}", include_str!("order.frag")),
                    false,
                    "Before",
                ),
                textures: [nodes.texture, faces.texture, tops.texture, *grain, *dapples],
                things: 0.,
                legs: BOUNCES as f32,
                measured: [0.; 4],
            },
            stream: Stream::new(&library.skin, air),
            air: air::Air::new(air),
            rise: Rise::new(air),
            library: Arc::new(library),
            told_of: None,
            _shapes: [nodes, faces],
            tops,
        }
    }

    /// Tells the card some rows more of a scene, and whether those were the last.
    fn tell(&mut self, told: &Told, row: &mut usize) -> bool {
        const ROWS: usize = 6;
        let mut rest = told.texels.chunks(ACROSS * 4).skip(*row);
        for texels in rest.by_ref().take(ROWS) {
            self.tops.fill(*row as u32, &padded(texels.to_vec()));
            *row += 1;
        }
        if rest.next().is_some() {
            return false;
        }
        self.develop.things = told.first as f32;
        let low = told.measure.low;
        self.develop.measured = [low.x, low.y, low.z, 1. / told.measure.step];
        true
    }

    /// The creek as one plate has it, on a canvas of its own.
    fn water(&self, front: &Front, (plate, lit): (&Plate, &Canvas), to: &Waters, moment: &Moment) {
        let light = &plate.light;
        let told: [f32; stream::TOLD] = uniforms(&[
            &view(plate.size),
            &light.told(),
            &moment.sway,
            &[moment.time, light.ice],
        ]);
        let [_, _, bed_sky, bed_lit, mirror] = &plate.layers;
        self.stream.draw(
            to,
            [lit, bed_sky, bed_lit, mirror].map(|canvas| canvas.texture),
            [front.dapples, front.grain],
            &told,
        );
    }
}

/// What moves, as it is now.
struct Moment {
    /// How far the crowns' shadows have been moved, twice over.
    sway: [f32; 4],
    /// Seconds, begun again now and then where it does not show.
    time: f32,
}

fn shown_as(
    light: &Light,
    size: (u32, u32),
    moment: &Moment,
    air: [f32; 4],
    crop: [f32; 4],
    made: [f32; 2],
) -> [f32; SHOWN] {
    uniforms(&[
        &view(size),
        &light.told(),
        &moment.sway,
        &air,
        &crop,
        &[moment.time],
        &made,
    ])
}

struct Passing {
    from: Plate,
    /// How far it has got, in 0..1.
    passed: f32,
    /// A year's step, or only a better picture of the same stop.
    year: bool,
}

pub struct Loam {
    sound: sound::Sound,
    library: Slowly<(Library, Texels)>,
    /// Thousandths of it that are made.
    grown: Arc<AtomicU32>,
    /// How much of the first picture is made, and seconds since it was begun.
    made: f32,
    waited: f32,
    front: Front,
    tools: Option<Tools>,
    room: Option<Darkroom>,
    making: Option<Making>,
    ready: Option<Plate>,
    shown: Option<Plate>,
    passing: Option<Passing>,
    /// Canvases for the next picture, taken over from one whose stop has passed if there is one.
    spare: Option<Blank>,
    /// The creek on each of the two plates.
    waters: Vec<Waters>,
    pace: Pace,
    /// The stop that is seen first.
    opens: u64,
    /// What is drawn on, in the pixels of the screen, which is somewhere in the middle of it.
    outer: Option<(u32, u32)>,
    /// The size pictures are made in, which is that of the screen unless the card is slow, and one
    /// the screen has asked for since, for how long.
    size: (u32, u32),
    full: (u32, u32),
    unsettled: ((u32, u32), f32),
    /// How far the mist before the first picture has lifted.
    risen: f32,
    /// Whether what only a jump needs has been used once.
    practiced: bool,
    drift: f64,
}

impl super::Place for Loam {
    async fn open() -> Self {
        let grown = Arc::new(AtomicU32::new(0));
        let told = grown.clone();
        Self {
            sound: sound::Sound::new(crate::device_rate()),
            library: Slowly::begin(HASTE, async move { Library::make(&told).await }),
            grown,
            made: 0.,
            waited: 0.,
            front: Front::new(),
            tools: None,
            room: None,
            making: None,
            ready: None,
            shown: None,
            passing: None,
            spare: None,
            waters: Vec::new(),
            pace: Pace::new(),
            opens: Self::opening(),
            outer: None,
            size: (0, 0),
            full: (0, 0),
            unsettled: ((0, 0), 0.),
            risen: 0.,
            practiced: false,
            drift: 0.,
        }
    }
    fn frame(&mut self, _: f64, heard: bool) {
        let now = crate::wall_time();
        let dt = get_frame_time();
        self.sound.frame(now, dt, heard);
        self.draw(now, dt);
    }
    fn hush(&mut self) {
        self.sound.hush();
    }
}

impl Loam {
    /// The present stop, or the next if a picture of this one would come too late to be worth it.
    fn opening() -> u64 {
        let year = Year::at(crate::wall_time());
        year.stop + (year.until < 20.) as u64
    }

    /// The stop whose picture is wanted next, if any.
    fn wanted(&self, year: &Year) -> Option<u64> {
        let Some(shown) = &self.shown else {
            return Some(self.opens);
        };
        // The clock may have been set back.
        let set_back = shown.stop > year.stop + 1;
        if shown.size != self.size || shown.draft || set_back {
            let stop = if set_back { 0 } else { shown.stop };
            return Some(stop.max(year.stop) + self.passes_over(year) as u64);
        }
        // What was near enough to the jump is shown before it.
        (shown.stop <= year.stop).then(|| year.stop.max(shown.stop + 1))
    }

    /// Whether the jump is so near that another picture of the present stop would hardly be seen, or,
    /// where a draft shows, leave no time for the next.
    fn passes_over(&self, year: &Year) -> bool {
        let shown = self.shown.as_ref();
        let ahead = shown.is_some_and(|shown| shown.stop > year.stop);
        let draft = shown.is_some_and(|shown| shown.draft);
        year.until < if draft { DRAFTED } else { LATE as f64 } && !ahead
    }

    /// Takes up a new size once the screen has kept it for a moment, as a window that is being
    /// dragged does not.
    fn settle(&mut self, asked: (u32, u32), dt: f32) {
        if self.unsettled.0 != asked {
            self.unsettled = (asked, 0.);
        }
        self.unsettled.1 += dt;
        if self.full == (0, 0) || self.unsettled.1 > SETTLED {
            self.full = asked;
        }
    }

    /// Makes pictures no larger than the card can in the time there is for them.
    fn suit(&mut self) {
        let (w, h) = self.full;
        let time = match self.shown {
            None => (DRAFT, 1.),
            // A slow card is seldom left as much as it may take.
            Some(_) if self.pace.slow() => (LASTING_SLOW, 0.7 * SLOW_SHARE),
            Some(_) => (LASTING, SHARE),
        };
        let most = self.pace.fits(time.0, time.1).unwrap_or(f32::MAX);
        let less = (most.max(40_000.) / (w * h) as f32).sqrt();
        self.size = match less < 0.95 {
            true => [w, h].map(|side| (side as f32 * less) as u32).into(),
            false => self.full,
        };
        if let Some(tools) = self.tools.as_mut().filter(|_| self.pace.slow()) {
            tools.develop.legs = FEW_BOUNCES as f32;
        }
    }

    fn make(&mut self, stop: u64) {
        let light = light(stop);
        let tools = self.tools.as_ref().unwrap();
        // One of the same stop in another size stands as it did.
        let same = self.shown.as_ref().filter(|shown| shown.stop == stop);
        if let Some(shown) = same.filter(|_| tools.told_of == Some(stop)) {
            let moving = shown.cuts.iter().map(|cut| cut.moving.clone()).collect();
            self.making = Some(Making {
                stop,
                size: self.size,
                light,
                stage: Stage::Bare(shown.cells.clone(), moving, None),
                spent: 0.,
            });
            return;
        }
        let library = tools.library.clone();
        let flow = light.flow;
        let scene = Slowly::begin(
            if self.shown.is_none() { HASTE } else { 0.12 },
            async move {
                let things = scene::standing(&library, stop).await;
                let told = scene::told(&library, &things).await;
                let cells = stream::run(library.stones(&things), flow).await;
                Scene { told, cells }
            },
        );
        self.making = Some(Making {
            stop,
            size: self.size,
            light,
            stage: Stage::Standing(scene),
            spent: 0.,
        });
    }

    /// Brings the next picture on, out of sight.
    fn develop(&mut self, year: &Year, dt: f32) {
        if self.tools.is_none() {
            let grown = self.grown.load(Ordering::Relaxed) as f32 / 1000.;
            self.made = self.made.max(0.5 * grown);
            let Some((library, texels)) = self.library.go_on() else {
                return;
            };
            self.tools = Some(Tools::new(library, texels, &self.front));
        }
        let size = self.size;
        let first = self.shown.is_none();
        // One that is a stop late still comes, as does one that has taken long, or a slow card would
        // never show the next.
        let of_use = |stop: u64| (year.stop..=year.stop + 2).contains(&(stop + 1));
        if !of_use(self.opens) {
            self.opens = Self::opening();
        }
        let passes_over = self.passes_over(year);
        self.ready = self
            .ready
            .take()
            .filter(|plate| of_use(plate.stop) && (plate.size == size || passes_over));
        // What is seen has to be made again before what comes next.
        let shown_again = self.shown.as_ref();
        let first_again =
            shown_again.is_some_and(|shown| shown.size != size || shown.draft) && !passes_over;
        let present = self
            .shown
            .as_ref()
            .map_or(0, |shown| shown.stop.max(year.stop));
        self.making = self.making.take().filter(|making| {
            let slow = making.spent > LATE && making.stop <= year.stop && dt < UNSEEN;
            (of_use(making.stop) || slow) && !(first_again && making.stop > present)
        });
        if self.making.is_none() && self.ready.is_none() && self.passing.is_none() {
            if let Some(stop) = self.wanted(year) {
                self.make(stop);
            }
        }
        let tools = self.tools.as_mut().unwrap();
        let Some(making) = &mut self.making else {
            return;
        };
        if making.size != size {
            // The scene is the same, and only its picture is begun again.
            making.size = size;
            making.spent = 0.;
            let begun = match &mut making.stage {
                Stage::Bare(cells, moving, _) | Stage::Developing(cells, moving) => {
                    Some((std::mem::take(cells), std::mem::take(moving)))
                }
                Stage::Finishing(finishing) => {
                    let cuts = std::mem::take(&mut finishing.plate.cuts);
                    let moving = cuts.into_iter().map(|cut| cut.moving).collect();
                    Some((std::mem::take(&mut finishing.plate.cells), moving))
                }
                _ => None,
            };
            if let Some((cells, moving)) = begun {
                making.stage = Stage::Bare(cells, moving, None);
            }
        }
        // None is seen to come up unless a year's step leads there.
        let shown = self.shown.as_ref().map(|shown| shown.stop);
        let steps = making.stop > year.stop && shown.is_some_and(|shown| making.stop > shown);
        let done = match &mut making.stage {
            Stage::Standing(scene) => {
                let Some(scene) = scene.go_on() else {
                    return;
                };
                Some(Stage::Telling(scene, 0))
            }
            Stage::Telling(scene, row) => {
                if !tools.tell(&scene.told, row) {
                    tools.told_of = None;
                    return;
                }
                tools.told_of = Some(making.stop);
                let moving = std::mem::take(&mut scene.told.moving);
                Some(Stage::Bare(std::mem::take(&mut scene.cells), moving, None))
            }
            Stage::Bare(cells, moving, band) => {
                if self.room.as_ref().is_none_or(|room| room.size != size) {
                    let tile = match self.pace.slow() {
                        true if first => 32,
                        true => 16,
                        false => plate::TILE,
                    };
                    self.room = Some(Darkroom::new(size, tile));
                }
                let room = self.room.as_mut().unwrap();
                let in_time = band.is_some() || year.until > GROUND_LAST;
                let needed = steps && in_time && !moving.is_empty();
                room.bare_of = needed.then_some(making.stop);
                let band = band.get_or_insert_with(|| {
                    room.clear(true);
                    0
                });
                making.spent += dt.min(0.5);
                let enough = match making.spent > GROUND_LATE {
                    true => room.turns.clamp(LEAST, GROUND),
                    false => GROUND,
                };
                if needed && !room.whole(enough) {
                    let spend = self.pace.beside(dt);
                    self.pace.given = room.work(&tools.develop, &making.light, spend, enough);
                    return;
                }
                let mut next = || {
                    *band += 1;
                    room.bare_band(&tools.develop, *band - 1)
                };
                if needed && !(0..bands(dt)).any(|_| next()) {
                    return;
                }
                room.clear(false);
                making.spent = 0.;
                Some(Stage::Developing(
                    std::mem::take(cells),
                    std::mem::take(moving),
                ))
            }
            Stage::Developing(cells, moving) => {
                let room = self.room.as_mut().unwrap();
                // Not what went by while nobody looked.
                making.spent += dt.min(0.5);
                let left = year.until - READY;
                let coming = making.stop > year.stop;
                let done_by_then = self.pace.fits((DRAFT.0, FIRST), 1.);
                let draft =
                    first && done_by_then.is_some_and(|most| most < (size.0 * size.1) as f32);
                let enough = if first {
                    if draft {
                        match making.spent > DRAFT.0 {
                            true => room.turns.clamp(DRAFT.1, FIRST),
                            false => FIRST,
                        }
                    } else if making.spent > PATIENCE {
                        room.turns.clamp(FEWEST, FIRST)
                    } else if making.spent > SOON {
                        room.turns.clamp(FIRST, ENOUGH)
                    } else {
                        ENOUGH
                    }
                } else if coming && left > 0. {
                    ENOUGH
                } else if coming || making.spent > LATE {
                    room.turns.max(LEAST)
                } else {
                    AGAIN
                };
                let spend = if first {
                    self.pace.hurried(dt)
                } else {
                    self.pace.beside(dt)
                };
                self.pace.given = room.work(&tools.develop, &making.light, spend, enough);
                if first {
                    let time = if draft { DRAFT.0 } else { PATIENCE };
                    let least = room.turns as f32 / DRAFT.1 as f32;
                    let done = (making.spent / time)
                        .min(least)
                        .max(room.turns as f32 / FIRST as f32);
                    self.made = self.made.max(0.55 + 0.4 * done.min(1.));
                }
                // One for a jump goes on until shortly before it.
                (room.whole(enough) && (first || !coming || left <= 0.)).then(|| {
                    let moving = std::mem::take(moving).into_iter();
                    let spare = self.spare.take().filter(|spare| spare.size == size);
                    let on = spare.unwrap_or_else(|| Blank::new(size));
                    if first && size == self.full {
                        // To make them takes longer than a frame, which the mist hides.
                        self.spare = Some(Blank::new(size));
                    }
                    Stage::Finishing(Box::new(Finishing::new(
                        making.stop,
                        making.light,
                        (
                            std::mem::take(cells),
                            moving.map(|moving| Cut::new(moving, size)).collect(),
                        ),
                        on,
                        draft,
                    )))
                })
            }
            Stage::Finishing(finishing) => {
                let room = self.room.as_ref().unwrap();
                let bands = match first {
                    true => 12,
                    false if finishing.ordering() => 1,
                    false => bands(dt),
                };
                if (0..bands).any(|_| finishing.band(room, &tools.develop, self.shown.as_ref())) {
                    let Some(Making {
                        stage: Stage::Finishing(finishing),
                        ..
                    }) = self.making.take()
                    else {
                        unreachable!()
                    };
                    self.ready = Some(finishing.plate);
                }
                return;
            }
        };
        if let Some(stage) = done {
            making.stage = stage;
        }
    }

    fn draw(&mut self, now: f64, dt: f32) {
        gpu::flush();
        let year = Year::at(now);
        // Somewhat more than the screen, where a browser's bars may slide over it.
        let outer = gpu::picture_size(self.outer);
        self.outer = Some(outer);
        let scale = screen_dpi_scale();
        let size = pictured([outer.0, outer.1].map(|side| side as f32 / scale), scale);
        self.settle(size, dt);
        self.suit();
        self.develop(&year, dt);

        let due = self
            .ready
            .as_ref()
            .is_some_and(|plate| self.shown.is_none() || plate.stop <= year.stop);
        if due && self.passing.is_none() {
            let plate = self.ready.take().unwrap();
            if self.shown.is_none() {
                self.tools.as_mut().unwrap().stream.turn(&plate, 1.);
            }
            let from = self.shown.replace(plate);
            self.passing = from.map(|from| Passing {
                year: from.stop != self.shown.as_ref().unwrap().stop,
                from,
                passed: 0.,
            });
        }
        let blowing = gust(now);
        self.drift += dt as f64 * (0.45 + 1.5 * blowing as f64);
        let swing = |k: f64, by: f32| (self.drift * k).sin() as f32 * by * (0.7 + blowing);
        let mut moment = Moment {
            sway: [
                swing(1.31, 0.5) + swing(3.7, 0.12),
                swing(1.07, 0.4),
                swing(0.73, 1.4),
                swing(0.91, 1.1),
            ],
            time: (now % 4096.) as f32,
        };
        let (Some(shown), Some(tools)) = (&self.shown, &mut self.tools) else {
            // Nothing but mist, with the sun moving in it.
            let l = light(self.opens);
            self.waited += dt.min(0.5);
            let told = smoothstep(TOLD, TOLD + 2., self.waited);
            let made = [self.made, told];
            let air = [l.mist, l.exposure, 1., 0.];
            let told = shown_as(&l, size, &moment, air, [1.; 4], made);
            let Front { grain, dapples, .. } = self.front;
            if let Some(tools) = self.tools.as_ref().filter(|_| !self.practiced) {
                // A card may make a program ready only when it is first used, which would hold up the
                // first jump.
                self.practiced = true;
                let small = Canvas::of_light((16, 16));
                small.begin(None);
                tools.rise.practice(grain);
                tools.air.practice(grain);
                gpu::end();
                gpu::begin_screen(outer);
                let told: [f32; PASSED] = uniforms(&[&told, &[0.; PASSED - SHOWN]]);
                self.front
                    .pass
                    .draw(&self.front.square, &[grain; 12], &told, 1);
                gpu::end();
            }
            gpu::begin_screen(outer);
            let seen = [grain, grain, grain, dapples, grain, grain, grain];
            self.front.show.draw(&self.front.square, &seen, &told, 1);
            gpu::end();
            return;
        };
        self.risen = (self.risen + dt / RISING).min(1.);
        if let Some(passing) = &mut self.passing {
            passing.passed += dt / if passing.year { PASSAGE as f32 } else { FADE };
        }
        if let Some(over) = self.passing.take_if(|passing| passing.passed >= 1.) {
            self.spare = Some(over.from.into());
            tools.stream.turn(shown, 1.);
        }
        let passing = self.passing.as_ref();
        let (mut day, midnight) = (1., mix(NIGHT[1], NIGHT[2], 0.5));
        if let Some(Passing { passed, .. }) = passing.filter(|passing| passing.year) {
            // A day goes by, in which the sun runs over the floor. It ends where the next stop has it,
            // so it skips from one run to the other in an instant without light.
            let over = *passed > midnight;
            let run = smoothstep(0., 1., *passed) - over as u8 as f32;
            for (sway, by) in moment.sway.iter_mut().zip([20., 10., 10., -10.]) {
                *sway += run * by;
            }
            let [dark, darker] = [NIGHT, CLOUD].map(|[from, full, ends, over]| {
                smoothstep(from, full, *passed) * smoothstep(over, ends, *passed)
            });
            day = (-1.8 * dark - 2.3 * darker).exp2()
                * smoothstep(0., 0.025, (passed - midnight).abs());
            if *passed > midnight {
                tools.stream.turn(shown, dt * 0.6);
            }
        }
        let times = ((dt * 60.).round() as usize).clamp(1, 3);
        // Whose picture is seen.
        let over = match passing {
            Some(passing) if passing.year && passing.passed < midnight => &passing.from,
            _ => shown,
        };
        // The night leads to the ground as it was, and the dawn from that to what has come up on it.
        let bare = self.room.as_ref().filter(|room| {
            room.size == shown.size
                && room.bare_of == Some(shown.stop)
                && passing.is_some_and(|passing| passing.year)
        });
        let bare = bare.map(|room| &room.bare);
        let turned = passing.filter(|passing| passing.year);
        let turned = turned
            .map(|passing| ((passing.passed - TURNS[0]) / (TURNS[1] - TURNS[0])).clamp(0., 1.));
        let struck = tools.air.advance(now, dt, over, turned);
        tools.stream.flow_on(times, &struck, self.front.grain);
        let dawns = passing.is_some_and(|passing| passing.passed > NIGHT[2]);
        // What is seen now, and what gives way to it.
        let whole = [&shown.layers[0], &shown.layers[1]];
        let plain = bare.map(|[sky, lit]| [sky, lit]);
        let to = plain.filter(|_| !dawns).unwrap_or(whole);
        let from = passing.map(|passing| match plain.filter(|_| dawns) {
            Some(plain) => (shown, plain),
            None => (&passing.from, [0, 1].map(|i| &passing.from.layers[i])),
        });
        // Both are kept, for to make one takes longer than a frame has.
        let canvases = |size| {
            [
                Canvas::of_light(size),
                Canvas::new(size, FilterMode::Linear, false),
            ]
        };
        for i in 0..2 {
            let size = match from {
                Some((from, _)) if i == 1 => from.size,
                _ => shown.size,
            };
            match self.waters.get_mut(i) {
                Some([water, _]) if water.size == size => {}
                Some(waters) => *waters = canvases(size),
                None => self.waters.push(canvases(size)),
            }
        }
        tools.water(&self.front, (shown, to[1]), &self.waters[0], &moment);
        if let Some((from, [_, lit])) = from {
            tools.water(&self.front, (from, lit), &self.waters[1], &moment);
        }

        let l = &shown.light;
        let seen = [self.front.dapples, self.front.grain];
        // What is in the air is over the picture that is seen.
        let before = passing.filter(|passing| passing.year && passing.from.size == shown.size);
        let before = before.map(|passing| (&passing.from, &passing.from.layers[1]));
        let before_any = passing.is_some_and(|passing| passing.passed < SHADED[0]);
        let lit = match plain {
            Some([_, lit]) if before_any => lit,
            _ => &shown.layers[1],
        };
        let over = (before, (shown, lit));
        let flying = tools
            .air
            .draw(over, (day, turned), seen, moment.sway, (now, dt), || {
                if let (Some(passing), Some([_, lit])) = (passing, bare) {
                    tools.rise.draw(
                        (shown, lit, &self.waters[0][0]),
                        passing.passed,
                        seen,
                        moment.sway,
                    );
                }
            });
        let [cx, cy] = crop(shown.size, size);
        let [ax, ay] = from.map_or([1., 1.], |(from, _)| crop(from.size, size));
        let rise = lull::noise::smooth(self.risen);
        let told = shown_as(
            l,
            shown.size,
            &moment,
            [l.mist, l.exposure, day, rise],
            [cx, cy, ax, ay],
            [0.; 2],
        );
        let mut seen = vec![
            to[0].texture,
            to[1].texture,
            self.waters[0][0].texture,
            self.front.dapples,
            self.front.grain,
            flying,
            self.waters[0][1].texture,
        ];
        gpu::begin_screen(outer);
        if let (Some(passing), Some((a, [sky, lit]))) = (passing, from) {
            seen.extend([
                sky.texture,
                lit.texture,
                self.waters[1][0].texture,
                self.waters[1][1].texture,
                shown.order.texture,
            ]);
            let told: [f32; PASSED] = uniforms(&[
                &told,
                &a.light.sun.to_array(),
                &a.light.sunlight.to_array(),
                &a.light.above.to_array(),
                &[a.light.mist, a.light.exposure],
                &{
                    let passed = passing.passed;
                    match turned {
                        None => [passed, smoothstep(0., 1., passed), 0.],
                        // What comes up has a shadow, too.
                        Some(_) if dawns && bare.is_some() => {
                            let [begins, over] = SHADED;
                            [passed, smoothstep(begins, over, passed), 2.]
                        }
                        Some(turned) => [passed, turned, 1.],
                    }
                },
            ]);
            self.front.pass.draw(&self.front.square, &seen, &told, 1);
        } else {
            self.front.show.draw(&self.front.square, &seen, &told, 1);
        }
        gpu::end();
    }
}

#[test]
fn a_card_that_others_need_is_left_to_them() {
    let mut pace = Pace::new();
    pace.rate = 5e7;
    let mut after =
        |seconds: f32, dt: f32| (0..(seconds / dt) as usize).fold(0., |_, _| pace.beside(dt));
    let whole = after(5., 1. / 60.);
    assert!(after(0.5, 1. / 30.) < 0.3 * whole);
    assert!(after(60., 1. / 30.) < 1.01 * whole);
    assert!(after(30., 1. / 60.) > 0.99 * whole);
}

/// Developing by a card that does so many pixels a second and draws the rest of a frame in 8 ms.
#[cfg(test)]
fn hurried_by(rate: f32) -> Pace {
    let mut pace = Pace::new();
    let mut dt = 1. / 60.;
    for _ in 0..100 {
        pace.given = pace.hurried(dt);
        dt = (pace.given / rate + 0.008).max(1. / 60.);
    }
    pace
}
#[test]
fn a_card_is_known_by_its_long_frames() {
    for rate in [2e4, 2e5, 5e6, 5e7] {
        let known = hurried_by(rate).known().unwrap();
        assert!((0.6..1.1).contains(&(known / rate)), "{rate}: {known}");
    }
    assert!(hurried_by(2e5).slow() && !hurried_by(5e6).slow());
    // A page that was hidden for a while is no slower for it.
    let mut pace = hurried_by(5e7);
    let before = pace.rate;
    pace.hurried(30.);
    assert_eq!(pace.rate, before);
}
#[test]
fn only_a_slow_card_gets_smaller_pictures() {
    let whole = 3840. * 2160.;
    let fits = |rate: f32, time, share| hurried_by(rate).fits(time, share).unwrap();
    assert!(fits(5e7, DRAFT, 1.) > whole && fits(5e7, LASTING, SHARE) > whole);
    // What comes over a draft is no smaller.
    assert!(fits(2e6, LASTING, SHARE) > fits(2e6, DRAFT, 1.));
    let phone = [fits(4e4, DRAFT, 1.), fits(4e4, LASTING_SLOW, SLOW_SHARE)];
    assert!(phone[0] < phone[1] && phone[1] < 3e5, "{phone:?}");
}
