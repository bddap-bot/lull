//! A washing line: a taut cord between two posts, which goes where what hangs on it pulls.
use crate::washday_cloth::Cut;
use macroquad::math::{vec3, Vec3};

/// What a point of the net of cloth weighs is one.
const PEG: f32 = 11.;
/// For a metre of cord.
const CORD: f32 = 60.;
/// How hard it pulls back for the share by which it is stretched.
const STIFF: f32 = 6e6;
/// Seconds in which a peg comes to where it is pulled, so that it does not tremble with the net.
const SETTLES: f32 = 0.02;

pub struct Line {
    pub at: Vec<Vec3>,
    was: Vec<Vec3>,
    speed: Vec<Vec3>,
    /// Which of its points the sheet is pegged to, and which hold a peg that holds nothing.
    pub pegged: Vec<usize>,
    pub spare: Vec<usize>,
    weighs: Vec<f32>,
    drags: Vec<f32>,
    /// Metres between one point and the next.
    apart: Vec<f32>,
    /// Along it, up, and across.
    axes: [Vec3; 3],
    /// Metres to each point along it.
    rest: Vec<f32>,
    taut: f32,
    long: f32,
}

impl Line {
    pub fn new(cut: &Cut, pegs: &[Vec3]) -> Self {
        let [left, right] = cut.line;
        let last = pegs[pegs.len() - 1];
        let mut at = vec![left];
        at.extend([0.33, 0.67].map(|share| left.lerp(pegs[0], share)));
        let pegged = (at.len()..at.len() + pegs.len()).collect();
        at.extend(pegs);
        let mut shares: Vec<(f32, bool)> = (1..=8).map(|i| (i as f32 / 8., false)).collect();
        shares.extend(cut.spare.iter().map(|share| (*share, true)));
        shares.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut spare = vec![];
        for (share, peg) in shares {
            if peg {
                spare.push(at.len());
            }
            at.push(last.lerp(right, share));
        }
        let along = ((right - left) * vec3(1., 0., 1.)).normalize();
        let axes = [along, Vec3::Y, along.cross(Vec3::Y)];
        let rest: Vec<f32> = at.iter().map(|p| (*p - left).dot(along)).collect();
        let apart: Vec<f32> = rest.windows(2).map(|pair| pair[1] - pair[0]).collect();
        let long = at.windows(2).map(|pair| pair[0].distance(pair[1])).sum();
        let mut line = Self {
            was: at.clone(),
            speed: vec![Vec3::ZERO; at.len()],
            weighs: vec![0.; at.len()],
            drags: vec![14.; at.len()],
            at,
            pegged,
            spare,
            apart,
            axes,
            rest,
            taut: cut.taut,
            long,
        };
        for (i, apart) in line.apart.iter().enumerate() {
            line.weighs[i] += 0.5 * CORD * apart;
            line.weighs[i + 1] += 0.5 * CORD * apart;
        }
        for i in line.pegged.iter().chain(&line.spare) {
            line.weighs[*i] += PEG;
        }
        for i in &line.pegged {
            line.drags[*i] = SETTLES * cut.taut;
        }
        line
    }

    pub fn begin(&mut self) {
        self.was.copy_from_slice(&self.at);
    }

    /// How readily the sheet moves a point of it, as the light of a point of cloth.
    pub fn light(&self, i: usize, dt: f32) -> f32 {
        let holds = self.taut * (1. / self.apart[i - 1] + 1. / self.apart[i]);
        1. / (self.weighs[i] + self.drags[i] * dt + holds * dt * dt)
    }

    /// What the sheet has moved a point by since the last step, which it carries on with.
    pub fn tug(&mut self, i: usize, by: Vec3, dt: f32) {
        self.at[i] += by;
        self.speed[i] += by / dt;
    }

    fn tension(&self, at: &[Vec3]) -> f32 {
        let long: f32 = at.windows(2).map(|pair| pair[0].distance(pair[1])).sum();
        (self.taut + STIFF * (long / self.long - 1.)).max(0.4 * self.taut)
    }

    /// How much more it pulls at its right end, hanging so, than a straight one would.
    pub fn hauls(&self, at: &[Vec3]) -> Vec3 {
        let [.., before, last] = at else {
            return Vec3::ZERO;
        };
        self.tension(at) * (*before - *last).normalize() + self.taut * self.axes[0]
    }

    /// How far it has been carried aside from the straight way at one of its points.
    pub fn aside(&self, at: Vec3) -> Vec3 {
        let across = self.axes[2];
        across * (at - self.at[0]).dot(across)
    }

    /// So much of the way from the last peg that holds the sheet to the right end a point is.
    pub fn beyond(&self, i: usize) -> f32 {
        let last = self.rest[self.pegged[self.pegged.len() - 1]];
        let end = self.rest[self.rest.len() - 1];
        ((self.rest[i] - last) / (end - last)).max(0.)
    }

    /// So many seconds on.
    pub fn step(&mut self, dt: f32) {
        let taut = self.tension(&self.at);
        let count = self.at.len();
        let mut next = vec![Vec3::ZERO; count];
        for (k, axis) in self.axes.into_iter().enumerate() {
            let stiff = if k == 0 { STIFF } else { taut };
            // Along it every point has a place to go back to. Aside it has only its neighbours.
            let of = |i: usize| {
                (self.at[i] - self.at[0]).dot(axis) - if k == 0 { self.rest[i] } else { 0. }
            };
            // All of them at once, each between its two neighbours, from one end and back.
            let (mut share, mut sum) = (vec![0.; count], vec![0.; count]);
            sum[0] = of(0);
            for i in 1..count - 1 {
                let (before, after) = (stiff / self.apart[i - 1], stiff / self.apart[i]);
                let (weighs, drags) = (self.weighs[i] / (dt * dt), self.drags[i] / dt);
                let falls = if k == 1 { -9.8 * self.weighs[i] } else { 0. };
                let to = weighs * (of(i) + dt * self.speed[i].dot(axis)) + drags * of(i) + falls;
                let whole = weighs + drags + before * (1. - share[i - 1]) + after;
                share[i] = after / whole;
                sum[i] = (to + before * sum[i - 1]) / whole;
            }
            let mut place = of(count - 1);
            for i in (0..count).rev() {
                if i + 1 < count {
                    place = sum[i] + share[i] * place;
                }
                next[i] += axis * (place + if k == 0 { self.rest[i] } else { 0. });
            }
        }
        let first = self.at[0];
        // The ends stay as they are, and do not creep by what is rounded.
        for i in 1..count - 1 {
            let to = first + next[i];
            self.speed[i] = (to - self.at[i]) / dt;
            self.at[i] = to;
        }
    }

    /// Where it hangs between the last step and the one before.
    pub fn between(&self, share: f32) -> Vec<Vec3> {
        let points = self.was.iter().zip(&self.at);
        points.map(|(was, at)| was.lerp(*at, share)).collect()
    }
}
