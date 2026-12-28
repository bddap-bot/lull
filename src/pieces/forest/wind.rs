//! The wind that is heard, as it moves the forest.
use super::{glsl, EYE};
use lull::forest_audio::{BEATS, CALM};
use std::f32::consts::TAU;

/// How fast gusts cross the forest, in metres a second.
const PACE: f32 = 4.;

pub fn shader() -> String {
    format!(
        "const vec4 BEATS=vec4({});\nconst vec4 STRENGTHS=vec4({});\nconst vec4 PHASES=vec4({});\n\
         const float CALM={CALM:?};\nconst float PACE={PACE:?};\nconst vec2 HEARD=vec2({});\n{}",
        glsl(&BEATS.map(|beat| beat.turns as f32 * TAU / 3600.)),
        glsl(&BEATS.map(|beat| beat.strength)),
        glsl(&BEATS.map(|beat| beat.phase)),
        glsl(&[EYE.x, EYE.z]),
        include_str!("wind.glsl"),
    )
}
