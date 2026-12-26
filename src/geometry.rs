use macroquad::prelude::*;
use miniquad::{
    Bindings, BlendFactor, BlendState, BlendValue, BufferLayout, BufferSource, BufferType,
    BufferUsage, Equation, FilterMode, MipmapFilterMode, PassAction, Pipeline, RenderPass,
    ShaderMeta, ShaderSource, TextureId, TextureParams, TextureWrap, UniformBlockLayout,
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
    /// By sampler name.
    pub textures: &'a [(&'a str, Texture<'a>)],
    /// Turns the color's alpha into multisample coverage.
    pub cutout: bool,
}

pub enum Texture<'a> {
    Painted(Painting),
    Projected(&'a Shadow),
}

/// A square RGBA texture.
pub struct Painting {
    pub texels: Vec<u8>,
    pub size: u32,
    pub wrap: TextureWrap,
}
impl Painting {
    fn upload(&self) -> TextureId {
        let ctx = unsafe { get_internal_gl() }.quad_context;
        let texture = ctx.new_texture_from_data_and_format(
            &self.texels,
            TextureParams {
                wrap: self.wrap,
                ..mipmapped(self.size)
            },
        );
        ctx.texture_generate_mipmaps(texture);
        texture
    }
}

fn mipmapped(size: u32) -> TextureParams {
    TextureParams {
        width: size,
        height: size,
        min_filter: FilterMode::Linear,
        mag_filter: FilterMode::Linear,
        mipmap_filter: MipmapFilterMode::Linear,
        allocate_mipmaps: true,
        ..Default::default()
    }
}

/// How much light passes through some geometry, seen along one direction.
pub struct Shadow {
    pass: RenderPass,
    texture: TextureId,
}
impl Drop for Shadow {
    fn drop(&mut self) {
        let gl = unsafe { get_internal_gl() };
        gl.quad_context.delete_render_pass(self.pass);
    }
}

fn shader(vertex: &str, fragment: &str, textures: Vec<String>) -> miniquad::ShaderId {
    let ctx = unsafe { get_internal_gl() }.quad_context;
    ctx.new_shader(
        ShaderSource::Glsl { vertex, fragment },
        ShaderMeta {
            images: textures,
            uniforms: UniformBlockLayout {
                uniforms: vec![UniformDesc::new("mvp", UniformType::Mat4)],
            },
        },
    )
    .unwrap()
}

pub struct StaticGeometry {
    pipeline: Pipeline,
    shader: miniquad::ShaderId,
    /// Painted for this geometry alone.
    owned: Vec<TextureId>,
    cutout: bool,
    chunks: Vec<(Bindings, i32)>,
}
impl StaticGeometry {
    pub fn upload(look: &Look, chunks: Vec<Chunk>) -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        eprintln!(
            "Static geometry: {} triangles",
            chunks.iter().map(|c| c.indices.len() / 3).sum::<usize>()
        );
        let gl = unsafe { get_internal_gl() };
        let ctx = gl.quad_context;
        let mut owned = vec![];
        let images: Vec<TextureId> = look
            .textures
            .iter()
            .map(|(_, texture)| match texture {
                Texture::Painted(painting) => {
                    owned.push(painting.upload());
                    owned[owned.len() - 1]
                }
                Texture::Projected(shadow) => shadow.texture,
            })
            .collect();
        let names = look.textures.iter().map(|(name, _)| name.to_string());
        let shader = shader(look.vertex, look.fragment, names.collect());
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
                        images: images.clone(),
                    },
                    chunk.indices.len() as i32,
                )
            })
            .collect();
        Self {
            pipeline,
            shader,
            owned,
            cutout: look.cutout,
            chunks,
        }
    }

    /// The light left after passing through this geometry, projected by the matrix.
    /// The fragment shader outputs the share that passes each surface.
    pub fn shadow(&self, look: &Look, fragment: &str, matrix: Mat4, size: u32) -> Shadow {
        let names = look.textures.iter().map(|(name, _)| name.to_string());
        let shader = shader(look.vertex, fragment, names.collect());
        let mut gl = unsafe { get_internal_gl() };
        gl.flush();
        let ctx = gl.quad_context;
        let multiply = BlendState::new(
            Equation::Add,
            BlendFactor::Zero,
            BlendFactor::Value(BlendValue::SourceColor),
        );
        let pipeline = ctx.new_pipeline(
            &[BufferLayout::default()],
            look.attributes,
            shader,
            miniquad::PipelineParams {
                color_blend: Some(multiply),
                ..Default::default()
            },
        );
        let texture = ctx.new_render_texture(mipmapped(size));
        let pass = ctx.new_render_pass(texture, None);
        ctx.begin_pass(Some(pass), PassAction::clear_color(1., 1., 1., 1.));
        ctx.apply_pipeline(&pipeline);
        ctx.apply_uniforms(UniformsSource::table(&matrix.to_cols_array()));
        for (bindings, count) in &self.chunks {
            ctx.apply_bindings(bindings);
            ctx.draw(0, *count, 1);
        }
        ctx.end_render_pass();
        ctx.texture_generate_mipmaps(texture);
        ctx.delete_pipeline(pipeline);
        ctx.delete_shader(shader);
        Shadow { pass, texture }
    }
    pub fn draw(&self, matrix: Mat4) {
        let mut gl = unsafe { get_internal_gl() };
        gl.flush();
        let ctx = gl.quad_context;
        ctx.begin_default_pass(miniquad::PassAction::Nothing);
        ctx.apply_pipeline(&self.pipeline);
        ctx.apply_uniforms(UniformsSource::table(&matrix.to_cols_array()));
        if self.cutout {
            unsafe { miniquad::gl::glEnable(miniquad::gl::GL_SAMPLE_ALPHA_TO_COVERAGE) };
        }
        for (bindings, count) in &self.chunks {
            ctx.apply_bindings(bindings);
            ctx.draw(0, *count, 1);
        }
        if self.cutout {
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
        for texture in self.owned.drain(..) {
            gl.quad_context.delete_texture(texture);
        }
        gl.quad_context.delete_pipeline(self.pipeline);
        gl.quad_context.delete_shader(self.shader);
    }
}
