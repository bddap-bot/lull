use crate::audio::{load_sound_from_bytes, play_sound, stop_sound, PlaySoundParams, Sound};
use crate::slowly::slowly;
use lull::dice_physics::{geometry::FaceChamber, Dance};
use macroquad::experimental::coroutines::start_coroutine;
use macroquad::prelude::*;
use std::sync::{Arc, Mutex};

pub struct Dice {
    /// Made while the dice already tumble.
    sound: Arc<Mutex<Option<Sound>>>,
    playing: bool,
    material: Material,
    planes: Vec<Vec<Vec4>>,
    chambers: Vec<FaceChamber>,
    dance: Dance,
    time: f64,
}

impl super::Place for Dice {
    async fn open() -> Self {
        Self::new()
    }
    fn frame(&mut self, _: f64, heard: bool) {
        if heard && !self.playing {
            if let Some(sound) = &*self.sound.lock().unwrap() {
                let (looped, volume) = (true, 0.45);
                play_sound(sound, PlaySoundParams { looped, volume });
                self.playing = true;
            }
        }
        self.draw(macroquad::prelude::get_frame_time());
    }
    fn hush(&mut self) {
        if let Some(sound) = &*self.sound.lock().unwrap() {
            stop_sound(sound);
        }
        self.playing = false;
    }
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
                    UniformDesc::new("FaceAxes", UniformType::Float4).array(20),
                    UniformDesc::new("ChamberMirrors", UniformType::Float4),
                    UniformDesc::new("EdgeScale", UniformType::Float1),
                    UniformDesc::new("Time", UniformType::Float1),
                    UniformDesc::new("Tint", UniformType::Float3),
                    UniformDesc::new("WorldHeight", UniformType::Float1),
                    UniformDesc::new("Radius", UniformType::Float1),
                ],
                ..Default::default()
            },
        )
        .unwrap();
        let dance = Dance::default();
        let planes = dance
            .solids
            .iter()
            .zip(&dance.bodies)
            .map(|(s, b)| {
                s.faces
                    .iter()
                    .map(|(n, d)| n.as_vec3().extend((d * b.radius) as f32))
                    .collect()
            })
            .collect();
        let chambers = dance.solids.iter().map(FaceChamber::new).collect();
        let sound = Arc::new(Mutex::new(None));
        let made = sound.clone();
        start_coroutine(async move {
            let file = slowly(0.25, lull::dice_audio::soundscape()).await;
            *made.lock().unwrap() = load_sound_from_bytes(&file).await.ok();
        });
        Self {
            sound,
            playing: false,
            chambers,
            material,
            planes,
            dance,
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
        // The dance is wider than it is high, so a tall screen sees it from an eye lying on its side.
        let (across, up, roll) = if h > w {
            (4.8, 8.4, std::f32::consts::FRAC_PI_2)
        } else {
            (8.4, 4.8, 0.)
        };
        let world_height = (across * h / w).max(up);
        self.material.set_uniform("Resolution", vec2(w, h));
        self.material.set_uniform("WorldHeight", world_height);
        self.material
            .set_uniform("Time", ((self.time * 0.27) % std::f64::consts::TAU) as f32);
        let view = Quat::from_rotation_z(0.12 + roll)
            * Quat::from_rotation_x(-0.22)
            * Quat::from_rotation_y(0.24);
        let mut bodies = self.dance.render_bodies();
        for b in &mut bodies {
            b.position = (view * b.position.as_vec3()).as_dvec3();
            b.orientation = (view * b.orientation.as_quat()).as_dquat();
        }
        let mut order = [0, 1, 2, 3, 4];
        order.sort_by(|a, b| bodies[*a].position.z.total_cmp(&bodies[*b].position.z));
        for i in order {
            let b = bodies[i];
            let rotation = b.orientation.as_quat();
            self.material.set_uniform("Radius", b.radius as f32);
            self.material.set_uniform("Center", b.position.as_vec3());
            self.material
                .set_uniform("Rotation", Mat4::from_quat(rotation.inverse()));
            self.material
                .set_uniform("FaceCount", self.planes[i].len() as i32);
            let mut padded = [Vec4::ZERO; 20];
            padded[..self.planes[i].len()].copy_from_slice(&self.planes[i]);
            self.material.set_uniform_array("Planes", &padded);
            let chamber = &self.chambers[i];
            for (out, axis) in padded.iter_mut().zip(&chamber.axes) {
                *out = axis.as_vec3().extend((chamber.apothem * b.radius) as f32);
            }
            self.material.set_uniform_array("FaceAxes", &padded);
            let [first, second] = chamber.mirrors;
            self.material.set_uniform(
                "ChamberMirrors",
                vec4(
                    first.x as f32,
                    first.y as f32,
                    second.x as f32,
                    second.y as f32,
                ),
            );
            self.material
                .set_uniform("EdgeScale", chamber.edge_scale as f32);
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
            let r = b.radius as f32 * 1.03;
            let near = 6.0 / (6.0 - p.z - r);
            let far = 6.0 / (6.0 - p.z + r);
            let x0 = ((p.x - r) * near).min((p.x - r) * far);
            let x1 = ((p.x + r) * near).max((p.x + r) * far);
            let y0 = ((p.y - r) * near).min((p.y - r) * far);
            let y1 = ((p.y + r) * near).max((p.y + r) * far);
            gl_use_material(&self.material);
            draw_rectangle(
                w * 0.5 + x0 * scale,
                h * 0.5 - y1 * scale,
                (x1 - x0) * scale,
                (y1 - y0) * scale,
                WHITE,
            );
            gl_use_default_material();
        }
    }
}
