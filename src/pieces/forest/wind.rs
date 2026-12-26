//! The wind that is heard, as it moves the forest.
use super::{glsl, EYE};
use lull::forest_audio::{BEATS, CALM, LOOP};
use std::f32::consts::TAU;

/// How fast gusts cross the forest, in metres a second.
const PACE: f32 = 4.;
/// How far the wind may hold back or hurry to fall in with the sound, in seconds each second.
/// Hurrying more would carry the snow upwind as a gust dies.
const YIELD: (f64, f64) = (-0.8, 0.35);

/// Keeps to the gusts of the sound for as long as it plays, and blows on without it.
#[derive(Default)]
pub struct Wind {
    time: f64,
    /// How far the sound's clock is ahead of the scene's.
    ahead: f64,
    played: Option<f64>,
}

impl Wind {
    /// Seconds into the loop of gusts, given how much of the sound has played.
    pub fn blow(&mut self, time: f64, played: Option<f64>) -> f32 {
        let elapsed = (time - self.time).max(0.);
        self.time = time;
        // A browser holds the sound's clock still until a gesture.
        let playing = played.filter(|_| played != self.played);
        self.played = played;
        let period = LOOP as f64;
        if let Some(played) = playing {
            // Whichever way round the loop is sooner done.
            let back = period * YIELD.0 / (YIELD.0 - YIELD.1);
            let behind = (played - time - self.ahead + back).rem_euclid(period) - back;
            if behind.abs() > 0.05 {
                self.ahead += behind.clamp(YIELD.0 * elapsed, YIELD.1 * elapsed);
            }
        }
        (time + self.ahead).rem_euclid(period) as f32
    }
}

pub fn shader() -> String {
    format!(
        "const vec4 BEATS=vec4({});\nconst vec4 STRENGTHS=vec4({});\nconst vec4 PHASES=vec4({});\n\
         const float CALM={CALM:?};\nconst float PACE={PACE:?};\nconst vec2 HEARD=vec2({});\n{}",
        glsl(&BEATS.map(|beat| beat.turns as f32 * TAU / LOOP)),
        glsl(&BEATS.map(|beat| beat.strength)),
        glsl(&BEATS.map(|beat| beat.phase)),
        glsl(&[EYE.x, EYE.z]),
        include_str!("wind.glsl"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use lull::forest_audio::gust;

    #[test]
    fn the_wind_falls_in_with_the_sound_without_a_jolt() {
        for began in [3., 17.3, 31., 46.] {
            let mut wind = Wind::default();
            let mut phase = wind.blow(0., None);
            for frame in 1..6000 {
                let time = frame as f64 / 60.;
                let played = (time > began).then_some(time - began);
                let next = wind.blow(time, played);
                let pace = (next - phase).rem_euclid(LOOP) * 60.;
                assert!((0.19..1.36).contains(&pace), "{frame}: {pace}");
                phase = next;
                if time > began + 43. {
                    let heard = gust((time - began) as f32);
                    assert!((gust(phase) - heard).abs() < 0.02, "{began} {time}");
                }
            }
        }
    }

    #[test]
    fn gusts_still_come_while_the_sound_is_held() {
        let mut wind = Wind::default();
        let gusts: Vec<f32> = (0..60 * 48)
            .map(|frame| gust(wind.blow(frame as f64 / 60., Some(0.))))
            .collect();
        let strongest = gusts.iter().copied().fold(0., f32::max);
        let weakest = gusts.iter().copied().fold(1., f32::min);
        assert!(strongest > 0.85 && weakest < 0.32, "{weakest} {strongest}");
    }
}
