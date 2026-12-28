use macroquad::prelude::*;
use miniquad::{
    Bindings, BlendFactor, BlendState, BlendValue, BufferLayout, BufferSource, BufferType,
    BufferUsage, Equation, FilterMode, MipmapFilterMode, PassAction, Pipeline, RenderPass,
    RenderingBackend, ShaderMeta, ShaderSource, TextureId, TextureParams, TextureWrap,
    UniformBlockLayout, UniformsSource, VertexAttribute,
};

/// One indexed draw call: interleaved vertices matching the attributes, and their indices.
#[derive(Default)]
pub struct Chunk {
    pub vertices: Vec<f32>,
    pub indices: Vec<u16>,
}

/// A sheet of vertices, `columns` of them to a row, cut into chunks that share a row.
pub fn sheet<const FLOATS: usize>(
    chunks: &mut Vec<Chunk>,
    vertices: &[[f32; FLOATS]],
    columns: usize,
) {
    let rows = vertices.len() / columns;
    let per = (u16::MAX as usize / columns - 1).min(rows - 1);
    for start in (0..rows - 1).step_by(per) {
        let end = (start + per).min(rows - 1);
        let count = (end - start + 1) * columns;
        if chunks
            .last()
            .is_none_or(|c| c.vertices.len() / FLOATS + count > u16::MAX as usize)
        {
            chunks.push(Chunk::default());
        }
        let chunk = chunks.last_mut().unwrap();
        let first = chunk.vertices.len() / FLOATS;
        let part = &vertices[start * columns..(end + 1) * columns];
        chunk.vertices.extend(part.iter().flatten());
        for row in 0..end - start {
            for column in 0..columns - 1 {
                let a = (first + row * columns + column) as u16;
                let below = a + columns as u16;
                chunk
                    .indices
                    .extend([a, a + 1, below, a + 1, below + 1, below]);
            }
        }
    }
}

pub struct Look<'a> {
    pub vertex: &'a str,
    pub fragment: &'a str,
    pub attributes: &'a [VertexAttribute],
    /// By sampler name.
    pub textures: &'a [(&'a str, Texture<'a>)],
    pub blend: Blend,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Blend {
    Opaque,
    /// Turns the color's alpha into multisample coverage.
    Coverage,
    /// Laid over what is there, the color already scaled by its alpha.
    Over,
}

#[derive(Clone, Copy)]
pub struct View {
    pub matrix: Mat4,
    pub eye: Vec3,
    /// Seconds into the hour, after which what moves by it has come round.
    pub time: f32,
    /// Toward the moon as the sky shows it.
    pub moon: Vec3,
    /// Seconds into the loop of the wind's gusts.
    pub wind: f32,
}
impl View {
    /// For what needs nothing but its matrix.
    fn still(matrix: Mat4) -> Self {
        Self {
            matrix,
            eye: Vec3::ZERO,
            time: 0.,
            moon: Vec3::ZERO,
            wind: 0.,
        }
    }
    fn uniforms(&self) -> [f32; 24] {
        let mut all = [0.; 24];
        all[..16].copy_from_slice(&self.matrix.to_cols_array());
        all[16..20].copy_from_slice(&self.eye.extend(self.time).to_array());
        all[20..].copy_from_slice(&self.moon.extend(self.wind).to_array());
        all
    }
}

pub enum Texture<'a> {
    Painted(Painting),
    Drawn(&'a Drawing),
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

pub struct Drawing {
    pass: RenderPass,
    texture: TextureId,
}
impl Drop for Drawing {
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
                uniforms: vec![
                    UniformDesc::new("mvp", UniformType::Mat4),
                    UniformDesc::new("Eye", UniformType::Float4),
                    UniformDesc::new("MoonSeen", UniformType::Float4),
                ],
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
    blend: Blend,
    attributes: Vec<VertexAttribute>,
    chunks: Vec<(Bindings, i32)>,
}
impl StaticGeometry {
    pub fn upload(look: &Look, chunks: Vec<Chunk>) -> Self {
        Self::hold(look, chunks, BufferUsage::Immutable)
    }
    fn hold(look: &Look, chunks: Vec<Chunk>, usage: BufferUsage) -> Self {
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
                Texture::Drawn(drawing) => drawing.texture,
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
                color_blend: (look.blend == Blend::Over).then(|| {
                    BlendState::new(
                        Equation::Add,
                        BlendFactor::One,
                        BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                    )
                }),
                ..Default::default()
            },
        );
        let chunks = chunks
            .into_iter()
            .map(|chunk| {
                let vertex_buffer = ctx.new_buffer(
                    BufferType::VertexBuffer,
                    usage,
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
            blend: look.blend,
            attributes: look.attributes.to_vec(),
            chunks,
        }
    }

    /// The light left after passing through this geometry, projected by the matrix.
    /// The fragment shader outputs the share that passes each surface.
    pub fn shadow(&self, look: &Look, fragment: &str, matrix: Mat4, size: u32) -> Drawing {
        let names = look.textures.iter().map(|(name, _)| name.to_string());
        let shader = shader(look.vertex, fragment, names.collect());
        let multiply = BlendState::new(
            Equation::Add,
            BlendFactor::Zero,
            BlendFactor::Value(BlendValue::SourceColor),
        );
        let params = miniquad::PipelineParams {
            color_blend: Some(multiply),
            ..Default::default()
        };
        let drawing = draw_once(&[(self, shader)], params, &View::still(matrix), size, WHITE);
        unsafe { get_internal_gl() }
            .quad_context
            .delete_shader(shader);
        drawing
    }

    pub fn draw(&self, view: &View) {
        let mut gl = unsafe { get_internal_gl() };
        gl.flush();
        let ctx = gl.quad_context;
        ctx.begin_default_pass(miniquad::PassAction::Nothing);
        let coverage = self.blend == Blend::Coverage;
        if coverage {
            unsafe { miniquad::gl::glEnable(miniquad::gl::GL_SAMPLE_ALPHA_TO_COVERAGE) };
        }
        self.issue(ctx, &self.pipeline, view);
        if coverage {
            unsafe { miniquad::gl::glDisable(miniquad::gl::GL_SAMPLE_ALPHA_TO_COVERAGE) };
        }
        ctx.end_render_pass();
    }
    fn issue(&self, ctx: &mut dyn RenderingBackend, pipeline: &Pipeline, view: &View) {
        ctx.apply_pipeline(pipeline);
        ctx.apply_uniforms(UniformsSource::table(&view.uniforms()));
        for (bindings, count) in &self.chunks {
            ctx.apply_bindings(bindings);
            ctx.draw(0, *count, 1);
        }
    }
}

/// One draw call whose vertices are placed anew each frame.
pub struct MovingGeometry {
    geometry: StaticGeometry,
    floats: usize,
}
impl MovingGeometry {
    pub fn upload(look: &Look, chunk: Chunk) -> Self {
        Self {
            floats: chunk.vertices.len(),
            geometry: StaticGeometry::hold(look, vec![chunk], BufferUsage::Stream),
        }
    }
    /// Takes as many vertices as were uploaded.
    pub fn draw(&self, vertices: &[f32], view: &View) {
        assert_eq!(vertices.len(), self.floats);
        let ctx = unsafe { get_internal_gl() }.quad_context;
        let (bindings, _) = &self.geometry.chunks[0];
        ctx.buffer_update(bindings.vertex_buffers[0], BufferSource::slice(vertices));
        self.geometry.draw(view);
    }
}

/// The geometry as seen, clear where there is none, the color scaled by its alpha.
pub fn picture(parts: &[&StaticGeometry], view: &View, size: u32) -> Drawing {
    let params = miniquad::PipelineParams {
        depth_test: miniquad::Comparison::LessOrEqual,
        depth_write: true,
        // Colors come unscaled by their coverage, which would brighten every edge once filtered.
        color_blend: Some(BlendState::new(
            Equation::Add,
            BlendFactor::Value(BlendValue::SourceAlpha),
            BlendFactor::Zero,
        )),
        alpha_blend: Some(BlendState::new(
            Equation::Add,
            BlendFactor::One,
            BlendFactor::Zero,
        )),
        ..Default::default()
    };
    let parts: Vec<_> = parts.iter().map(|part| (*part, part.shader)).collect();
    draw_once(&parts, params, view, size, BLANK)
}

/// Attaches a depth renderbuffer to the bound framebuffer.
/// A depth texture would need an extension some browsers lack.
fn attach_depth(size: i32) -> u32 {
    use miniquad::gl::*;
    // WebGL 1 has no deeper format.
    let format = if cfg!(target_arch = "wasm32") {
        GL_DEPTH_COMPONENT16
    } else {
        GL_DEPTH_COMPONENT24
    };
    let mut depth = 0;
    unsafe {
        glGenRenderbuffers(1, &mut depth);
        glBindRenderbuffer(GL_RENDERBUFFER, depth);
        glRenderbufferStorage(GL_RENDERBUFFER, format, size, size);
        glFramebufferRenderbuffer(GL_FRAMEBUFFER, GL_DEPTH_ATTACHMENT, GL_RENDERBUFFER, depth);
    }
    depth
}

fn draw_once(
    parts: &[(&StaticGeometry, miniquad::ShaderId)],
    params: miniquad::PipelineParams,
    view: &View,
    size: u32,
    clear: Color,
) -> Drawing {
    let mut gl = unsafe { get_internal_gl() };
    gl.flush();
    let ctx = gl.quad_context;
    let texture = ctx.new_render_texture(mipmapped(size));
    let pass = ctx.new_render_pass(texture, None);
    ctx.begin_pass(Some(pass), PassAction::Nothing);
    let depth = params.depth_write.then(|| attach_depth(size as i32));
    ctx.clear(Some((clear.r, clear.g, clear.b, clear.a)), Some(1.), None);
    for (part, shader) in parts {
        let pipeline = ctx.new_pipeline(
            &[BufferLayout::default()],
            &part.attributes,
            *shader,
            params,
        );
        part.issue(ctx, &pipeline, view);
        ctx.delete_pipeline(pipeline);
    }
    if let Some(depth) = depth {
        unsafe { miniquad::gl::glDeleteRenderbuffers(1, &depth) };
    }
    ctx.end_render_pass();
    ctx.texture_generate_mipmaps(texture);
    Drawing { pass, texture }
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
