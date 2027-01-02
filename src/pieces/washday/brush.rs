//! Tall grass beside a sheet, which the cloth bends over, drags across and lets go.
use crate::washday_cloth::{Cut, Sheet};
use crate::washday_grass::Stem;
use crate::washday_state::{Air, EARLY, MET, SLOW, WAY};
use macroquad::math::{vec2, vec3, Vec2, Vec3};
use std::f32::consts::TAU;

/// Where a stem is followed: as many parts as can be told from a smooth bend.
const PARTS: usize = 6;
type Bow = [Vec3; PARTS + 1];
/// Metres of grass and cloth between the two.
const BETWEEN: f32 = 0.014;
/// Radians by which one lies flat.
const FLAT: f32 = 1.5;
/// More than this at once is not being pushed, but being caught from above.
const CAUGHT: f32 = 0.3;
/// Seconds it takes to go down when it is, and how long before it feels that.
const YIELDS: f32 = 0.05;
const AHEAD: f32 = 0.14;

/// Turns so far of three slow wheels, by which whatever sways keeps time.
pub fn turns(epoch: f64) -> [f32; 3] {
    [5.3, 3.1, 0.57].map(|every| (epoch / every).fract() as f32)
}
/// How hard it blows, by how long a front takes from the near sheet: one second to a number.
pub fn winds(air: &Air) -> [f32; 16] {
    std::array::from_fn(|i| air.blows((i as f32 - EARLY) as f64))
}

#[derive(Clone, Copy, Default)]
struct Bent {
    /// Radians the cloth has it away from where the wind would, now and a step ago.
    by: f32,
    was: f32,
    speed: f32,
}

pub struct Brush {
    stems: Vec<Stem>,
    bent: Vec<Bent>,
    along: Vec3,
    /// What one sees of the sheet at a stem, from the hem up.
    edge: Vec<Vec2>,
    /// Share of them that stand through the cloth.
    #[cfg(test)]
    pub through: f32,
}

impl Brush {
    pub fn new(cut: &Cut, stems: Vec<Stem>) -> Self {
        Self {
            bent: vec![Bent::default(); stems.len()],
            stems,
            along: ((cut.to - cut.from) * vec3(1., 0., 1.)).normalize(),
            edge: vec![],
            #[cfg(test)]
            through: 0.,
        }
    }

    /// One step of so many seconds, after the sheet has made it.
    pub fn step(&mut self, sheet: &Sheet, epoch: f64, air: &Air, dt: f32) {
        let (winds, turns) = (winds(air), turns(epoch));
        let across = vec3(-self.along.z, 0., self.along.x);
        let spans = sheet.spans(sheet.cut.from, across);
        let hurries = sheet.hurries();
        #[cfg(test)]
        let mut through = 0;
        for (stem, bent) in self.stems.iter().zip(&mut self.bent) {
            bent.was = bent.by;
            let foot = vec3(stem[0], 0., stem[1]);
            // Springs back, and sways a few times.
            let quick = TAU * 1.25 / stem[2].max(0.3).sqrt();
            bent.speed -= (quick * quick * bent.by + 0.36 * quick * bent.speed) * dt;
            let next = bent.by + bent.speed * dt;
            let past = (foot - sheet.cut.from).dot(across);
            let reach = stem[2] + if hurries { 0.5 } else { 0.05 };
            if past + reach < spans[0] || past - reach > spans[1] {
                bent.by = next;
                continue;
            }
            let away = away(sheet.cut, self.along, stem);
            let bow = bow(stem, &winds, &turns, away, self.along);
            let at = |ahead: f32, edge: &mut Vec<Vec2>| {
                let to = (stem[2] + 0.1, ahead);
                sheet.edge(foot, away, self.along, &bow, to, edge);
                edge.iter_mut().for_each(|p| p.x += BETWEEN);
            };
            at(0., &mut self.edge);
            if free(&bow, &self.edge, next) {
                bent.by = next;
                if hurries {
                    at(AHEAD, &mut self.edge);
                    let needs = clear(&bow, &self.edge, bent.by);
                    if needs - bent.by > CAUGHT {
                        let goes = bent.by + (needs - bent.by) * (1. - (-dt / YIELDS).exp());
                        at(0., &mut self.edge);
                        if free(&bow, &self.edge, goes) {
                            bent.by = goes;
                            bent.speed = 0.;
                        }
                    }
                }
            } else if free(&bow, &self.edge, bent.by) {
                bent.speed = 0.;
            } else {
                let needs = clear(&bow, &self.edge, bent.by);
                let far = needs - bent.by;
                let goes = if far > CAUGHT {
                    far * (1. - (-dt / YIELDS).exp())
                } else {
                    far
                };
                bent.by += goes;
                bent.speed = (0.5 * goes / dt).clamp(-4., 4.);
            }
            #[cfg(test)]
            {
                at(0., &mut self.edge);
                through += !free(&bow, &self.edge, bent.by) as usize;
            }
        }
        #[cfg(test)]
        {
            self.through = through as f32 / self.stems.len().max(1) as f32;
        }
    }

    /// Which way and by how many radians the cloth has each over, between the last step and the one
    /// before.
    pub fn pushed(&self, cut: &Cut, share: f32) -> impl Iterator<Item = [f32; 2]> + '_ {
        let ways = self.stems.iter().map(|stem| away(cut, self.along, stem));
        let ways: Vec<Vec3> = ways.collect();
        ways.into_iter().zip(&self.bent).map(move |(way, bent)| {
            let push = way * (bent.was + (bent.by - bent.was) * share);
            [push.x, push.z]
        })
    }
}

/// The way a stem can give: from the line, on the side on which it is rooted.
fn away(cut: &Cut, along: Vec3, stem: &Stem) -> Vec3 {
    let past = stem[1] - cut.depth(stem[0]);
    vec3(-along.z, 0., along.x) * past.signum()
}

/// How the wind alone would have a stem: metres away from the cloth, up, and along the line. The
/// shader bends it the same way.
fn bow(stem: &Stem, winds: &[f32; 16], turns: &[f32; 3], away: Vec3, along: Vec3) -> Bow {
    let [x, z, tall, _, leans, far, own, ..] = *stem;
    let met = x * WAY[0] + z * WAY[1];
    let at = ((met - MET) * SLOW - 0.4 * own + EARLY).clamp(0., 14.999);
    let (i, t) = (at as usize, at.fract());
    let wind = winds[i] + (winds[i + 1] - winds[i]) * t;
    let wave = |turn: f32| (TAU * turn).sin();
    let nods = wave(turns[0] + own * 7.) * 0.6 + wave(turns[1] + own * 13.) * 0.4;
    let gives = 0.55 + 0.9 * (own * 17.3).fract();
    let swells = 0.034 * wave(turns[2] - 0.9 * met + own * 0.35);
    let blown = wind * gives * (0.115 + 0.03 * nods + swells) + 0.018 * nods;
    std::array::from_fn(|k| {
        let t = k as f32 / PARTS as f32;
        let shivers = wave(turns[2] + own * 29. + t * 0.35) * wind * 0.010;
        let lean = vec2(leans.cos(), leans.sin()) * far
            + Vec2::from(WAY) * blown
            + vec2(0.9, -0.4) * shivers;
        let size = lean.length();
        let over = (size * 1.25).atan();
        let to = lean / size.max(1e-4);
        let (way, high) = if over > 0.02 {
            let (sin, cos) = (over * t).sin_cos();
            (tall * (1. - cos) / over, tall * sin / over)
        } else {
            (0., tall * t)
        };
        let flat = vec3(to.x * way, 0., to.y * way);
        vec3(flat.dot(away), high, flat.dot(along))
    })
}

/// So far over, more so toward the tip.
fn tilted(bow: &Bow, by: f32) -> [Vec2; PARTS + 1] {
    std::array::from_fn(|k| {
        let (sin, cos) = (by * (0.6 + 0.4 * k as f32 / PARTS as f32)).sin_cos();
        let p = bow[k];
        vec2(p.x * cos + p.y * sin, p.y * cos - p.x * sin)
    })
}

/// Whether it stands clear of the cloth.
fn free(bow: &Bow, edge: &[Vec2], by: f32) -> bool {
    let stem = tilted(bow, by);
    let top = stem.iter().fold(0f32, |top, p| top.max(p.y));
    let side = |a: Vec2, b: Vec2, p: Vec2| (b - a).perp_dot(p - a) > 0.;
    !edge.windows(2).any(|cloth| {
        let [c, d] = [cloth[0], cloth[1]];
        c.y.min(d.y) < top
            && stem.windows(2).any(|part| {
                let [a, b] = [part[0], part[1]];
                side(a, b, c) != side(a, b, d) && side(c, d, a) != side(c, d, b)
            })
    })
}

/// The least it has to be bent from where it is to stand clear, or flat.
fn clear(bow: &Bow, edge: &[Vec2], by: f32) -> f32 {
    if free(bow, edge, by) {
        return by;
    }
    const PACE: f32 = 0.07;
    let (mut stuck, mut found) = (by, None);
    while found.is_none() {
        let next = stuck.max(0.) + PACE;
        // It cannot be pressed into the ground.
        if next > FLAT || tilted(bow, next)[PARTS].y < 0.04 {
            return stuck;
        }
        if free(bow, edge, next) {
            found = Some(next);
        } else {
            stuck = next;
        }
    }
    let mut found = found.unwrap();
    for _ in 0..4 {
        let middle = 0.5 * (stuck + found);
        if free(bow, edge, middle) {
            found = middle;
        } else {
            stuck = middle;
        }
    }
    found
}
