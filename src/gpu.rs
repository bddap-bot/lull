//! Pictures drawn into textures, each by one shader over the whole of it or over a mesh.
use crate::geometry::attach_depth;
use macroquad::miniquad::*;
use macroquad::prelude::get_internal_gl;

fn context() -> &'static mut dyn RenderingBackend {
    unsafe { get_internal_gl() }.quad_context
}

/// Ends macroquad's own batch, so that what follows is drawn after it.
pub fn flush() {
    unsafe { get_internal_gl() }.flush();
}

pub struct Canvas {
    pub texture: TextureId,
    pass: RenderPass,
    depth: Option<u32>,
    pub size: (u32, u32),
}
impl Canvas {
    pub fn new(size: (u32, u32), filter: FilterMode, depth: bool) -> Self {
        let context = context();
        let texture = context.new_render_texture(TextureParams {
            width: size.0,
            height: size.1,
            min_filter: filter,
            mag_filter: filter,
            ..Default::default()
        });
        let pass = context.new_render_pass(texture, None);
        context.begin_pass(Some(pass), PassAction::Nothing);
        let depth = depth.then(|| attach_depth(size.0 as i32, size.1 as i32));
        context.clear(Some((0., 0., 0., 1.)), depth.map(|_| 1.), None);
        context.end_render_pass();
        Self {
            texture,
            pass,
            depth,
            size,
        }
    }
    pub fn begin(&self, clear: Option<[f32; 4]>) {
        let context = context();
        context.begin_pass(Some(self.pass), PassAction::Nothing);
        if let Some([r, g, b, a]) = clear {
            // A piece before may have left alpha masked.
            unsafe { gl::glColorMask(1, 1, 1, 1) };
            context.clear(Some((r, g, b, a)), Some(1.), None);
        }
    }
}
impl Drop for Canvas {
    fn drop(&mut self) {
        if let Some(depth) = &self.depth {
            unsafe { gl::glDeleteRenderbuffers(1, depth) };
        }
        // Its texture goes with it.
        context().delete_render_pass(self.pass);
    }
}

pub fn begin_screen() {
    context().begin_default_pass(PassAction::Nothing);
}
pub fn end() {
    context().end_render_pass();
}

pub fn texture(
    size: (u32, u32),
    texels: &[u8],
    filter: FilterMode,
    wrap: TextureWrap,
) -> TextureId {
    context().new_texture_from_data_and_format(
        texels,
        TextureParams {
            width: size.0,
            height: size.1,
            min_filter: filter,
            mag_filter: filter,
            wrap,
            ..Default::default()
        },
    )
}
pub fn update(texture: TextureId, texels: &[u8]) {
    context().texture_update(texture, texels);
}

pub struct Mesh {
    pub vertices: BufferId,
    /// One entry of its own for each instance.
    pub instances: Option<BufferId>,
    pub indices: BufferId,
    pub count: i32,
}
impl Mesh {
    pub fn new(vertices: &[f32], indices: &[u16]) -> Self {
        let context = context();
        Self {
            vertices: context.new_buffer(
                BufferType::VertexBuffer,
                BufferUsage::Immutable,
                BufferSource::slice(vertices),
            ),
            instances: None,
            indices: context.new_buffer(
                BufferType::IndexBuffer,
                BufferUsage::Immutable,
                BufferSource::slice(indices),
            ),
            count: indices.len() as i32,
        }
    }
    /// The square from -1 to 1, which covers what it is drawn on.
    pub fn square() -> Self {
        Self::new(&[-1., -1., 1., -1., 1., 1., -1., 1.], &[0, 1, 2, 0, 2, 3])
    }
    pub fn with_instances(mut self, floats: usize) -> Self {
        self.instances = Some(context().new_buffer(
            BufferType::VertexBuffer,
            BufferUsage::Stream,
            BufferSource::empty::<f32>(floats),
        ));
        self
    }
    pub fn place(&self, instances: &[f32]) {
        context().buffer_update(self.instances.unwrap(), BufferSource::slice(instances));
    }
}

pub struct Shader<'a> {
    pub vertex: &'a str,
    pub fragment: &'a str,
    pub attributes: &'a [VertexAttribute],
    pub instanced: bool,
    pub uniforms: &'a [(&'a str, UniformType)],
    pub textures: &'a [&'a str],
    pub params: PipelineParams,
}

pub struct Program {
    pipeline: Pipeline,
    floats: usize,
}
impl Program {
    pub fn new(shader: Shader) -> Self {
        let context = context();
        let made = context
            .new_shader(
                ShaderSource::Glsl {
                    vertex: shader.vertex,
                    fragment: shader.fragment,
                },
                ShaderMeta {
                    images: shader
                        .textures
                        .iter()
                        .map(|name| name.to_string())
                        .collect(),
                    uniforms: UniformBlockLayout {
                        uniforms: shader
                            .uniforms
                            .iter()
                            .map(|(name, kind)| UniformDesc::new(name, *kind))
                            .collect(),
                    },
                },
            )
            .unwrap_or_else(|error| panic!("{error}"));
        let mut layouts = vec![BufferLayout::default()];
        if shader.instanced {
            layouts.push(BufferLayout {
                step_func: VertexStep::PerInstance,
                ..Default::default()
            });
        }
        Self {
            pipeline: context.new_pipeline(&layouts, shader.attributes, made, shader.params),
            floats: shader
                .uniforms
                .iter()
                .map(|(_, kind)| kind.size() / 4)
                .sum(),
        }
    }
    /// Draws the mesh so many times over, on what was begun.
    pub fn draw<const N: usize>(
        &self,
        mesh: &Mesh,
        textures: &[TextureId],
        uniforms: &[f32; N],
        times: usize,
    ) {
        assert_eq!(self.floats, N);
        let context = context();
        context.apply_pipeline(&self.pipeline);
        let mut vertex_buffers = vec![mesh.vertices];
        vertex_buffers.extend(mesh.instances);
        context.apply_bindings(&Bindings {
            vertex_buffers,
            index_buffer: mesh.indices,
            images: textures.to_vec(),
        });
        context.apply_uniforms(UniformsSource::table(uniforms));
        context.draw(0, mesh.count, times as i32);
    }
}

/// Uniforms one after another, in the order their shader was told of them.
pub fn uniforms<const N: usize>(parts: &[&[f32]]) -> [f32; N] {
    let all = parts.concat();
    all.try_into()
        .unwrap_or_else(|all: Vec<f32>| panic!("{} uniforms for {N}", all.len()))
}
