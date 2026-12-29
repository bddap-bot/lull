use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::audio::{load_sound_from_bytes, play_sound, stop_sound, PlaySoundParams, Sound};
use lull::ribbons_audio::{pitches, strike, string};
use lull::ribbons_orbits::{shown, Orbits, BODIES, PAIRS, RADIUS, TRAIL};
use macroquad::experimental::coroutines::start_coroutine;
use macroquad::prelude::*;
use miniquad::{
    Bindings, BlendFactor, BlendState, BlendValue, BufferId, BufferLayout, BufferSource,
    BufferType, BufferUsage, Equation, Pipeline, ShaderMeta, ShaderSource, UniformBlockLayout,
    VertexAttribute, VertexFormat,
};

/// Half the height of the view.
const REACH: f32 = 1.25 * RADIUS as f32;
const ALPHA: f32 = 0.5;
/// Where a ribbon twists, which makes its folds glow.
const TWIST_ALPHA: f32 = 0.92;
const CORNERS: usize = PAIRS * TRAIL * 6;

/// By pitch, struck at the left and at the right.
type Strings = Arc<Mutex<HashMap<i32, [Sound; 2]>>>;

/// Place, depth and color.
type Corner = [f32; 7];

pub struct Ribbons {
    orbits: Orbits,
    /// Loaded once the piece is first shown.
    strings: Option<Strings>,
    pipeline: Pipeline,
    bindings: Bindings,
    vertices: Vec<Corner>,
    trail: Vec<[Corner; BODIES]>,
}

impl super::Place for Ribbons {
    async fn open() -> Self {
        Self::new(crate::epoch() / 3600)
    }
    fn frame(&mut self, _: f64, heard: bool) {
        self.draw(macroquad::prelude::get_frame_time(), heard);
    }
    fn hush(&mut self) {
        Self::hush(self);
    }
}
impl Ribbons {
    pub fn new(seed: u64) -> Self {
        let ctx = unsafe { get_internal_gl() }.quad_context;
        let shader = ctx
            .new_shader(
                ShaderSource::Glsl {
                    vertex: include_str!("vertex.glsl"),
                    fragment: include_str!("fragment.glsl"),
                },
                ShaderMeta {
                    images: vec![],
                    uniforms: UniformBlockLayout { uniforms: vec![] },
                },
            )
            .unwrap();
        let pipeline = ctx.new_pipeline(
            &[BufferLayout::default()],
            &[
                VertexAttribute::new("position", VertexFormat::Float3),
                VertexAttribute::new("color0", VertexFormat::Float4),
            ],
            shader,
            miniquad::PipelineParams {
                depth_test: miniquad::Comparison::LessOrEqual,
                depth_write: true,
                color_blend: Some(BlendState::new(
                    Equation::Add,
                    BlendFactor::One,
                    BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                )),
                ..Default::default()
            },
        );
        let indices: Vec<u16> = (0..CORNERS as u16).collect();
        let vertex_buffer: BufferId = ctx.new_buffer(
            BufferType::VertexBuffer,
            BufferUsage::Stream,
            BufferSource::empty::<Corner>(CORNERS),
        );
        let index_buffer = ctx.new_buffer(
            BufferType::IndexBuffer,
            BufferUsage::Immutable,
            BufferSource::slice(&indices),
        );
        Self {
            orbits: Orbits::new(seed),
            strings: None,
            pipeline,
            bindings: Bindings {
                vertex_buffers: vec![vertex_buffer],
                index_buffer,
                images: vec![],
            },
            vertices: vec![],
            trail: Vec::with_capacity(TRAIL + 1),
        }
    }

    pub fn hush(&self) {
        if let Some(strings) = &self.strings {
            strings
                .lock()
                .unwrap()
                .values()
                .flatten()
                .for_each(stop_sound);
        }
    }

    pub fn draw(&mut self, dt: f32, heard: bool) {
        self.orbits.advance(dt.min(0.1) as f64);
        let strings = self.strings.get_or_insert_with(|| {
            let strings = Strings::default();
            start_coroutine(load(strings.clone()));
            strings
        });
        let moments = self.orbits.moments.iter().filter(|_| heard);
        for strike in moments.map(|moment| strike(moment, self.orbits.ground())) {
            if let Some(sounds) = strings.lock().unwrap().get(&strike.pitch) {
                for (sound, volume) in sounds.iter().zip([strike.left, strike.right]) {
                    let looped = false;
                    play_sound(sound, PlaySoundParams { looped, volume });
                }
            }
        }

        let ground = self.orbits.ground();
        let [r, g, b] = shown(ground, 0.38, 0.33);
        clear_background(Color::new(r, g, b, 1.));
        let (w, h) = (screen_width(), screen_height());
        let scale = vec2((h / w).min(1.), (w / h).min(1.)) / REACH;

        self.trail.clear();
        self.trail.extend(self.orbits.shown().map(|(age, records)| {
            // What is older lies on top.
            let depth = 0.9 - 1.8 * age / TRAIL as f32;
            records.map(|record| {
                let at = record.place.as_vec2() * scale;
                let [r, g, b] = record.color;
                [at.x, at.y, depth, r, g, b, ALPHA]
            })
        }));
        self.vertices.clear();
        for a in 0..PAIRS {
            for pair in self.trail.windows(2) {
                let newer = [pair[0][a], pair[0][a + 1]];
                let older = [pair[1][a], pair[1][a + 1]];
                self.vertices.extend(sweep(newer, older));
            }
        }
        let mut gl = unsafe { get_internal_gl() };
        gl.flush();
        let ctx = gl.quad_context;
        ctx.buffer_update(
            self.bindings.vertex_buffers[0],
            BufferSource::slice(&self.vertices),
        );
        ctx.begin_default_pass(miniquad::PassAction::Nothing);
        ctx.apply_pipeline(&self.pipeline);
        ctx.apply_bindings(&self.bindings);
        ctx.draw(0, CORNERS as i32, 1);
        ctx.end_render_pass();
    }
}

/// One a frame while the piece runs, so that nothing waits for them.
async fn load(strings: Strings) {
    for pitch in pitches() {
        let [left, right] = string(pitch);
        if let (Ok(left), Ok(right)) = (
            load_sound_from_bytes(&left).await,
            load_sound_from_bytes(&right).await,
        ) {
            strings.lock().unwrap().insert(pitch, [left, right]);
        }
        next_frame().await;
    }
}

/// Two triangles for what a ribbon's edge sweeps in a step. An edge that turns within its own
/// length sweeps two that meet at the point it turns about.
fn sweep([a, b]: [Corner; 2], [c, d]: [Corner; 2]) -> [Corner; 6] {
    let at = |corner: Corner| vec2(corner[0], corner[1]);
    let (along, other) = (at(b) - at(a), at(d) - at(c));
    let across = along.perp_dot(other);
    let gap = at(c) - at(a);
    let (t, u) = (gap.perp_dot(other) / across, gap.perp_dot(along) / across);
    let inside = 0.0..1.;
    if inside.contains(&t) && inside.contains(&u) {
        let mut pivot: Corner = std::array::from_fn(|i| {
            let first = a[i] + (b[i] - a[i]) * t;
            let second = c[i] + (d[i] - c[i]) * u;
            (first + second) / 2.
        });
        pivot[6] = TWIST_ALPHA;
        [a, c, pivot, b, d, pivot]
    } else {
        [a, c, d, a, d, b]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sweep_covers_exactly_what_the_edge_passes() {
        let corner = |x, y| [x, y, 0., 0., 0., 0., 0.];
        let area = |corners: [Corner; 6]| -> f32 {
            let [a, b, c, d, e, f] = corners.map(|corner| vec2(corner[0], corner[1]));
            ((b - a).perp_dot(c - a).abs() + (e - d).perp_dot(f - d).abs()) / 2.
        };
        let edge = [corner(0., 0.), corner(1., 0.)];
        assert_eq!(area(sweep(edge, [corner(0., 1.), corner(1., 1.)])), 1.);
        assert_eq!(area(sweep(edge, [corner(0., -1.), corner(1., 1.)])), 0.5);
        assert_eq!(area(sweep(edge, edge)), 0.);
    }
}
