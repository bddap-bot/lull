//! What light and weather each stop of the year has. No two years have the same.
use crate::gpu::uniforms;
use lull::loam_state::{chance, flow, snow, Year, STOPS};
use macroquad::miniquad::UniformType;
use macroquad::prelude::{vec3, Vec3};

#[derive(Clone, Copy)]
pub struct Light {
    /// Toward the sun.
    pub sun: Vec3,
    pub sunlight: Vec3,
    pub above: Vec3,
    /// Leaves in the crowns, snow, wetness, frost.
    pub weather: [f32; 4],
    pub gold: f32,
    pub moss: f32,
    pub mist: f32,
    pub exposure: f32,
    pub ice: f32,
    pub flow: f32,
}

/// What of it `season.glsl` knows.
pub const LIGHT: [(&str, UniformType); 6] = [
    ("Sun", UniformType::Float3),
    ("Sunlight", UniformType::Float3),
    ("Above", UniformType::Float3),
    ("Weather", UniformType::Float4),
    ("Gold", UniformType::Float1),
    ("Moss", UniformType::Float1),
];
pub const LIGHT_FLOATS: usize = 15;
impl Light {
    pub fn told(&self) -> [f32; LIGHT_FLOATS] {
        uniforms(&[
            &self.sun.to_array(),
            &self.sunlight.to_array(),
            &self.above.to_array(),
            &self.weather,
            &[self.gold, self.moss],
        ])
    }
}

struct Mood {
    sun: f32,
    warm: f32,
    above: [f32; 3],
    leaves: f32,
    wet: f32,
    frost: f32,
    gold: f32,
    moss: f32,
    mist: f32,
    ice: f32,
}

const MOODS: [Mood; STOPS as usize] = [
    // The first thaw: a pale sun, the last snow.
    Mood {
        sun: 7.5,
        warm: 0.35,
        above: [0.95, 1.02, 1.12],
        leaves: 0.05,
        wet: 0.8,
        frost: 0.,
        gold: 0.,
        moss: 0.55,
        mist: 0.30,
        ice: 0.06,
    },
    Mood {
        sun: 8.5,
        warm: 0.45,
        above: [1.00, 1.05, 1.06],
        leaves: 0.15,
        wet: 0.45,
        frost: 0.,
        gold: 0.,
        moss: 0.75,
        mist: 0.16,
        ice: 0.,
    },
    Mood {
        sun: 8.0,
        warm: 0.45,
        above: [0.88, 0.98, 0.74],
        leaves: 0.65,
        wet: 0.4,
        frost: 0.,
        gold: 0.,
        moss: 0.95,
        mist: 0.12,
        ice: 0.,
    },
    // High summer: deep shade, hot coins of sun.
    Mood {
        sun: 9.5,
        warm: 0.62,
        above: [0.70, 0.76, 0.56],
        leaves: 1.,
        wet: 0.25,
        frost: 0.,
        gold: 0.,
        moss: 0.85,
        mist: 0.10,
        ice: 0.,
    },
    // After rain.
    Mood {
        sun: 2.6,
        warm: 0.5,
        above: [0.80, 0.88, 0.74],
        leaves: 1.,
        wet: 1.,
        frost: 0.,
        gold: 0.1,
        moss: 1.,
        mist: 0.42,
        ice: 0.,
    },
    Mood {
        sun: 8.5,
        warm: 0.78,
        above: [0.80, 0.80, 0.54],
        leaves: 0.85,
        wet: 0.5,
        frost: 0.,
        gold: 0.5,
        moss: 0.9,
        mist: 0.26,
        ice: 0.,
    },
    // Leaf fall.
    Mood {
        sun: 8.0,
        warm: 0.85,
        above: [0.90, 0.84, 0.62],
        leaves: 0.55,
        wet: 0.45,
        frost: 0.,
        gold: 1.,
        moss: 0.8,
        mist: 0.17,
        ice: 0.,
    },
    Mood {
        sun: 1.4,
        warm: 0.4,
        above: [0.88, 0.92, 0.96],
        leaves: 0.15,
        wet: 1.,
        frost: 0.,
        gold: 0.8,
        moss: 0.8,
        mist: 0.48,
        ice: 0.,
    },
    Mood {
        sun: 6.0,
        warm: 0.7,
        above: [0.86, 0.95, 1.12],
        leaves: 0.05,
        wet: 0.2,
        frost: 0.9,
        gold: 0.,
        moss: 0.6,
        mist: 0.35,
        ice: 0.15,
    },
    Mood {
        sun: 0.7,
        warm: 0.2,
        above: [0.92, 0.98, 1.08],
        leaves: 0.02,
        wet: 0.3,
        frost: 0.2,
        gold: 0.,
        moss: 0.5,
        mist: 0.45,
        ice: 0.35,
    },
    // Deep winter: gold on blue.
    Mood {
        sun: 6.5,
        warm: 0.85,
        above: [0.66, 0.82, 1.12],
        leaves: 0.02,
        wet: 0.15,
        frost: 0.5,
        gold: 0.,
        moss: 0.45,
        mist: 0.18,
        ice: 0.34,
    },
    Mood {
        sun: 1.2,
        warm: 0.3,
        above: [0.86, 0.92, 0.98],
        leaves: 0.02,
        wet: 0.9,
        frost: 0.,
        gold: 0.,
        moss: 0.5,
        mist: 0.50,
        ice: 0.25,
    },
];

pub fn light(stop: u64) -> Light {
    let year = Year::of(stop);
    let mood = &MOODS[(stop % STOPS) as usize];
    let c = |k: u64| chance(stop, k + 900) - 0.5;
    // It stands lower in winter, and somewhere else at each stop.
    let high = 0.80 + 0.16 * ((year.phase - 0.25) * std::f32::consts::TAU).cos() + 0.10 * c(1);
    let turn = -2.45 + 0.75 * c(2);
    let sun = vec3(turn.sin() * high.cos(), high.sin(), turn.cos() * high.cos());
    let warm = mood.warm + 0.2 * c(3);
    let hue = Vec3::ONE.lerp(vec3(1.18, 0.96, 0.62), warm);
    let bright = mood.sun * (1. + 0.5 * c(4));
    let mist = (mood.mist * (1. + 0.9 * c(5))).clamp(0., 1.);
    Light {
        sun,
        sunlight: hue * bright,
        above: Vec3::from(mood.above) * (1. + 0.24 * c(6)),
        weather: [
            mood.leaves,
            snow(year.phase),
            (mood.wet + 0.4 * c(7)).clamp(0., 1.),
            mood.frost,
        ],
        gold: mood.gold,
        moss: mood.moss,
        mist,
        exposure: 1.32 - 0.84 * snow(year.phase) - 0.16 * mood.frost * (1. - snow(year.phase)),
        ice: mood.ice,
        flow: (flow(year.phase) + 0.2 * c(8)).clamp(0., 1.),
    }
}
