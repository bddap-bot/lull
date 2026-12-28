//! The hollow asteroid, its burning island and the smoke, in metres and seconds. The axis lies
//! along z, a radius above the lowest ground.
use crate::noise::{fractal, hash, mix, noise, smoothstep};
use std::f64::consts::TAU;

pub const RADIUS: f32 = 1000.;
/// From the eye to the end wall.
pub const LENGTH: f32 = 4200.;
pub const GRAVITY: f64 = 9.81;
/// The middle of the burning island: along the ground from the lowest line, then along the axis.
pub const FIRE: [f32; 2] = [-196., 520.];
/// How high the light of the flames comes from.
pub const FLAMES: f32 = 52.;

pub fn angular_speed() -> f64 {
    (GRAVITY / RADIUS as f64).sqrt()
}

/// How far the world has turned, which is how far the moon has turned about its own middle.
pub fn turned(seconds: f64) -> f32 {
    (seconds * angular_speed()).rem_euclid(TAU) as f32
}

/// How hard the island burns, about 1. The picture, the smoke and the sound all follow it.
pub fn blaze(seconds: f64) -> f32 {
    let beat = |period: f64, phase: f64| (seconds * TAU / period + phase).sin() as f32;
    1. + 0.16 * beat(23.7, 0.4)
        + 0.12 * beat(9.1, 1.9)
        + 0.07 * beat(3.3, 0.) * beat(17.3, 2.)
        + 0.05 * beat(1.27, 1.) * beat(5.9, 0.7)
}

struct Island {
    at: [f32; 2],
    reach: [f32; 2],
    height: f32,
}
const ISLANDS: [Island; 6] = [
    Island {
        at: FIRE,
        reach: [74., 46.],
        height: 9.,
    },
    Island {
        at: [-318., 610.],
        reach: [36., 30.],
        height: 6.,
    },
    Island {
        at: [-92., 830.],
        reach: [58., 30.],
        height: 7.,
    },
    Island {
        at: [128., 1080.],
        reach: [80., 44.],
        height: 9.,
    },
    Island {
        at: [-300., 1500.],
        reach: [120., 60.],
        height: 14.,
    },
    Island {
        at: [46., 2100.],
        reach: [130., 80.],
        height: 14.,
    },
];

/// Height of the ground over the water, `u` metres around from the lowest line and `z` along.
pub fn ground(u: f32, z: f32) -> f32 {
    let around = std::f32::consts::PI * RADIUS;
    let rough = fractal(u / 170. + 40., z / 170. + 9., 5) - 0.5;
    let left = 470. + 130. * (noise(z / 420., 3.7) - 0.5) + 60. * (noise(z / 120., 8.1) - 0.5);
    let far_right =
        430. + 150. * (noise(z / 500., 21.3) - 0.5) + 50. * (noise(z / 130., 5.5) - 0.5);
    // The near bank closes the view on the right.
    let near = 23. + 0.055 * z + 7. * (noise(z / 34., 2.2) - 0.5);
    let right = mix(near, far_right, smoothstep(150., 560., z));
    let head = smoothstep(2700., 3300., z);
    let ashore = if u < 0. { -u - left } else { u - right } + head * 900.;
    let inland = ashore.max(0.);
    let shelf = if u > 0. && z < 400. { 0.16 } else { 0.10 };
    let hills = 62. * (1. - (-inland / 420.).exp()) * (0.45 + fractal(u / 330., z / 330., 4));
    let mut height = if ashore < 0. {
        (ashore * 0.06).max(-9.)
    } else {
        (inland * shelf).min(5. + inland * 0.03) + hills + rough * (inland * 0.2).min(34.)
    };
    // Beyond the hills the rest of the way around is a map of lakes and uplands.
    let beyond = smoothstep(1150., 1500., u.abs());
    if beyond > 0. {
        // The two ways around meet overhead.
        let turn = u / around * std::f32::consts::PI;
        let (s, c) = turn.sin_cos();
        let far = fractal(s * 2.3 + 11., c * 2.3 + z / 760., 6);
        height = mix(height, (far - 0.47) * 260., beyond);
    }
    for island in &ISLANDS {
        let (x, y) = (
            (u - island.at[0]) / island.reach[0],
            (z - island.at[1]) / island.reach[1],
        );
        let edge = 0.42 * (fractal(u / 19. + island.at[0], z / 19., 3) - 0.5);
        let d = (x * x + y * y).sqrt() + edge;
        height = height.max(island.height * (1. - d * d));
    }
    height
}

/// Where a pine stands, how tall, and how it differs from the rest.
#[derive(Clone, Copy)]
pub struct Pine {
    pub at: [f32; 2],
    pub foot: f32,
    pub height: f32,
    pub seed: f32,
    /// Bare and burning, or whole.
    pub burnt: bool,
}

pub fn pines() -> Vec<Pine> {
    let mut all = vec![];
    let random = |i: i32, k: i32| hash(i, 911 + k);
    let mut stand = |u: f32, z: f32, height: f32, seed: f32, burnt: bool| {
        let foot = ground(u, z);
        if foot > 0.5 {
            all.push(Pine {
                at: [u, z],
                foot,
                height,
                seed,
                burnt,
            });
        }
    };
    // Close by on the right, tall and dark against the water.
    for (i, (u, z, height)) in [
        (29., 52., 27.),
        (34.5, 47., 33.),
        (36., 63., 30.),
        (43., 74., 35.),
        (36., 88., 24.),
        (49., 95., 33.),
        (41., 112., 27.),
        (55., 128., 34.),
        (46., 141., 22.),
        (31., 70., 7.),
        (33., 97., 9.),
        (28., 44., 5.),
    ]
    .into_iter()
    .enumerate()
    {
        stand(u, z, height, random(i as i32, 77), false);
    }
    for i in 0..26 {
        let (x, y) = (random(i, 1) * 2. - 1., random(i, 2) * 2. - 1.);
        stand(
            FIRE[0] + x * 62.,
            FIRE[1] + y * 32.,
            26. + 22. * random(i, 3),
            random(i, 4),
            true,
        );
    }
    for (index, island) in ISLANDS.iter().enumerate().skip(1) {
        for i in 0..34 {
            let i = i + index as i32 * 100;
            let (x, y) = (random(i, 5) * 2. - 1., random(i, 6) * 2. - 1.);
            stand(
                island.at[0] + x * island.reach[0] * 0.8,
                island.at[1] + y * island.reach[1] * 0.8,
                20. + 24. * random(i, 7),
                random(i, 8),
                false,
            );
        }
    }
    // Woods on both shores, thickest near the water, climbing the wall.
    for i in 0..9000 {
        let side = if random(i, 9) < 0.55 { -1. } else { 1. };
        let deep = random(i, 10);
        let u = side * (300. + 900. * deep * deep.sqrt());
        let z = 160. + 3000. * random(i, 11) * random(i, 11).sqrt();
        let thick = fractal(u / 130. + 70., z / 130., 3);
        if thick > 0.40 + 0.22 * deep {
            stand(
                u,
                z,
                22. + 26. * random(i, 12) * (0.6 + thick),
                random(i, 13),
                false,
            );
        }
    }
    all
}

/// Smoke over the disc across the axis, solved as a slow warm fluid.
pub struct Smoke {
    velocity: Vec<[f32; 2]>,
    /// Soot, then warmth above the air's.
    load: Vec<[f32; 2]>,
    pressure: Vec<f32>,
    divergence: Vec<f32>,
    spare: Vec<[f32; 2]>,
    open: Vec<bool>,
}
/// Cells across the disc.
pub const CELLS: usize = 128;
const CELL: f32 = 2. * RADIUS / CELLS as f32;
/// Parts a step is cut into.
pub const STAGES: usize = 4;
const COARSE: usize = 32;

impl Default for Smoke {
    fn default() -> Self {
        let count = CELLS * CELLS;
        Self {
            velocity: vec![[0.; 2]; count],
            load: vec![[0.; 2]; count],
            pressure: vec![0.; count],
            divergence: vec![0.; count],
            spare: vec![[0.; 2]; count],
            open: (0..count)
                .map(|i| {
                    let [x, y] = Self::place(i);
                    let edge =
                        i % CELLS == 0 || i % CELLS == CELLS - 1 || i < CELLS || i >= count - CELLS;
                    x.hypot(y - RADIUS) < RADIUS - CELL && !edge
                })
                .collect(),
        }
    }
}

impl Smoke {
    fn place(cell: usize) -> [f32; 2] {
        [
            ((cell % CELLS) as f32 + 0.5) * CELL - RADIUS,
            ((cell / CELLS) as f32 + 0.5) * CELL,
        ]
    }
    fn sample(field: &[[f32; 2]], x: f32, y: f32) -> [f32; 2] {
        let last = CELLS as f32 - 1.001;
        let (x, y) = (x.clamp(0., last), y.clamp(0., last));
        let (i, j) = (x as usize, y as usize);
        let (u, v) = (x - i as f32, y - j as f32);
        let at = j * CELLS + i;
        std::array::from_fn(|k| {
            mix(
                mix(field[at][k], field[at + 1][k], u),
                mix(field[at + CELLS][k], field[at + CELLS + 1][k], u),
                v,
            )
        })
    }
    fn carry(&mut self, dt: f32, load: bool) {
        for j in 0..CELLS {
            for i in 0..CELLS {
                let at = j * CELLS + i;
                let [u, v] = self.velocity[at];
                let field = if load { &self.load } else { &self.velocity };
                self.spare[at] = if self.open[at] {
                    let half = dt / CELL / 2.;
                    let mid =
                        Self::sample(&self.velocity, i as f32 - u * half, j as f32 - v * half);
                    Self::sample(
                        field,
                        i as f32 - mid[0] * half * 2.,
                        j as f32 - mid[1] * half * 2.,
                    )
                } else {
                    [0.; 2]
                };
            }
        }
        std::mem::swap(
            &mut self.spare,
            if load {
                &mut self.load
            } else {
                &mut self.velocity
            },
        );
    }

    /// `strength` is the blaze.
    pub fn step(&mut self, dt: f32, seconds: f64, strength: f32) {
        for stage in 0..STAGES {
            self.stage(stage, dt, seconds, strength);
        }
    }

    /// One part of a step, all of which take about as long.
    pub fn stage(&mut self, stage: usize, dt: f32, seconds: f64, strength: f32) {
        match stage {
            0 => self.carry(dt, false),
            1 => self.carry(dt, true),
            2 => self.drive(dt, seconds, strength),
            _ => {
                self.curl(dt);
                self.settle();
            }
        }
    }

    /// The fire, the lift, the wind and its eddies.
    fn drive(&mut self, dt: f32, seconds: f64, strength: f32) {
        let turn = (seconds * 0.021) as f32;
        const PATCH: usize = 4;
        const PATCHES: usize = CELLS / PATCH + 1;
        // Gusts, then swirls, on a coarser grid.
        let airs: Vec<[f32; 2]> = (0..PATCHES * PATCHES)
            .map(|at| {
                let x = (at % PATCHES * PATCH) as f32 * CELL - RADIUS;
                let y = (at / PATCHES * PATCH) as f32 * CELL;
                [
                    noise(x / 210. + turn * 3., y / 210. - turn * 2.) - 0.5,
                    noise(x / 74. - turn * 9., y / 74. + turn * 31.) - 0.5,
                ]
            })
            .collect();
        for at in 0..CELLS * CELLS {
            if !self.open[at] {
                self.velocity[at] = [0.; 2];
                continue;
            }
            let (i, j) = (at % CELLS, at / CELLS);
            let (u, v) = (
                (i % PATCH) as f32 / PATCH as f32,
                (j % PATCH) as f32 / PATCH as f32,
            );
            let near = j / PATCH * PATCHES + i / PATCH;
            let [gust, swirl]: [f32; 2] = std::array::from_fn(|k| {
                mix(
                    mix(airs[near][k], airs[near + 1][k], u),
                    mix(airs[near + PATCHES][k], airs[near + PATCHES + 1][k], u),
                    v,
                )
            });
            let [x, y] = Self::place(at);
            let (inward, r) = (
                [-x, RADIUS - y],
                (x * x + (y - RADIUS) * (y - RADIUS)).sqrt(),
            );
            let [soot, warmth] = &mut self.load[at];
            let fire = [(x - FIRE[0]) / 52., (y - 46.) / 26.];
            let far = fire[0] * fire[0] + fire[1] * fire[1];
            if far < 9. {
                let burning = (-far).exp() * strength;
                *soot += burning * dt * 0.13;
                *warmth += burning * dt * 0.22;
            }
            *soot *= 1. - dt / 210.;
            *warmth *= 1. - dt / 95.;
            let velocity = &mut self.velocity[at];
            // Weight is the spin's, so it fades to nothing at the axis, and so does the lift.
            let lift = *warmth * 21. / RADIUS;
            velocity[0] += inward[0] * lift * dt;
            velocity[1] += inward[1] * lift * dt;
            // The day's last wind goes round against the spin, breaking into eddies.
            let wind = -0.9 * smoothstep(0., 500., RADIUS - r + 120.) * (0.7 + 1.6 * gust);
            let pull = dt / 38.;
            let round = [(RADIUS - y) / r.max(80.), x / r.max(80.)];
            for k in 0..2 {
                velocity[k] += (round[k] * wind - velocity[k]) * pull;
            }
            velocity[0] += swirl * dt * (0.5 + 16. * *soot).min(9.);
        }
    }

    /// Gives back the eddies that a coarse grid smears out, by a push around each.
    fn curl(&mut self, dt: f32) {
        let spin = |field: &[[f32; 2]], at: usize| {
            0.5 * (field[at + 1][1] - field[at - 1][1] - field[at + CELLS][0]
                + field[at - CELLS][0])
        };
        for at in 0..CELLS * CELLS {
            self.divergence[at] = if self.open[at] {
                spin(&self.velocity, at)
            } else {
                0.
            };
        }
        for at in 0..CELLS * CELLS {
            if self.open[at] {
                let size = |other: usize| self.divergence[other].abs();
                let (gx, gy) = (
                    size(at + 1) - size(at - 1),
                    size(at + CELLS) - size(at - CELLS),
                );
                let push = self.divergence[at] * dt * 0.55 / gx.hypot(gy).max(0.02);
                self.velocity[at][0] += gy * push;
                self.velocity[at][1] -= gx * push;
            }
        }
    }

    /// Takes out what would crowd the air, by the pressure that would.
    fn settle(&mut self) {
        let flow = |field: &[[f32; 2]], open: &[bool], at: usize, k: usize| {
            if open[at] {
                field[at][k]
            } else {
                0.
            }
        };
        for at in 0..CELLS * CELLS {
            self.divergence[at] = if self.open[at] {
                0.5 * (flow(&self.velocity, &self.open, at + 1, 0)
                    - flow(&self.velocity, &self.open, at - 1, 0)
                    + flow(&self.velocity, &self.open, at + CELLS, 1)
                    - flow(&self.velocity, &self.open, at - CELLS, 1))
            } else {
                0.
            };
        }
        for sweep in 0..18 {
            for j in 1..CELLS - 1 {
                let mut i = 1 + (j + sweep) % 2;
                while i < CELLS - 1 {
                    let at = j * CELLS + i;
                    if self.open[at] {
                        let here = self.pressure[at];
                        let beside = |other: usize| {
                            if self.open[other] {
                                self.pressure[other]
                            } else {
                                here
                            }
                        };
                        let around = beside(at + 1)
                            + beside(at - 1)
                            + beside(at + CELLS)
                            + beside(at - CELLS);
                        self.pressure[at] =
                            here + 1.7 * ((around - self.divergence[at]) / 4. - here);
                    }
                    i += 2;
                }
            }
        }
        // Only differences matter, and the common part would grow until they were lost in it.
        let mean = self.pressure.iter().sum::<f32>() / self.pressure.len() as f32;
        self.pressure.iter_mut().for_each(|here| *here -= mean);
        for at in 0..CELLS * CELLS {
            if self.open[at] {
                let here = self.pressure[at];
                let beside = |other: usize| {
                    if self.open[other] {
                        self.pressure[other]
                    } else {
                        here
                    }
                };
                let push = [
                    0.5 * (beside(at + 1) - beside(at - 1)),
                    0.5 * (beside(at + CELLS) - beside(at - CELLS)),
                ];
                for k in 0..2 {
                    self.velocity[at][k] = (self.velocity[at][k] - push[k]).clamp(-30., 30.);
                }
            }
        }
    }

    /// Soot, firelight that reaches it, and the way it drifts, its angle doubled so that opposite
    /// ways agree.
    pub fn texels(&self) -> Vec<u8> {
        let light = self.firelight();
        let byte = |v: f32| (v.clamp(0., 1.) * 255.).round() as u8;
        (0..CELLS * CELLS)
            .flat_map(|at| {
                let [u, v] = self.velocity[at];
                let scale = COARSE as f32 / CELLS as f32;
                let (x, y) = ((at % CELLS) as f32 * scale, (at / CELLS) as f32 * scale);
                let (i, j) = ((x as usize).min(COARSE - 2), (y as usize).min(COARSE - 2));
                let (fx, fy) = (x - i as f32, y - j as f32);
                let row = |j: usize| mix(light[j * COARSE + i], light[j * COARSE + i + 1], fx);
                let (sin, cos) = (2. * v.atan2(u)).sin_cos();
                [
                    byte(self.load[at][0].max(0.).sqrt()),
                    byte(mix(row(j), row(j + 1), fy)),
                    byte(cos * 0.5 + 0.5),
                    byte(sin * 0.5 + 0.5),
                ]
            })
            .collect()
    }

    /// On a coarser grid: what the soot between lets through.
    fn firelight(&self) -> Vec<f32> {
        (0..COARSE * COARSE)
            .map(|at| {
                let cell = 2. * RADIUS / COARSE as f32;
                let x = (at % COARSE) as f32 * cell - RADIUS;
                let y = (at / COARSE) as f32 * cell;
                let from = [FIRE[0], FLAMES];
                let mut soot = 0.;
                for k in 0..16 {
                    let t = (k as f32 + 0.5) / 16.;
                    let [px, py] = [mix(from[0], x, t), mix(from[1], y, t)];
                    soot += Self::sample(&self.load, (px + RADIUS) / CELL, py / CELL)[0] / 16.;
                }
                (-soot * (x - from[0]).hypot(y - from[1]) / 210.).exp()
            })
            .collect()
    }

    pub fn soot(&self) -> f32 {
        self.load.iter().map(|load| load[0]).sum()
    }
}

/// A burning flake: where it is, how it moves, and how much of its life is left.
#[derive(Clone, Copy)]
pub struct Spark {
    pub at: [f32; 3],
    pub velocity: [f32; 3],
    pub life: f32,
    seed: f32,
}
impl Spark {
    pub fn glow(&self) -> f32 {
        let flutter = 0.7 + 0.3 * (self.life * 9. + self.seed * 40.).sin();
        (self.life / 2.5).clamp(0., 1.) * flutter
    }
}

/// Flakes too heavy to be mere smoke: the air drags them along, and the spin bends their way.
pub struct Sparks {
    pub flying: Vec<Spark>,
    count: i32,
}
pub const SPARKS: usize = 220;
impl Default for Sparks {
    fn default() -> Self {
        let resting = Spark {
            at: [0.; 3],
            velocity: [0.; 3],
            life: 0.,
            seed: 0.,
        };
        Self {
            flying: vec![resting; SPARKS],
            count: 0,
        }
    }
}
impl Sparks {
    /// A crack throws up a handful at once.
    pub fn leap(&mut self, strength: f32) {
        self.flying.sort_by(|a, b| a.life.total_cmp(&b.life));
        for spark in self.flying.iter_mut().take((strength * 60.) as usize) {
            self.count = self.count.wrapping_add(1);
            let random = |k: i32| hash(self.count, 300 + k);
            *spark = Spark {
                at: [
                    FIRE[0]
                        + 8. * (random(0) - 0.5)
                        + 60. * (hash((strength * 9999.) as i32, 7) - 0.5),
                    40. + 10. * random(1),
                    FIRE[1] - 6.,
                ],
                velocity: [
                    14. * (random(3) - 0.5),
                    14. + 22. * random(4),
                    6. * (random(5) - 0.5),
                ],
                life: 2. + 7. * random(6),
                seed: random(7),
            };
        }
    }
    pub fn step(&mut self, dt: f32, strength: f32, smoke: &Smoke) {
        let spin = angular_speed() as f32;
        for spark in &mut self.flying {
            spark.life -= dt;
            if spark.life <= 0. {
                self.count = self.count.wrapping_add(1);
                let random = |k: i32| hash(self.count, 300 + k);
                *spark = Spark {
                    at: [
                        FIRE[0] + (random(0) - 0.5) * 96.,
                        24. + 46. * random(1),
                        FIRE[1] + (random(2) - 0.5) * 50.,
                    ],
                    velocity: [
                        6. * (random(3) - 0.5),
                        9. + 15. * random(4) * strength,
                        5. * (random(5) - 0.5),
                    ],
                    life: 1.5 + 10. * random(6) * random(6),
                    seed: random(7),
                };
                continue;
            }
            let [x, y, _] = spark.at;
            let cell = [(x + RADIUS) / CELL - 0.5, y / CELL - 0.5];
            let air = Smoke::sample(&smoke.velocity, cell[0], cell[1]);
            let eddy = |k: i32| {
                20. * (noise(
                    x / 13. + k as f32 * 9. + spark.seed * 7.,
                    y / 13. - spark.life * 0.7,
                ) - 0.5)
            };
            let [u, v, w] = spark.velocity;
            // Twice the spin crossed with the speed, for a spin about the axis.
            let bend = [2. * spin * v, -2. * spin * u];
            let drag = 0.9;
            spark.velocity = [
                u + dt * (bend[0] + drag * (air[0] + eddy(0) - u)),
                v + dt * (bend[1] + drag * (air[1] + 7. + eddy(1) - v)),
                w + dt * drag * (1.5 + eddy(2) - w),
            ];
            for k in 0..3 {
                spark.at[k] += spark.velocity[k] * dt;
            }
        }
    }
}

/// How each pigment takes up and throws back red, green and blue light.
struct Pigment {
    absorb: [f32; 3],
    scatter: [f32; 3],
}
/// Lead white, Naples yellow, chrome orange, vermilion, burnt sienna, terre verte, Prussian blue, bone black.
const PIGMENTS: [Pigment; 8] = [
    Pigment {
        absorb: [0.004, 0.006, 0.014],
        scatter: [1., 1., 0.98],
    },
    Pigment {
        absorb: [0.012, 0.075, 0.42],
        scatter: [0.95, 0.85, 0.55],
    },
    Pigment {
        absorb: [0.010, 0.24, 2.3],
        scatter: [0.92, 0.66, 0.10],
    },
    Pigment {
        absorb: [0.03, 1.25, 2.1],
        scatter: [0.72, 0.16, 0.08],
    },
    Pigment {
        absorb: [0.34, 1.5, 2.6],
        scatter: [0.36, 0.15, 0.07],
    },
    Pigment {
        absorb: [0.62, 0.30, 0.42],
        scatter: [0.16, 0.24, 0.18],
    },
    Pigment {
        absorb: [2.9, 1.45, 0.72],
        scatter: [0.03, 0.09, 0.17],
    },
    Pigment {
        absorb: [2.4, 2.5, 2.6],
        scatter: [0.016, 0.015, 0.015],
    },
];

/// What a mix looks like, by Kubelka and Munk's two flows of light through a thick layer.
fn mixed(parts: &[f32; 8]) -> [f32; 3] {
    std::array::from_fn(|k| {
        let sum = |of: fn(&Pigment) -> &[f32; 3]| -> f32 {
            PIGMENTS
                .iter()
                .zip(parts)
                .map(|(pigment, part)| of(pigment)[k] * part)
                .sum()
        };
        let ratio = sum(|pigment| &pigment.absorb) / sum(|pigment| &pigment.scatter);
        let bare = 1. + ratio - (ratio * ratio + 2. * ratio).sqrt();
        // Light is lost again where it leaves the oil.
        0.97 * bare
    })
}

/// Steps to a side of the table below.
pub const STEPS: usize = 17;
/// For each color wanted, as the eye spaces them, the nearest the palette can mix. The blue
/// slices lie side by side.
pub fn palette() -> Vec<u8> {
    let shown = |c: f32| c.max(0.).powf(1. / 2.2);
    let mut mixes = vec![];
    for i in 0..2600i32 {
        let mut parts = [0.; 8];
        // A few pigments at a time, or the mix is mud.
        for k in 0..3 {
            let which = (hash(i, 40 + k) * 8.) as usize % 8;
            parts[which] += hash(i, 50 + k).powi(3);
        }
        if parts.iter().sum::<f32>() > 0.01 {
            mixes.push(mixed(&parts).map(shown));
        }
    }
    let mut texels = vec![0; STEPS * STEPS * STEPS * 4];
    for b in 0..STEPS {
        for g in 0..STEPS {
            for r in 0..STEPS {
                let want = [r, g, b].map(|c| c as f32 / (STEPS - 1) as f32);
                let far = |mix: &[f32; 3]| {
                    let d: [f32; 3] = std::array::from_fn(|k| mix[k] - want[k]);
                    let light = 0.35 * d[0] + 0.5 * d[1] + 0.15 * d[2];
                    d[0] * d[0] + d[1] * d[1] + d[2] * d[2] + 5. * light * light
                };
                // Blended over the closest few, so that neighbors in the table differ smoothly.
                let (mut sum, mut total) = ([0.; 3], 0.);
                let away: Vec<f32> = mixes.iter().map(far).collect();
                let nearest = away.iter().copied().fold(f32::MAX, f32::min);
                for (mix, away) in mixes.iter().zip(away) {
                    // Beyond this the weight is under a hundredth.
                    if away - nearest < 0.005 {
                        let weight = (-(away - nearest) * 900.).exp();
                        total += weight;
                        for k in 0..3 {
                            sum[k] += mix[k] * weight;
                        }
                    }
                }
                let at = (g * STEPS * STEPS + b * STEPS + r) * 4;
                for k in 0..3 {
                    texels[at + k] = (sum[k] / total * 255.).round() as u8;
                }
                texels[at + 3] = 255;
            }
        }
    }
    texels
}

/// Bristles: along x how far a stroke has run, across y the hairs, and four brushes in the
/// channels. More paint is more light.
pub fn bristles() -> Vec<u8> {
    let mut texels = vec![0; 256 * 64 * 4];
    for y in 0..64i32 {
        for x in 0..256i32 {
            for k in 0..4i32 {
                let seed = 100 * k + 7;
                let (fx, fy) = (x as f32, y as f32);
                let hair = 0.5 * noise(fx / 90. + seed as f32, fy * 0.9 + 3.)
                    + 0.3 * noise(fx / 40. + seed as f32, fy * 0.41 + 50.)
                    + 0.2 * noise(fx / 7., fy * 0.8 + seed as f32);
                texels[((y * 256 + x) * 4 + k) as usize] = (hair * 255.) as u8;
            }
        }
    }
    texels
}

/// Four fields of noise that repeat, for the shaders to look up.
pub fn grain() -> Vec<u8> {
    (0..256 * 256 * 4)
        .map(|i| (hash(i % 1024 + 5000, i / 1024) * 255.) as u8)
        .collect()
}

/// Threads of the canvas, over and under: how high each stands.
pub fn weave() -> Vec<u8> {
    (0..256 * 256)
        .flat_map(|i| {
            let (x, y) = (i % 256, i / 256);
            let thread = |a: i32, b: i32| {
                let across = (a as f32 + 0.5) / 4. * std::f32::consts::PI;
                across.sin().abs() * (0.75 + 0.25 * hash(b / 4, a / 4))
            };
            let over = (x / 4 + y / 4) % 2 == 0;
            let high = if over { thread(x, y) } else { thread(y, x) };
            let rough = hash(x + 9000, y);
            [((0.62 * high + 0.38 * rough) * 255.) as u8; 4]
        })
        .collect()
}

/// Where the next strokes go: evenly over the picture however many are asked for.
#[derive(Default)]
pub struct Strewn(u32);
impl Strewn {
    /// Place across and up in 0..1, then two random numbers.
    pub fn next_place(&mut self) -> [f32; 4] {
        self.0 = self.0.wrapping_add(1);
        let step = |by: u32| self.0.wrapping_mul(by) as f32 / u32::MAX as f32;
        let n = self.0 as i32;
        // Roberts's sequence: the plastic number's inverse and its square, as turns of 2³².
        [step(3242174889), step(2447445414), hash(n, 31), hash(n, 57)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spin_gives_weight_and_a_minute_long_turn() {
        assert!((angular_speed().powi(2) * RADIUS as f64 - GRAVITY).abs() < 1e-9);
        assert!((TAU / angular_speed() - 63.44).abs() < 0.01);
        let air = (-(angular_speed() * RADIUS as f64).powi(2) / (2. * 287. * 288.)).exp();
        assert!((air - 0.942).abs() < 0.001);
    }
    #[test]
    fn ground_meets_itself_overhead_and_leaves_the_eye_afloat() {
        let half = std::f32::consts::PI * RADIUS;
        for z in 0..42 {
            let z = z as f32 * 100.;
            assert!((ground(-half, z) - ground(half, z)).abs() < 0.2);
        }
        for i in -10..=10 {
            assert!(ground(i as f32, 0.) < 0.);
        }
        assert!(ground(FIRE[0], FIRE[1]) > 5.);
    }
    #[test]
    fn smoke_climbs_to_the_axis_and_stays_bounded_for_hours() {
        let mut smoke = Smoke::default();
        let mut most = 0_f32;
        for i in 0..12000 {
            let seconds = i as f64 * 0.5;
            smoke.step(0.5, seconds, blaze(seconds));
            assert!(smoke.load.iter().flatten().all(|v| v.is_finite()));
            most = most.max(smoke.soot());
        }
        let last = smoke.soot();
        assert!(last > 0.3 * most && most < 6000., "{last} {most}");
        let near_axis = (0..CELLS * CELLS)
            .filter(|&at| {
                let [x, y] = Smoke::place(at);
                x.hypot(y - RADIUS) < 400.
            })
            .map(|at| smoke.load[at][0])
            .sum::<f32>();
        assert!(near_axis > 0.05 * last, "{near_axis} of {last}");
    }
    #[test]
    fn the_blaze_stays_within_what_the_sound_allows() {
        for i in 0..200_000 {
            let strength = blaze(i as f64 * 0.37);
            assert!((0.55..1.45).contains(&strength));
        }
    }
    #[test]
    fn paint_is_neither_black_nor_white_and_keeps_warm_and_cold_apart() {
        let table = palette();
        let at = |r: usize, g: usize, b: usize| {
            let at = (g * STEPS * STEPS + b * STEPS + r) * 4;
            [table[at] as i32, table[at + 1] as i32, table[at + 2] as i32]
        };
        let top = STEPS - 1;
        assert!(at(0, 0, 0).iter().all(|c| (8..70).contains(c)));
        assert!(at(top, top, top).iter().all(|c| (215..252).contains(c)));
        let [r, _, b] = at(top, STEPS / 2, 0);
        assert!(r > b + 90);
        let [r, _, b] = at(1, STEPS / 4, STEPS / 2);
        assert!(b > r + 20);
    }
}
