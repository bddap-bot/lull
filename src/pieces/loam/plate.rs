//! The still part of the picture, developed a tile at a time where nobody sees it.
use super::ground::{level, place_of, EYE};
use super::light::{Light, LIGHT, LIGHT_FLOATS};
use super::rise::Cut;
use super::{view, VIEW, VIEW_FLOATS};
use crate::gpu::{self, uniforms, Canvas, Mesh, Program, Shader};
use macroquad::miniquad::*;
use macroquad::prelude::{vec3, Vec3};
use std::collections::HashSet;

/// What the crowns light, what the sun does, the same of the creek's bed, and what the creek
/// mirrors. The two lights are kept apart so that the sun can move over the picture.
pub const LAYERS: usize = 5;
/// Those, and how things are painted, which only finishing needs.
const SUMS: usize = LAYERS + 1;
const TILE: u32 = 64;
/// About how much each costs, against the first.
const COST: [f32; SUMS] = [1., 0.45, 1.1, 0.6, 1., 0.25];

/// How wide and high the picture is of what the creek mirrors, which ripples soften.
fn mirror(size: (u32, u32)) -> u32 {
    (size.1 / 2).clamp(128, 768).next_multiple_of(TILE)
}
fn canvases<const N: usize>(size: (u32, u32)) -> [Canvas; N] {
    let mirror = mirror(size);
    std::array::from_fn(|i| Canvas::of_light(if i == 4 { (mirror, mirror) } else { size }))
}

/// Lower left corners of the tiles of a canvas, those in the middle first.
fn tiles((w, h): (u32, u32), wanted: impl Fn(u32, u32) -> bool) -> Vec<(u32, u32)> {
    let mut all: Vec<_> = (0..h.div_ceil(TILE))
        .flat_map(|j| (0..w.div_ceil(TILE)).map(move |i| (i * TILE, j * TILE)))
        .filter(|(x, y)| wanted(*x, *y))
        .collect();
    let off = |(x, y): &(u32, u32)| {
        (x + TILE / 2).abs_diff(w / 2).pow(2) + (y + TILE / 2).abs_diff(h / 2).pow(2)
    };
    all.sort_by_key(off);
    all
}

/// The tiles any of the creek is seen in, or beside.
fn creek(size: (u32, u32)) -> HashSet<(u32, u32)> {
    const SAMPLES: (u32, u32) = (64, 600);
    const BESIDE: f32 = 48.;
    let told = view(size);
    let [right, up, ahead] = [9, 12, 15].map(|i| Vec3::from_slice(&told[i..i + 3]));
    let mut wet = HashSet::new();
    for j in 0..=SAMPLES.1 {
        for i in 0..=SAMPLES.0 {
            // More of them near.
            let along = (j as f32 / SAMPLES.1 as f32).powi(2);
            let (x, away) = place_of(i as f32 / SAMPLES.0 as f32, along);
            let p = vec3(x, level(away), -away) - EYE;
            let far = p.dot(ahead);
            if far < 0.5 {
                continue;
            }
            let at = [
                (p.dot(right) / far / told[0] * 0.5 + 0.5) * size.0 as f32,
                (p.dot(up) / far / told[1] * 0.5 + 0.5) * size.1 as f32,
            ];
            for (dx, dy) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
                let tile = |at: f32| (at.max(0.) as u32) / TILE * TILE;
                wet.insert((tile(at[0] + dx * BESIDE), tile(at[1] + dy * BESIDE)));
            }
        }
    }
    wet
}

/// Sums turn upon turn.
pub struct Darkroom {
    pub size: (u32, u32),
    sums: [Canvas; SUMS],
    /// What finishing works on between its passes.
    drafts: [Canvas; 2],
    tiles: [Vec<(u32, u32)>; SUMS],
    /// The two lights of the ground as it is before the new mushrooms of a stop are there, and of which
    /// stop.
    pub bare: [Canvas; 2],
    pub bare_of: Option<u64>,
    /// Whether that is what is being summed.
    barely: bool,
    /// Whole turns all have had, and where in the present one it is.
    pub turns: u32,
    layer: usize,
    tile: usize,
}

impl Darkroom {
    pub fn new(size: (u32, u32)) -> Self {
        let creek = creek(size);
        let creek = |x: u32, y: u32| creek.contains(&(x, y));
        // Only what lies above the level is mirrored, which is a square stood on its corner.
        let mirror = mirror(size);
        let above = |x: u32, y: u32| {
            let half = mirror as i32 / 2;
            let off = |a: u32| (a as i32 - half).max(half - a as i32 - TILE as i32).max(0);
            off(x) + off(y) < half
        };
        let whole = |_: u32, _: u32| true;
        let mut room = Self {
            size,
            sums: canvases(size),
            drafts: std::array::from_fn(|_| Canvas::of_light(size)),
            tiles: [
                tiles(size, whole),
                tiles(size, whole),
                tiles(size, creek),
                tiles(size, creek),
                tiles((mirror, mirror), above),
                tiles(size, whole),
            ],
            bare: std::array::from_fn(|_| Canvas::of_light(size)),
            bare_of: None,
            barely: false,
            turns: 0,
            layer: 0,
            tile: 0,
        };
        room.clear(false);
        room
    }

    /// Begins anew, on the ground without its new mushrooms or on everything.
    pub fn clear(&mut self, barely: bool) {
        self.barely = barely;
        for sum in &self.sums {
            sum.begin(Some([0.; 4]));
            gpu::end();
        }
        self.turns = 0;
        (self.layer, self.tile) = (0, 0);
    }

    /// Whether every layer has had as many turns as it should beside the first.
    fn between(&self) -> bool {
        self.layer == 0 && self.tile == 0
    }

    /// Tiles of one layer up to the end of its turn, for so much at most; tells about how much
    /// they cost, in pixels of the first layer.
    fn some(&mut self, tools: &Develop, light: &Light, most: f32) -> f32 {
        let sum = &self.sums[self.layer];
        let told = tools.uniforms(sum.size, self.turns, self.layer, self.barely, light);
        let cost = (TILE * TILE) as f32 * COST[self.layer];
        let many = ((most / cost).ceil() as usize).max(1);
        let tiles = &self.tiles[self.layer][self.tile..];
        let tiles = &tiles[..many.min(tiles.len())];
        // To begin a pass costs more than a tile does, so all of them share one.
        sum.begin(None);
        for (i, (x, y)) in tiles.iter().enumerate() {
            sum.within(*x, *y, TILE.min(sum.size.0 - x), TILE.min(sum.size.1 - y));
            if i == 0 {
                tools.program.draw(&tools.square, &tools.textures, &told, 1);
            } else {
                gpu::draw_again(&tools.square);
            }
        }
        gpu::end();
        self.tile += tiles.len();
        let spent = cost * tiles.len() as f32;
        if self.tile == self.tiles[self.layer].len() {
            self.tile = 0;
            self.layer = match self.layer {
                1 if self.barely => LAYERS,
                layer => (layer + 1) % SUMS,
            };
            self.turns += (self.layer == 0) as u32;
        }
        spent
    }

    /// Spends about so much, and stops early between turns once there have been enough.
    pub fn work(&mut self, tools: &Develop, light: &Light, spend: f32, enough: u32) {
        let mut spent = 0.;
        while spent < spend && !self.whole(enough) {
            spent += self.some(tools, light, spend - spent);
        }
    }
    pub fn whole(&self, enough: u32) -> bool {
        self.turns >= enough && self.between()
    }

    /// One band of one pass that smooths a layer, the last of them onto `last`.
    fn smooth(
        &self,
        tools: &Develop,
        (layer, pass, passes): (usize, usize, usize),
        band: u32,
        last: &Canvas,
    ) {
        let kind = match passes - pass {
            1 if passes > 1 => 2.,
            1 | 2 => 1.,
            _ => 0.,
        };
        let from = match pass {
            0 => &self.sums[layer],
            _ => &self.drafts[(pass - 1) % 2],
        };
        let to = match pass + 1 == passes {
            true => last,
            false => &self.drafts[pass % 2],
        };
        let turns = self.turns as f32;
        // The crowns' light comes from everywhere and is the noisiest; what the mirror has is
        // seen through ripples.
        let noisy = [1.1, 0.7, 1.2, 0.8, 4.][layer];
        let unlike = noisy / turns.sqrt() / (1 << pass) as f32;
        let told: [f32; 15] = uniforms(&[
            &[to.size.0 as f32, to.size.1 as f32],
            &[turns, turns, turns, (layer == 1) as u32 as f32],
            &[
                (1 << pass) as f32,
                unlike.max(0.01),
                (pass == 0) as u32 as f32,
                kind,
            ],
            &view(self.size)[..4],
            &[(layer > 1) as u32 as f32],
        ]);
        to.begin(None);
        to.strip(band, BANDS);
        let seen = [from, &self.sums[LAYERS], &self.sums[1]].map(|canvas| canvas.texture);
        tools.finish.draw(&tools.square, &seen, &told, 1);
        gpu::end();
    }

    /// Makes a band more of the ground without its new mushrooms, and tells whether that was the last.
    pub fn bare_band(&self, tools: &Develop, band: u32) -> bool {
        let work = WORK[(band / BANDS) as usize];
        self.smooth(tools, work, band % BANDS, &self.bare[work.0]);
        let left = WORK.iter().filter(|(layer, ..)| *layer < self.bare.len());
        band + 1 == left.count() as u32 * BANDS
    }
}

/// What is needed to develop.
pub struct Develop {
    pub square: Mesh,
    pub program: Program,
    pub finish: Program,
    pub order: Program,
    pub spread: Program,
    pub textures: [TextureId; 5],
    pub things: f32,
    pub measured: [f32; 4],
}

const TOLD: usize = VIEW_FLOATS + LIGHT_FLOATS + 8;

impl Develop {
    fn uniforms(
        &self,
        size: (u32, u32),
        turn: u32,
        layer: usize,
        barely: bool,
        light: &Light,
    ) -> [f32; TOLD] {
        uniforms(&[
            &view(size),
            &light.told(),
            &[turn as f32, layer as f32, self.things, barely as u32 as f32],
            &self.measured,
        ])
    }
    fn told() -> Vec<(&'static str, UniformType)> {
        let mut told = VIEW.to_vec();
        told.extend(LIGHT);
        told.extend([
            ("Turn", UniformType::Float1),
            ("Layer", UniformType::Float1),
            ("Things", UniformType::Float1),
            ("Bare", UniformType::Float1),
            ("Measured", UniformType::Float4),
        ]);
        told
    }
    /// The last texture is the crowns, or what else is named.
    pub fn program(fragment: &str, adds: bool, last: &str) -> Program {
        let blend =
            adds.then(|| BlendState::new(Equation::Add, BlendFactor::One, BlendFactor::One));
        Program::new(Shader {
            vertex: include_str!("square.vert"),
            fragment,
            attributes: &[VertexAttribute::new("position", VertexFormat::Float2)],
            instanced: false,
            uniforms: &Self::told(),
            textures: &["Nodes", "Faces", "Tops", "Grain", last],
            params: PipelineParams {
                color_blend: blend,
                alpha_blend: blend,
                ..Default::default()
            },
        })
    }
    /// Makes small and soft.
    pub fn spreader() -> Program {
        Program::new(Shader {
            vertex: include_str!("square.vert"),
            fragment: "#version 100
precision highp float;
varying vec2 At;
uniform vec2 Texel;
uniform sampler2D From;
void main() {
 vec4 sum=vec4(0); float all=0.0;
 for(int y=-6;y<=6;y++) for(int x=-6;x<=6;x++) {
  vec2 o=vec2(x,y)*0.5; float w=exp(-dot(o,o)*0.35);
  sum+=w*max(texture2D(From,At+o*Texel),0.0); all+=w;
 }
 gl_FragColor=min(sum/all*1.6,1.0);
}",
            attributes: &[VertexAttribute::new("position", VertexFormat::Float2)],
            instanced: false,
            uniforms: &[("Texel", UniformType::Float2)],
            textures: &["From"],
            params: Default::default(),
        })
    }
    pub fn finisher() -> Program {
        Program::new(Shader {
            vertex: include_str!("square.vert"),
            fragment: concat!(
                "#version 100\nprecision highp float;\n",
                include_str!("depth.glsl"),
                include_str!("finish.frag")
            ),
            attributes: &[VertexAttribute::new("position", VertexFormat::Float2)],
            instanced: false,
            uniforms: &[
                ("Size", UniformType::Float2),
                ("Turns", UniformType::Float4),
                ("Pass", UniformType::Float4),
                ("Lens", UniformType::Float4),
                ("Part", UniformType::Float1),
            ],
            textures: &["From", "Plain", "Far"],
            params: Default::default(),
        })
    }
}

/// A finished picture of one stop.
pub struct Plate {
    pub stop: u64,
    pub light: Light,
    pub size: (u32, u32),
    /// The layers, then when each thing takes its place as the year passes into this stop.
    pub layers: [Canvas; LAYERS],
    pub order: Canvas,
    pub cuts: Vec<Cut>,
    /// How far the wind moves what is round each spot, much smaller.
    pub nods: Canvas,
    pub cells: Vec<f32>,
}

/// A plate as it is made from the sums, some of it each frame.
pub struct Finishing {
    pub plate: Plate,
    band: u32,
}
const BANDS: u32 = 12;
/// The order is worked out by many rays through each pixel, so less of it at a time.
const ORDER_BANDS: u32 = 60;
const SMALLER: u32 = 8;
/// Which layer is smoothed, in which pass of how many.
const WORK: [(usize, usize, usize); 10] = [
    (0, 0, 4),
    (0, 1, 4),
    (0, 2, 4),
    (0, 3, 4),
    (1, 0, 3),
    (1, 1, 3),
    (1, 2, 3),
    (2, 0, 1),
    (3, 0, 1),
    // The mirror is of another size than the drafts, so it has one pass.
    (4, 0, 1),
];

impl Finishing {
    /// On the canvases of a plate that is no longer needed, if there is one.
    pub fn new(
        stop: u64,
        light: Light,
        size: (u32, u32),
        (cells, cuts): (Vec<f32>, Vec<Cut>),
        spare: Option<Plate>,
    ) -> Self {
        let plate = match spare.filter(|spare| spare.size == size) {
            Some(spare) => Plate {
                stop,
                light,
                cells,
                cuts,
                ..spare
            },
            None => Plate {
                stop,
                light,
                size,
                layers: canvases(size),
                order: Canvas::of_light(size),
                nods: Canvas::of_light((size.0.div_ceil(SMALLER), size.1.div_ceil(SMALLER))),
                cells,
                cuts,
            },
        };
        Self { plate, band: 0 }
    }
    /// Makes one band more, and tells whether that was the last. `before` is the picture it will
    /// take the place of.
    pub fn band(&mut self, room: &Darkroom, tools: &Develop, before: Option<&Plate>) -> bool {
        assert_eq!(room.size, self.plate.size);
        const FILTERED: u32 = BANDS * WORK.len() as u32;
        let (work, band) = match self.band.checked_sub(FILTERED) {
            None => ((self.band / BANDS) as usize, self.band % BANDS),
            Some(band) => (WORK.len(), band),
        };
        if let Some(&(layer, ..)) = WORK.get(work) {
            room.smooth(tools, WORK[work], band, &self.plate.layers[layer]);
        } else {
            let to = &self.plate.order;
            to.begin(None);
            to.strip(band, ORDER_BANDS);
            let bare = room.bare_of == Some(self.plate.stop);
            let told = tools.uniforms(to.size, 0, bare as usize, false, &self.plate.light);
            let mut seen = tools.textures;
            if let Some(before) = before.filter(|before| before.size == to.size) {
                seen[4] = before.order.texture;
            }
            tools.order.draw(&tools.square, &seen, &told, 1);
            gpu::end();
        }
        self.band += 1;
        if self.band < FILTERED + ORDER_BANDS {
            return false;
        }
        let to = &self.plate.nods;
        to.begin(None);
        let told = [1. / to.size.0 as f32, 1. / to.size.1 as f32];
        tools
            .spread
            .draw(&tools.square, &[self.plate.order.texture], &told, 1);
        gpu::end();
        true
    }
}
