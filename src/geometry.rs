use macroquad::prelude::*;
use miniquad::{
    Bindings, BufferLayout, BufferSource, BufferType, BufferUsage, Pipeline, ShaderMeta,
    UniformBlockLayout, UniformsSource, VertexAttribute, VertexFormat,
};

pub struct StaticGeometry {
    pipeline: Pipeline,
    shader: miniquad::ShaderId,
    chunks: Vec<(Bindings, i32)>,
}
impl StaticGeometry {
    pub fn upload(meshes: Vec<Mesh>) -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        eprintln!(
            "Static geometry: {} triangles",
            meshes.iter().map(|m| m.indices.len() / 3).sum::<usize>()
        );
        let gl = unsafe { get_internal_gl() };
        let ctx = gl.quad_context;
        let shader = ctx.new_shader(miniquad::ShaderSource::Glsl {
            vertex: "#version 100\nattribute vec3 position;attribute vec4 color;uniform mat4 mvp;varying lowp vec4 tint;varying vec3 world;void main(){gl_Position=mvp*vec4(position,1.0);tint=color;world=position;}",
            fragment: "#version 100\nprecision highp float;varying lowp vec4 tint;varying vec3 world;void main(){float grain=fract(sin(dot(floor(world.xz*130.0),vec2(127.1,311.7)))*43758.5453);float snow=smoothstep(0.22,0.45,tint.r);vec3 col=tint.rgb*(1.0+snow*(grain-0.5)*0.07);col+=vec3(0.13,0.16,0.18)*step(0.997,grain)*snow;gl_FragColor=vec4(col,tint.a);}",
        }, ShaderMeta { images:vec![], uniforms:UniformBlockLayout {uniforms:vec![UniformDesc::new("mvp",UniformType::Mat4)]} }).unwrap();
        let pipeline = ctx.new_pipeline(
            &[BufferLayout::default()],
            &[
                VertexAttribute::new("position", VertexFormat::Float3),
                VertexAttribute::new("color", VertexFormat::Float4),
            ],
            shader,
            miniquad::PipelineParams {
                depth_test: miniquad::Comparison::LessOrEqual,
                depth_write: true,
                ..Default::default()
            },
        );
        let chunks = meshes
            .into_iter()
            .map(|mesh| {
                let vertices: Vec<[f32; 7]> = mesh
                    .vertices
                    .iter()
                    .map(|v| {
                        [
                            v.position.x,
                            v.position.y,
                            v.position.z,
                            v.color[0] as f32 / 255.,
                            v.color[1] as f32 / 255.,
                            v.color[2] as f32 / 255.,
                            v.color[3] as f32 / 255.,
                        ]
                    })
                    .collect();
                let vertex_buffer = ctx.new_buffer(
                    BufferType::VertexBuffer,
                    BufferUsage::Immutable,
                    BufferSource::slice(&vertices),
                );
                let index_buffer = ctx.new_buffer(
                    BufferType::IndexBuffer,
                    BufferUsage::Immutable,
                    BufferSource::slice(&mesh.indices),
                );
                (
                    Bindings {
                        vertex_buffers: vec![vertex_buffer],
                        index_buffer,
                        images: vec![],
                    },
                    mesh.indices.len() as i32,
                )
            })
            .collect();
        Self {
            pipeline,
            shader,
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
        for (bindings, count) in &self.chunks {
            ctx.apply_bindings(bindings);
            ctx.draw(0, *count, 1);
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
        gl.quad_context.delete_pipeline(self.pipeline);
        gl.quad_context.delete_shader(self.shader);
    }
}
