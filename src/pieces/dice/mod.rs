use lull::dice_physics::Dance;
use macroquad::prelude::*;

pub struct Dice {
    material: Material,
    planes: Vec<Vec<Vec4>>,
    dance: Dance,
    time: f64,
}

fn planes(kind: usize) -> Vec<Vec4> {
    let phi = (1. + 5_f32.sqrt()) / 2.;
    let mut vertices = Vec::new();
    match kind {
        0 => {
            for p in [
                vec3(1., 1., 1.),
                vec3(1., -1., -1.),
                vec3(-1., 1., -1.),
                vec3(-1., -1., 1.),
            ] {
                vertices.push(p);
            }
        }
        1 | 3 => {
            for x in [-1., 1.] {
                for y in [-1., 1.] {
                    for z in [-1., 1.] {
                        vertices.push(vec3(x, y, z));
                    }
                }
            }
            if kind == 3 {
                for a in [-1., 1.] {
                    for b in [-1., 1.] {
                        vertices.extend([
                            vec3(0., a / phi, b * phi),
                            vec3(a / phi, b * phi, 0.),
                            vec3(b * phi, 0., a / phi),
                        ]);
                    }
                }
            }
        }
        2 => {
            for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
                vertices.extend([axis, -axis]);
            }
        }
        _ => {
            for a in [-1., 1.] {
                for b in [-1., 1.] {
                    vertices.extend([
                        vec3(0., a, b * phi),
                        vec3(a, b * phi, 0.),
                        vec3(b * phi, 0., a),
                    ]);
                }
            }
        }
    }
    for v in &mut vertices {
        *v = v.normalize() * 0.78;
    }
    let mut result: Vec<Vec4> = Vec::new();
    for i in 0..vertices.len() {
        for j in i + 1..vertices.len() {
            for k in j + 1..vertices.len() {
                let n = (vertices[j] - vertices[i])
                    .cross(vertices[k] - vertices[i])
                    .normalize_or_zero();
                if n.length_squared() < 0.9 {
                    continue;
                }
                let n = if n.dot(vertices[i]) < 0. { -n } else { n };
                let d = n.dot(vertices[i]);
                if vertices.iter().any(|v| n.dot(*v) > d + 0.0001) {
                    continue;
                }
                if !result.iter().any(|p| p.truncate().dot(n) > 0.9999) {
                    result.push(n.extend(d));
                }
            }
        }
    }
    result
}

impl Dice {
    pub fn new() -> Self {
        let material = load_material(
            ShaderSource::Glsl {
                vertex: include_str!("vertex.glsl"),
                fragment: include_str!("fragment.glsl"),
            },
            MaterialParams {
                uniforms: vec![
                    UniformDesc::new("Resolution", UniformType::Float2),
                    UniformDesc::new("Center", UniformType::Float3),
                    UniformDesc::new("Rotation", UniformType::Mat4),
                    UniformDesc::new("Planes", UniformType::Float4).array(20),
                    UniformDesc::new("FaceCount", UniformType::Int1),
                    UniformDesc::new("Time", UniformType::Float1),
                    UniformDesc::new("Tint", UniformType::Float3),
                    UniformDesc::new("WorldHeight", UniformType::Float1),
                ],
                ..Default::default()
            },
        )
        .unwrap();
        Self {
            material,
            planes: (0..5).map(planes).collect(),
            dance: Dance::default(),
            time: 0.,
        }
    }
    pub fn draw(&mut self, dt: f32) {
        let dt = dt.min(0.1);
        self.time += dt as f64;
        self.dance.advance(dt as f64);
        clear_background(Color::new(0.018, 0.028, 0.048, 1.));
        let w = screen_width();
        let h = screen_height();
        let world_height = 6.2_f32.max(10.8 * h / w);
        self.material.set_uniform("Resolution", vec2(w, h));
        self.material.set_uniform("WorldHeight", world_height);
        self.material
            .set_uniform("Time", ((self.time * 0.27) % std::f64::consts::TAU) as f32);
        let mut order = [0, 1, 2, 3, 4];
        order.sort_by(|a, b| {
            self.dance.bodies[*a]
                .position
                .z
                .total_cmp(&self.dance.bodies[*b].position.z)
        });
        for i in order {
            let b = self.dance.bodies[i];
            let spin = b.spin.as_vec3();
            let rotation = Quat::from_axis_angle(
                spin.normalize(),
                ((self.time * spin.length() as f64 + i as f64 * 0.73) % std::f64::consts::TAU)
                    as f32,
            );
            self.material.set_uniform("Center", b.position.as_vec3());
            self.material
                .set_uniform("Rotation", Mat4::from_quat(rotation.inverse()));
            self.material
                .set_uniform("FaceCount", self.planes[i].len() as i32);
            let mut padded = [Vec4::ZERO; 20];
            padded[..self.planes[i].len()].copy_from_slice(&self.planes[i]);
            self.material.set_uniform_array("Planes", &padded);
            self.material.set_uniform(
                "Tint",
                [
                    vec3(1., 0.66, 0.30),
                    vec3(0.45, 0.78, 1.),
                    vec3(0.70, 0.58, 1.),
                    vec3(1., 0.77, 0.43),
                    vec3(0.44, 0.94, 0.83),
                ][i],
            );
            let scale = h / world_height;
            let p = b.position.as_vec3();
            gl_use_material(&self.material);
            draw_rectangle(
                w * 0.5 + (p.x - 0.82) * scale,
                h * 0.5 - (p.y + 0.82) * scale,
                1.64 * scale,
                1.64 * scale,
                WHITE,
            );
            gl_use_default_material();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn regular_solids_have_the_expected_faces() {
        for (i, count) in [4, 6, 8, 12, 20].iter().enumerate() {
            let p = planes(i);
            assert_eq!(p.len(), *count);
            for face in &p {
                assert!((face.w - p[0].w).abs() < 1e-5);
            }
        }
    }
}
