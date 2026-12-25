use macroquad::prelude::*;
use miniquad::{
    Bindings, BufferLayout, BufferSource, BufferType, BufferUsage, FilterMode, MipmapFilterMode,
    Pipeline, ShaderMeta, ShaderSource, TextureId, TextureParams, UniformBlockLayout,
    UniformsSource, VertexAttribute,
};

/// One indexed draw call: interleaved vertices matching the attributes, and their indices.
#[derive(Default)]
pub struct Chunk {
    pub vertices: Vec<f32>,
    pub indices: Vec<u16>,
}

pub struct Look<'a> {
    pub vertex: &'a str,
    pub fragment: &'a str,
    pub attributes: &'a [VertexAttribute],
    pub cutout: Option<&'a Cutout>,
}

/// A square RGBA texture for the `Atlas` sampler, whose alpha becomes multisample coverage.
pub struct Cutout {
    pub texels: Vec<u8>,
    pub size: u32,
}

pub struct StaticGeometry {
    pipeline: Pipeline,
    shader: miniquad::ShaderId,
    cutout: Option<TextureId>,
    chunks: Vec<(Bindings, i32)>,
}
impl StaticGeometry {
    pub fn upload(look: Look, chunks: Vec<Chunk>) -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        eprintln!(
            "Static geometry: {} triangles",
            chunks.iter().map(|c| c.indices.len() / 3).sum::<usize>()
        );
        let gl = unsafe { get_internal_gl() };
        let ctx = gl.quad_context;
        let cutout = look.cutout.map(|cutout| {
            let texture = ctx.new_texture_from_data_and_format(
                &cutout.texels,
                TextureParams {
                    width: cutout.size,
                    height: cutout.size,
                    min_filter: FilterMode::Linear,
                    mag_filter: FilterMode::Linear,
                    mipmap_filter: MipmapFilterMode::Linear,
                    allocate_mipmaps: true,
                    ..Default::default()
                },
            );
            ctx.texture_generate_mipmaps(texture);
            texture
        });
        let shader = ctx
            .new_shader(
                ShaderSource::Glsl {
                    vertex: look.vertex,
                    fragment: look.fragment,
                },
                ShaderMeta {
                    images: cutout.iter().map(|_| "Atlas".into()).collect(),
                    uniforms: UniformBlockLayout {
                        uniforms: vec![UniformDesc::new("mvp", UniformType::Mat4)],
                    },
                },
            )
            .unwrap();
        let pipeline = ctx.new_pipeline(
            &[BufferLayout::default()],
            look.attributes,
            shader,
            miniquad::PipelineParams {
                depth_test: miniquad::Comparison::LessOrEqual,
                depth_write: true,
                // A browser blends the page behind the canvas through its alpha.
                color_write: (true, true, true, false),
                ..Default::default()
            },
        );
        let chunks = chunks
            .into_iter()
            .map(|chunk| {
                let vertex_buffer = ctx.new_buffer(
                    BufferType::VertexBuffer,
                    BufferUsage::Immutable,
                    BufferSource::slice(&chunk.vertices),
                );
                let index_buffer = ctx.new_buffer(
                    BufferType::IndexBuffer,
                    BufferUsage::Immutable,
                    BufferSource::slice(&chunk.indices),
                );
                (
                    Bindings {
                        vertex_buffers: vec![vertex_buffer],
                        index_buffer,
                        images: cutout.into_iter().collect(),
                    },
                    chunk.indices.len() as i32,
                )
            })
            .collect();
        Self {
            pipeline,
            shader,
            cutout,
            chunks,
        }
    }
    pub fn draw(&self, matrix: Mat4) {
        let mut gl = unsafe { get_internal_gl() };
        gl.flush();
        let ctx = gl.quad_context;
        ctx.begin_default_pass(miniquad::PassAction::Nothing);
        ctx.apply_pipeline(&self.pipeline);
        ctx.apply_uniforms(UniformsSource::table(&matrix.to_cols_array()));
        if self.cutout.is_some() {
            unsafe { miniquad::gl::glEnable(miniquad::gl::GL_SAMPLE_ALPHA_TO_COVERAGE) };
        }
        for (bindings, count) in &self.chunks {
            ctx.apply_bindings(bindings);
            ctx.draw(0, *count, 1);
        }
        if self.cutout.is_some() {
            unsafe { miniquad::gl::glDisable(miniquad::gl::GL_SAMPLE_ALPHA_TO_COVERAGE) };
        }
        ctx.end_render_pass();
    }
}
impl Drop for StaticGeometry {
    fn drop(&mut self) {
        let gl = unsafe { get_internal_gl() };
        for (binding, _) in &self.chunks {
            for vertex in &binding.vertex_buffers {
                gl.quad_context.delete_buffer(*vertex);
            }
            gl.quad_context.delete_buffer(binding.index_buffer);
        }
        if let Some(texture) = self.cutout {
            gl.quad_context.delete_texture(texture);
        }
        gl.quad_context.delete_pipeline(self.pipeline);
        gl.quad_context.delete_shader(self.shader);
    }
}
