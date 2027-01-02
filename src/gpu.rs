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
    /// For light brighter than white, and summed over many drawings.
    pub fn of_light(size: (u32, u32)) -> Self {
        let texture = floats(size, true);
        let pass = context().new_render_pass(texture, None);
        Self {
            texture,
            pass,
            depth: None,
            size,
        }
    }
    /// Drawing falls only in one of so many bands across it.
    pub fn strip(&self, band: u32, bands: u32) {
        let (w, h) = self.size;
        let (low, high) = (h * band / bands, h * (band + 1) / bands);
        self.within(0, low, w, high - low);
    }
    /// Drawing falls only in this part of it, told from its lower left corner.
    pub fn within(&self, x: u32, y: u32, w: u32, h: u32) {
        context().apply_scissor_rect(x as i32, y as i32, w as i32, h as i32);
    }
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
        context.apply_viewport(0, 0, self.size.0 as i32, self.size.1 as i32);
        self.within(0, 0, self.size.0, self.size.1);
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

#[cfg(target_arch = "wasm32")]
extern "C" {
    fn float_texture(texture: u32, half: i32, width: i32, height: i32);
    fn float_texels(texture: u32, row: i32, width: i32, rows: i32, texels: *const f32);
}
/// A texture of four floats to a texel, or of half as fine ones that can be drawn on.
fn floats(size: (u32, u32), half: bool) -> TextureId {
    let mut texture = 0;
    let (width, height) = (size.0 as i32, size.1 as i32);
    unsafe {
        gl::glGenTextures(1, &mut texture);
        #[cfg(target_arch = "wasm32")]
        float_texture(texture, half as i32, width, height);
        #[cfg(not(target_arch = "wasm32"))]
        {
            use gl::*;
            const GL_RGBA32F: u32 = 0x8814;
            unbound();
            glBindTexture(GL_TEXTURE_2D, texture);
            let (kind, filter) = if half {
                (GL_RGBA16F, GL_LINEAR)
            } else {
                (GL_RGBA32F, GL_NEAREST)
            };
            glTexImage2D(
                GL_TEXTURE_2D,
                0,
                kind as i32,
                width,
                height,
                0,
                GL_RGBA,
                GL_FLOAT,
                std::ptr::null(),
            );
            for (what, how) in [
                (GL_TEXTURE_MIN_FILTER, filter),
                (GL_TEXTURE_MAG_FILTER, filter),
                (GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE),
                (GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE),
            ] {
                glTexParameteri(GL_TEXTURE_2D, what, how as i32);
            }
        }
    }
    TextureId::from_raw_id(RawId::OpenGl(texture))
}
/// Miniquad remembers what it bound to the units it uses, so others bind to one it does not.
#[cfg(not(target_arch = "wasm32"))]
unsafe fn unbound() {
    gl::glActiveTexture(gl::GL_TEXTURE0 + 15);
}

/// Numbers for a shader to look up, so many texels to a row.
pub struct Numbers {
    pub texture: TextureId,
    pub rows: u32,
    width: u32,
}
impl Numbers {
    pub fn new(width: u32, rows: u32) -> Self {
        Self {
            texture: floats((width, rows), false),
            rows,
            width,
        }
    }
    /// Whole rows of texels, from one row on.
    pub fn fill(&self, row: u32, texels: &[f32]) {
        let rows = texels.len() as u32 / 4 / self.width;
        assert_eq!(rows * self.width * 4, texels.len() as u32);
        assert!(row + rows <= self.rows);
        // Only on Apple's systems is there another kind.
        #[allow(irrefutable_let_patterns)]
        let RawId::OpenGl(texture) = (unsafe { context().texture_raw_id(self.texture) }) else {
            unreachable!()
        };
        let (row, width, rows, texels) =
            (row as i32, self.width as i32, rows as i32, texels.as_ptr());
        unsafe {
            #[cfg(target_arch = "wasm32")]
            float_texels(texture, row, width, rows, texels);
            #[cfg(not(target_arch = "wasm32"))]
            {
                use gl::*;
                unbound();
                glBindTexture(GL_TEXTURE_2D, texture);
                glTexSubImage2D(
                    GL_TEXTURE_2D,
                    0,
                    0,
                    row,
                    width,
                    rows,
                    GL_RGBA,
                    GL_FLOAT,
                    texels.cast(),
                );
            }
        }
    }
}
impl Drop for Numbers {
    fn drop(&mut self) {
        context().delete_texture(self.texture);
    }
}

const BAR_HEIGHT: u32 = 80;

fn browser() -> bool {
    cfg!(target_arch = "wasm32") && !crate::screensaver()
}

/// Smallest window height that can still show this picture.
pub fn minimum_height(height: u32) -> u32 {
    if browser() {
        height.saturating_sub(2 * BAR_HEIGHT)
    } else {
        height
    }
}

/// Leave room for the browser bars to slide without discarding a picture
/// that takes many frames to make. Start large displays at their native size.
pub fn picture_size(previous: Option<(u32, u32)>) -> (u32, u32) {
    let (w, h) = window::screen_size();
    let (w, h) = ((w as u32).max(16), (h as u32).max(16));
    if !browser() || (previous.is_none() && w.min(h) >= 1000) {
        return (w, h);
    }
    // Slide the margin just enough to include a new extreme. Recentering
    // on every jump can exclude the other end of the same bar movement.
    let side = |old: u32, now: u32, margin: u32| {
        let nearest = old.clamp(now, now + 2 * margin);
        if old.abs_diff(nearest) <= margin {
            nearest
        } else {
            now + margin
        }
    };
    match previous {
        Some((width, height)) => (side(width, w, 24), side(height, h, BAR_HEIGHT)),
        None => (w + 24, h + BAR_HEIGHT),
    }
}

pub fn begin_screen((width, height): (u32, u32)) {
    let (w, h) = window::screen_size();
    let (width, height) = (width as i32, height as i32);
    context().begin_default_pass(PassAction::Nothing);
    context().apply_viewport(
        (w as i32 - width) / 2,
        (h as i32 - height) / 2,
        width,
        height,
    );
}
/// What is drawn is hidden by what was there, and hides nothing after it. Without `depth_write` miniquad
/// would not test it either.
pub fn leaving_depth(draw: impl FnOnce()) {
    unsafe { gl::glDepthMask(0) };
    draw();
    unsafe { gl::glDepthMask(1) };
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
    /// Each has one entry of its own for each instance.
    pub instances: Vec<BufferId>,
    pub indices: BufferId,
    pub count: i32,
}
impl Mesh {
    pub fn new(vertices: &[f32], indices: &[u16]) -> Self {
        Self::of(
            BufferUsage::Immutable,
            BufferSource::slice(vertices),
            indices,
        )
    }
    fn of(usage: BufferUsage, vertices: BufferSource, indices: &[u16]) -> Self {
        let context = context();
        Self {
            vertices: context.new_buffer(BufferType::VertexBuffer, usage, vertices),
            instances: vec![],
            indices: context.new_buffer(
                BufferType::IndexBuffer,
                BufferUsage::Immutable,
                BufferSource::slice(indices),
            ),
            count: indices.len() as i32,
        }
    }
    /// One whose vertices are laid anew for each picture.
    pub fn moving(floats: usize, indices: &[u16]) -> Self {
        Self::of(
            BufferUsage::Stream,
            BufferSource::empty::<f32>(floats),
            indices,
        )
    }
    pub fn lay(&self, vertices: &[f32]) {
        context().buffer_update(self.vertices, BufferSource::slice(vertices));
    }
    /// The square from -1 to 1, which covers what it is drawn on.
    pub fn square() -> Self {
        Self::new(&[-1., -1., 1., -1., 1., 1., -1., 1.], &[0, 1, 2, 0, 2, 3])
    }
    pub fn with_instances(mut self, floats: usize) -> Self {
        self.instances.push(context().new_buffer(
            BufferType::VertexBuffer,
            BufferUsage::Stream,
            BufferSource::empty::<f32>(floats),
        ));
        self
    }
    pub fn place(&self, instances: &[f32]) {
        self.place_in(0, instances);
    }
    /// What changes in one of several buffers, in the order they were asked for.
    pub fn place_in(&self, which: usize, instances: &[f32]) {
        context().buffer_update(self.instances[which], BufferSource::slice(instances));
    }
}

/// What was drawn last once more, for another part of the canvas.
pub fn draw_again(mesh: &Mesh) {
    context().draw(0, mesh.count, 1);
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
        let buffers = shader.attributes.iter().map(|one| one.buffer_index).max();
        if shader.instanced {
            layouts.resize(
                buffers.unwrap() + 1,
                BufferLayout {
                    step_func: VertexStep::PerInstance,
                    ..Default::default()
                },
            );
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
        vertex_buffers.extend(&mesh.instances);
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
