//! Mushrooms that come up as the year passes from one picture to the next.
use super::ground::EYE;
use super::light::{LIGHT, LIGHT_FLOATS};
use super::scene::{Moving, RISING};
use super::{view, Plate, VIEW, VIEW_FLOATS};
use crate::gpu::{uniforms, Canvas, Mesh, Program, Shader};
use lull::noise::smoothstep;
use macroquad::miniquad::*;
use macroquad::prelude::Vec3;

const TOLD: usize = VIEW_FLOATS + LIGHT_FLOATS + 14;
/// How much of the passage a mushroom that has come up takes to give way to the picture it is cut from,
/// to either side.
pub const SOFT: f32 = 0.03;

/// A mushroom as it stands on a picture, in 0..1 from its lower left corner.
pub struct Cut {
    pub moving: Moving,
    rect: [f32; 4],
    foot: [f32; 2],
}
impl Cut {
    pub fn new(moving: Moving, size: (u32, u32)) -> Self {
        let told = view(size);
        let [right, up, ahead] = [9, 12, 15].map(|i| Vec3::from_slice(&told[i..i + 3]));
        let on = |p: Vec3| {
            let p = p - EYE;
            let far = p.dot(ahead);
            [(right, told[0]), (up, told[1])].map(|(way, half)| p.dot(way) / far / half * 0.5 + 0.5)
        };
        let mut rect = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        for [u, v] in moving.bounds.corners().map(on) {
            rect = [
                rect[0].min(u),
                rect[1].min(v),
                rect[2].max(u),
                rect[3].max(v),
            ];
        }
        // As much more as the lens may blur it by.
        let more = [0, 1].map(|i| told[2] / told[3] / told[i] * 0.5);
        Self {
            foot: on(moving.from),
            rect: [
                rect[0] - more[0],
                rect[1] - more[1],
                rect[2] + more[0],
                rect[3] + more[1],
            ],
            moving,
        }
    }
    /// The pixels it may be seen on: left, bottom, right and top.
    pub fn pixels(&self, (w, h): (u32, u32)) -> [u32; 4] {
        let [left, bottom, right, top] = self.rect;
        // The rays at the edge of the lens and of a pixel go somewhat further.
        let on = |at: f32, side: u32, more: f32| {
            (at * side as f32 + more).clamp(0., side as f32).round() as u32
        };
        [
            on(left, w, -4.),
            on(bottom, h, -4.),
            on(right, w, 4.),
            on(top, h, 4.),
        ]
    }
}

pub struct Rise {
    square: Mesh,
    program: Program,
}

impl Rise {
    pub fn new(air: &str) -> Self {
        let mut told = VIEW.to_vec();
        told.extend(LIGHT);
        told.extend([
            ("Sway", UniformType::Float4),
            ("Rect", UniformType::Float4),
            ("Foot", UniformType::Float4),
            ("Which", UniformType::Float2),
        ]);
        let over = Some(BlendState::new(
            Equation::Add,
            BlendFactor::One,
            BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
        ));
        Self {
            square: Mesh::square(),
            program: Program::new(Shader {
                vertex: include_str!("rise.vert"),
                fragment: &format!(
                    "#version 100\nprecision highp float;\n{air}{}",
                    include_str!("rise.frag")
                ),
                attributes: &[VertexAttribute::new("position", VertexFormat::Float2)],
                instanced: false,
                uniforms: &told,
                textures: &["Sky", "Lit", "Order", "Bare", "Sunny", "Dapples", "Grain"],
                params: PipelineParams {
                    color_blend: over,
                    alpha_blend: over,
                    ..Default::default()
                },
            }),
        }
    }

    /// Draws nothing, so that the card has the program ready.
    pub fn practice(&self, grain: TextureId) {
        self.program.draw(&self.square, &[grain; 7], &[0.; TOLD], 1);
    }

    /// Those that are neither unseen nor fully there, onto the canvas begun.
    pub fn draw(
        &self,
        (to, bare, sun): (&Plate, &Canvas, &Canvas),
        passed: f32,
        [dapples, grain]: [TextureId; 2],
        sway: [f32; 4],
    ) {
        let [sky, lit, ..] = &to.layers;
        let kept = [sky, lit, &to.order].map(|canvas| canvas.texture);
        let seen = [&kept[..], &[bare.texture, sun.texture, dapples, grain]].concat();
        for cut in &to.cuts {
            let at = cut.moving.rises;
            let whole = at + RISING;
            let grown = ((passed - at) / (whole - SOFT - at)).clamp(0., 1.);
            if grown <= 0. || passed >= whole + SOFT {
                continue;
            }
            // Fast at first, and wider only as it opens.
            let tall = 1. - (1. - grown).powi(3);
            let wide = tall * (0.7 + 0.3 * smoothstep(0.3, 1., grown));
            // How far off is what of it is nearest: a cap may hang out before what it stands on.
            let from = cut.moving.from.distance(EYE);
            let corners = cut.moving.bounds.corners().map(|p| p.distance(EYE));
            let near = corners.into_iter().fold(f32::MAX, f32::min);
            let told: [f32; TOLD] = uniforms(&[
                &view(to.size),
                &to.light.told(),
                &sway,
                &cut.rect,
                &cut.foot,
                &[wide, tall, cut.moving.which as f32],
                &[near + (from - near) * (1. - tall)],
            ]);
            self.program.draw(&self.square, &seen, &told, 1);
        }
    }
}
