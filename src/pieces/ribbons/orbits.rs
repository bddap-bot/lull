use std::collections::VecDeque;
use std::f64::consts::TAU;

use macroquad::math::DVec2;

pub const BODIES: usize = 16;
pub const PAIRS: usize = BODIES - 1;
/// Steps a trail lasts.
pub const TRAIL: usize = 200;
/// The radius of the average orbit.
pub const RADIUS: f64 = 1000.;
/// No orbit goes farther.
pub const REACH: f64 = 1.36 * RADIUS;
const STEP: f64 = 1. / 60.;
/// The pull is as strong at any distance.
const PULL: f64 = 60.;
const VARY: f64 = 65.;
/// Seconds in which the ribbons' hues, how far they spread, and the background's hue come round.
const HUE: f64 = 2900.;
const SPREAD: f64 = 1130.;
pub const GROUND: f64 = 2160.;

#[derive(Clone, Copy)]
pub struct Body {
    pub place: DVec2,
    pub speed: DVec2,
}
impl Body {
    fn step(&mut self) {
        self.place += self.speed * STEP;
        self.speed -= self.place.normalize() * PULL * STEP;
    }
    /// Whether it moves away from the center.
    fn rising(&self) -> bool {
        self.place.dot(self.speed) > 0.
    }
}

#[derive(Clone, Copy)]
pub struct Record {
    pub place: DVec2,
    pub color: [f32; 3],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Moment {
    /// Two bodies joined by a ribbon stand in one direction from the center, and it turns over.
    Fold {
        pair: usize,
        place: DVec2,
        /// From nearly touching, at one, to half a radius apart or more, at zero.
        touch: f64,
    },
    /// The first body turns back at its farthest.
    Turn,
}

pub struct Orbits {
    pub bodies: Vec<Body>,
    /// Newest first, all bodies of a step together.
    pub trail: VecDeque<[Record; BODIES]>,
    pub moments: Vec<Moment>,
    hue: f64,
    spread: f64,
    ground: f64,
    steps: u64,
    spare: f64,
    random: Random,
}

struct Random(u64);
impl Random {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
        ((x ^ (x >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn within(&mut self, reach: f64) -> f64 {
        (2. * self.next() - 1.) * reach
    }
}

impl Orbits {
    pub fn new(seed: u64) -> Self {
        let mut random = Random(seed);
        let circular = (RADIUS * 57.).sqrt();
        let bodies = loop {
            let bodies: Vec<Body> = (0..BODIES)
                .map(|_| {
                    let place = DVec2::from_angle(random.next() * TAU) * RADIUS;
                    let way = if random.next() < 0.5 { 1. } else { -1. };
                    let speed = way * circular + random.within(VARY);
                    Body {
                        place,
                        speed: -place.perp().normalize() * speed,
                    }
                })
                .collect();
            let way = |body: &Body| body.place.perp_dot(body.speed) > 0.;
            let opposed = bodies.windows(2).filter(|w| way(&w[0]) != way(&w[1]));
            // Neighbors that circle the same way seldom fold their ribbon.
            if (6..=9).contains(&opposed.count()) {
                break bodies;
            }
        };
        let mut orbits = Self {
            bodies,
            trail: VecDeque::with_capacity(TRAIL + 2),
            moments: vec![],
            hue: random.next(),
            spread: random.next(),
            ground: random.next(),
            steps: 0,
            spare: 0.,
            random,
        };
        for _ in 0..=TRAIL {
            orbits.step();
        }
        orbits.moments.clear();
        orbits
    }

    /// Moves on, leaving in `moments` what happened on the way.
    pub fn advance(&mut self, seconds: f64) {
        self.moments.clear();
        self.spare += seconds;
        while self.spare >= STEP {
            self.spare -= STEP;
            self.step();
        }
    }

    fn step(&mut self) {
        let before = self.bodies.clone();
        for body in &mut self.bodies {
            body.step();
        }
        for pair in 0..PAIRS {
            let (a, b) = (self.bodies[pair].place, self.bodies[pair + 1].place);
            let turned = before[pair].place.perp_dot(before[pair + 1].place) * a.perp_dot(b) < 0.;
            if turned && a.dot(b) > 0. {
                self.moments.push(Moment::Fold {
                    pair,
                    place: (a + b) / 2.,
                    touch: (1. - (a - b).length() / (0.5 * RADIUS)).max(0.),
                });
            }
        }
        if before[0].rising() && !self.bodies[0].rising() {
            self.moments.push(Moment::Turn);
        }
        self.steps += 1;
        let records = std::array::from_fn(|i| Record {
            place: self.bodies[i].place,
            color: self.color(i),
        });
        self.trail.push_front(records);
        self.trail.truncate(TRAIL + 1);
    }

    fn turns(&self, period: f64) -> f64 {
        self.steps as f64 * STEP / period
    }

    /// Each body has a hue of its own, and each step a slightly different shade of it.
    fn color(&mut self, body: usize) -> [f32; 3] {
        let run = 0.25 + 0.05 * (TAU * (self.spread + self.turns(SPREAD))).sin();
        let hue = self.hue + self.turns(HUE) + run * body as f64 / PAIRS as f64;
        let mut shade = |x: f64| x + self.random.within(0.008);
        shown(shade(hue), shade(0.5), shade(0.5))
    }

    /// Where the background is in its round of hues.
    pub fn ground(&self) -> f64 {
        (self.ground + self.turns(GROUND)).fract()
    }

    /// How far the time shown is from the step before the last to the last.
    pub fn between(&self) -> f64 {
        self.spare / STEP
    }

    /// The trail as it is between steps: ages in steps, and the bodies' places then.
    pub fn shown(&self) -> impl Iterator<Item = (f32, [Record; BODIES])> + '_ {
        let between = self.between();
        let mix = move |from: &[Record; BODIES], to: &[Record; BODIES]| {
            std::array::from_fn(|i| Record {
                place: from[i].place.lerp(to[i].place, between),
                color: to[i].color,
            })
        };
        let last = self.trail.len() - 1;
        (0..=last).map(move |i| match i {
            0 => (0., mix(&self.trail[1], &self.trail[0])),
            i if i == last => (
                (last - 1) as f32,
                mix(&self.trail[last], &self.trail[last - 1]),
            ),
            i => ((i as f64 - 1. + between) as f32, self.trail[i]),
        })
    }
}

/// The color of a screen for a hue, saturation and lightness of light itself.
pub fn shown(hue: f64, saturation: f64, lightness: f64) -> [f32; 3] {
    let chroma = saturation * lightness.min(1. - lightness);
    [0., 8., 4.].map(|n| {
        let k = (n + hue.rem_euclid(1.) * 12.) % 12.;
        let light = lightness - chroma * (k - 3.).min(9. - k).clamp(-1., 1.);
        let encoded = if light < 0.0031308 {
            12.92 * light
        } else {
            1.055 * light.powf(1. / 2.4) - 0.055
        };
        encoded as f32
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn energy(body: &Body) -> f64 {
        body.speed.length_squared() / 2. + PULL * body.place.length()
    }

    #[test]
    fn orbits_neither_drift_nor_decay_in_three_hours() {
        let mut orbits = Orbits::new(5);
        let before: Vec<f64> = orbits.bodies.iter().map(energy).collect();
        for _ in 0..3 * 3600 * 60 {
            orbits.step();
            orbits.moments.clear();
            for body in &orbits.bodies {
                assert!((0.5 * RADIUS..REACH).contains(&body.place.length()));
            }
        }
        for (body, before) in orbits.bodies.iter().zip(before) {
            assert!((energy(body) / before - 1.).abs() < 0.01);
        }
    }

    #[test]
    fn folds_come_at_an_easy_pace_for_any_seed() {
        for seed in 0..40 {
            let mut orbits = Orbits::new(seed);
            let mut folds = vec![];
            for step in 0..600 * 60 {
                orbits.moments.clear();
                orbits.step();
                assert!(orbits.bodies.iter().all(|b| b.place.length() < REACH));
                for moment in &orbits.moments {
                    if let Moment::Fold { touch, place, .. } = moment {
                        assert!((0. ..=1.).contains(touch) && place.is_finite());
                        folds.push(step as f64 * STEP);
                    }
                }
            }
            let longest = folds.windows(2).map(|w| w[1] - w[0]).fold(0., f64::max);
            let rate = folds.len() as f64 / 600.;
            assert!((0.4..1.).contains(&rate), "seed {seed}: {rate} a second");
            assert!(longest < 14., "seed {seed}: silent for {longest} s");
        }
    }

    #[test]
    fn motion_is_the_same_at_any_frame_rate() {
        let (mut fast, mut slow) = (Orbits::new(9), Orbits::new(9));
        let mut heard = [0, 0];
        for _ in 0..30 * 144 {
            fast.advance(1. / 144.);
            heard[0] += fast.moments.len();
        }
        for _ in 0..30 * 24 {
            slow.advance(1. / 24.);
            heard[1] += slow.moments.len();
        }
        assert!(heard[0].abs_diff(heard[1]) <= 1, "{heard:?}");
        for (a, b) in fast.bodies.iter().zip(&slow.bodies) {
            assert!((a.place - b.place).length() < 12.);
        }
    }

    #[test]
    fn trail_glides_between_steps() {
        let mut orbits = Orbits::new(3);
        let mut last: Option<Vec<DVec2>> = None;
        for _ in 0..500 {
            orbits.advance(STEP / 3.7);
            let ends: Vec<DVec2> = [0, TRAIL]
                .iter()
                .flat_map(|i| orbits.shown().nth(*i).unwrap().1.map(|r| r.place))
                .collect();
            if let Some(last) = last {
                for (a, b) in ends.iter().zip(last) {
                    let moved = (*a - b).length() / (STEP / 3.7);
                    assert!((50. ..500.).contains(&moved), "{moved}");
                }
            }
            last = Some(ends);
            let ages: Vec<f32> = orbits.shown().map(|(age, _)| age).collect();
            assert!(ages.is_sorted() && ages.len() == TRAIL + 1);
        }
    }

    #[test]
    fn background_matches_the_hue_it_is_given() {
        let near = |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.01);
        assert!(near(shown(0., 1., 0.5), [1., 0., 0.]));
        assert!(near(shown(1. / 3., 1., 0.5), [0., 1., 0.]));
        assert!(near(shown(0.6, 0., 0.5), [0.735; 3]));
    }
}
