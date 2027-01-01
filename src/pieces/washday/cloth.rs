//! Two wet sheets, each a net of points that keep their distance, hung from pegs on a line that gives.
//! They are stepped at a fixed rate counted from the epoch, and after a few seconds have all but
//! forgotten how they began, so that nearly the same folds hang everywhere.
use crate::noise::noise;
use crate::washday_state::{Air, FAR, NEAR, WAY};
use macroquad::math::{vec3, Vec3};

pub const STEPS: f64 = 60.;
/// Steps after which it hardly matters how a sheet hung before them.
pub const FORGETS: i64 = 540;
const STILL: i64 = 60;
const WITHIN: usize = 8;
const GRAVITY: f32 = 9.8;
/// Air on wet cotton: half the density of the air times what it catches, over the weight.
const CATCHES: f32 = 3.1;
/// Which way it blows, which is a little up.
const BLOWS: Vec3 = vec3(WAY[0], 0.14, WAY[1]);

/// How a sheet is cut and hung.
pub struct Cut {
    /// Where its upper corners are pegged, in metres.
    pub from: Vec3,
    pub to: Vec3,
    /// Between what its line is drawn, and where else on that there are pegs, as shares of the way
    /// from the last of its own to the end.
    pub line: [Vec3; 2],
    pub spare: &'static [f32],
    /// How much of it a ray of light meets.
    pub dense: f32,
    /// Metres of cloth along the line and down.
    pub wide: f32,
    pub tall: f32,
    pub columns: usize,
    pub rows: usize,
    /// Shares of its width at which it is pegged.
    pub pegs: &'static [f32],
    /// Cells missing at the lower corner nearest the other sheet, across and up.
    pub gone: (usize, usize),
    /// When a front comes to it.
    after: f64,
    /// How much of the wind gets to it between the lines.
    open: f32,
    pub own: f32,
}

pub const SHEETS: [Cut; 2] = [
    Cut {
        from: vec3(-2.50, 2.00, 2.30),
        to: vec3(-0.16, 1.97, 2.92),
        line: [vec3(-4.2, 2.03, 1.85), vec3(3.34, 2.06, 3.85)],
        spare: &[0.285, 0.335, 0.71],
        dense: 0.62,
        wide: 2.78,
        tall: 1.62,
        columns: 42,
        rows: 25,
        pegs: &[0., 0.36, 0.70, 1.],
        gone: (0, 0),
        after: NEAR,
        open: 0.72,
        own: 3.7,
    },
    Cut {
        from: vec3(0.72, 1.96, 4.92),
        to: vec3(2.66, 2.00, 4.62),
        line: [vec3(-3.4, 2.02, 5.55), vec3(3.34, 2.06, 4.52)],
        spare: &[0.71],
        dense: 0.86,
        wide: 2.13,
        tall: 1.50,
        columns: 32,
        rows: 22,
        pegs: &[0., 0.48, 1.],
        gone: (5, 5),
        after: FAR,
        open: 0.64,
        own: 41.3,
    },
];

struct Tie {
    a: u16,
    b: u16,
    /// Squared.
    rest: f32,
    yields: f32,
}

pub struct Sheet {
    pub cut: &'static Cut,
    at: Vec<Vec3>,
    /// Where each point was a step ago.
    was: Vec<Vec3>,
    speed: Vec<Vec3>,
    /// How easily a point is moved: not at all at a peg, less at a hem.
    light: Vec<f32>,
    ties: Vec<Tie>,
    pegged: Vec<(usize, Vec3)>,
    /// How far the line has been pulled from where it hangs.
    swings: [Vec3; 2],
}

impl Cut {
    /// How far away the line is that it hangs from, so far to the right.
    pub fn depth(&self, x: f32) -> f32 {
        self.from.z + (x - self.from.x) * (self.to.z - self.from.z) / (self.to.x - self.from.x)
    }
}

impl Sheet {
    pub fn new(cut: &'static Cut) -> Self {
        let (columns, rows) = (cut.columns, cut.rows);
        let (dx, dy) = (
            cut.wide / (columns - 1) as f32,
            cut.tall / (rows - 1) as f32,
        );
        let mut at = vec![];
        let mut light = vec![];
        let along = cut.to - cut.from;
        for row in 0..rows {
            for column in 0..columns {
                let u = column as f32 / (columns - 1) as f32;
                let mut p = cut.from + along * u;
                p.y -= row as f32 * dy;
                // Not quite flat, so that it has a side to fall to.
                p.z += 0.16
                    * (noise(u * 9. + cut.own, row as f32 * 0.1) - 0.5)
                    * (row as f32 * 0.2).min(1.);
                at.push(p);
                let hem = row == rows - 1 || column == 0 || column == columns - 1;
                light.push(if hem { 0.55 } else { 1. });
            }
        }
        let pegged: Vec<(usize, Vec3)> = cut
            .pegs
            .iter()
            .map(|u| {
                let column = (u * (columns - 1) as f32).round() as usize;
                let mut p = cut.from + along * (column as f32 / (columns - 1) as f32);
                p.y -= 0.035 * (std::f32::consts::PI * u).sin();
                (column, p)
            })
            .collect();
        for (i, p) in &pegged {
            light[*i] = 0.;
            at[*i] = *p;
        }
        let mut ties = vec![];
        let mut tie = |a: (usize, usize), b: (usize, usize), yields: f32| {
            let across = (a.0 as f32 - b.0 as f32) * dx;
            let down = (a.1 as f32 - b.1 as f32) * dy;
            ties.push(Tie {
                a: (a.1 * columns + a.0) as u16,
                b: (b.1 * columns + b.0) as u16,
                rest: across * across + down * down,
                yields,
            });
        };
        for row in 0..rows {
            for column in 0..columns {
                let here = (column, row);
                if column + 1 < columns {
                    tie(here, (column + 1, row), 0.);
                }
                if row + 1 < rows {
                    tie(here, (column, row + 1), 0.);
                }
                if column + 1 < columns && row + 1 < rows {
                    tie(here, (column + 1, row + 1), 0.05);
                    tie((column + 1, row), (column, row + 1), 0.05);
                }
                // A hem is four cloths thick and will not fold so small.
                let stiff = |hem: bool| if hem { 0.25 } else { 1.8 };
                if column + 2 < columns {
                    tie(here, (column + 2, row), stiff(row == 0 || row + 1 == rows));
                }
                if row + 2 < rows {
                    tie(
                        here,
                        (column, row + 2),
                        stiff(column == 0 || column + 1 == columns),
                    );
                }
            }
        }
        ties.retain(|tie| light[tie.a as usize] + light[tie.b as usize] > 0.);
        Self {
            cut,
            was: at.clone(),
            speed: vec![Vec3::ZERO; at.len()],
            at,
            light,
            ties,
            pegged,
            swings: [Vec3::ZERO; 2],
        }
    }

    fn normal(&self, i: usize) -> Vec3 {
        let points = &self.at;
        let (columns, rows) = (self.cut.columns, self.cut.rows);
        let (column, row) = (i % columns, i / columns);
        let left = if column > 0 { i - 1 } else { i };
        let right = if column + 1 < columns { i + 1 } else { i };
        let above = if row > 0 { i - columns } else { i };
        let below = if row + 1 < rows { i + columns } else { i };
        (points[right] - points[left])
            .cross(points[above] - points[below])
            .normalize_or_zero()
    }

    /// One step, which ends at a second of the epoch.
    fn step(&mut self, epoch: f64, air: &Air) {
        let blows = air.blows(self.cut.after) * self.cut.open;
        // Eddies pass over the cloth with the wind. They come round after a while that no fold lasts.
        let drift = (epoch % 4096.) as f32;
        let columns = self.cut.columns;
        let dt = 1. / STEPS as f32 / WITHIN as f32;
        let mut pulled = Vec3::ZERO;
        let pushes: Vec<Vec3> = (0..self.at.len())
            .map(|i| {
                let (u, v) = ((i % columns) as f32, (i / columns) as f32);
                let big = noise(
                    u * 0.075 - drift * 0.9 + self.cut.own,
                    v * 0.06 + drift * 0.31,
                );
                let small = noise(
                    u * 0.19 - drift * 2.3,
                    v * 0.17 - drift * 0.7 + self.cut.own,
                );
                let here = blows * (0.45 + 0.80 * big + 0.44 * small);
                let veers = noise(drift * 0.23 + self.cut.own, u * 0.05) - 0.5;
                let wind = BLOWS * here - vec3(0.7 * veers * blows, 0., 0.);
                let meets = wind - self.speed[i];
                let n = self.normal(i);
                let straight = meets.dot(n);
                let push = CATCHES * self.light[i].max(0.3) * straight * straight.abs();
                // What slides along the cloth drags on it a little.
                let force = push * n + 0.16 * (meets - straight * n);
                pulled += force / self.at.len() as f32;
                force - vec3(0., GRAVITY, 0.)
            })
            .collect();
        self.was.copy_from_slice(&self.at);

        // The line swings as a whole.
        let [place, moving] = &mut self.swings;
        let each = 1. / STEPS as f32;
        let aim = pulled * vec3(0.006, 0.010, 0.010);
        *moving += each * (62. * (aim - *place) - 4.2 * *moving);
        *place += each * *moving;
        let place = *place;
        let holds: Vec<(usize, Vec3)> = self
            .pegged
            .iter()
            .map(|&(i, p)| {
                let u = i as f32 / (columns - 1) as f32;
                let gives = 0.55 + 0.45 * (std::f32::consts::PI * u).sin();
                (i, p + place * gives)
            })
            .collect();
        let from: Vec<Vec3> = holds.iter().map(|(i, _)| self.at[*i]).collect();

        let mut before = self.at.clone();
        for within in 0..WITHIN {
            let calm = 1. - 0.9 * dt;
            for (i, speed) in self.speed.iter_mut().enumerate() {
                before[i] = self.at[i];
                if self.light[i] > 0. {
                    *speed = *speed * calm + pushes[i] * dt;
                    self.at[i] += *speed * dt;
                }
            }
            let share = (within + 1) as f32 / WITHIN as f32;
            for ((i, to), from) in holds.iter().zip(&from) {
                self.at[*i] = from.lerp(*to, share);
            }
            for tie in &self.ties {
                let (a, b) = (tie.a as usize, tie.b as usize);
                let (wa, wb) = (self.light[a], self.light[b]);
                let way = self.at[b] - self.at[a];
                let far = way.length_squared();
                // As good as the difference over the distance, while they are nearly the same.
                let pull = (far - tie.rest) / ((far + tie.rest) * (wa + wb + tie.yields));
                self.at[a] += way * (wa * pull);
                self.at[b] -= way * (wb * pull);
            }
            for (i, speed) in self.speed.iter_mut().enumerate() {
                *speed = (self.at[i] - before[i]) / dt;
            }
        }
    }

    /// Points between the last step and the one before.
    fn between(&self, share: f32) -> Vec<Vec3> {
        self.was
            .iter()
            .zip(&self.at)
            .map(|(was, at)| was.lerp(*at, share))
            .collect()
    }

    /// How high the lower hem hangs at so many places along it.
    pub fn hem<const N: usize>(&self, share: f32) -> [f32; N] {
        let first = (self.cut.rows - 1) * self.cut.columns;
        std::array::from_fn(|i| {
            let at = first + i * (self.cut.columns - 1) / (N - 1);
            self.was[at].lerp(self.at[at], share).y
        })
    }

    /// Where the pegs are.
    pub fn pegs(&self, share: f32) -> Vec<Vec3> {
        let points = self.between(share);
        self.pegged.iter().map(|(i, _)| points[*i]).collect()
    }

    /// Vertices twice as fine as the net, on smooth curves through its points: place, normal, where
    /// on the cloth, and how much it is pressed together there.
    pub fn vertices(&self, share: f32, out: &mut Vec<f32>) {
        let (columns, rows) = (self.cut.columns, self.cut.rows);
        let (wide, tall) = (2 * columns - 1, 2 * rows - 1);
        let points = self.between(share);
        let middle = |a: Vec3, b: Vec3, c: Vec3, d: Vec3| (9. * (b + c) - a - d) / 16.;
        let past = |a: Vec3, b: Vec3| a + (a - b);
        let mut fine = vec![Vec3::ZERO; wide * tall];
        for row in 0..rows {
            let line = &points[row * columns..(row + 1) * columns];
            for column in 0..columns {
                fine[2 * row * wide + 2 * column] = line[column];
                if column + 1 < columns {
                    let (b, c) = (line[column], line[column + 1]);
                    let a = if column > 0 {
                        line[column - 1]
                    } else {
                        past(b, c)
                    };
                    let d = if column + 2 < columns {
                        line[column + 2]
                    } else {
                        past(c, b)
                    };
                    fine[2 * row * wide + 2 * column + 1] = middle(a, b, c, d);
                }
            }
        }
        for row in 0..rows - 1 {
            for column in 0..wide {
                let of = |row: usize| fine[2 * row * wide + column];
                let (b, c) = (of(row), of(row + 1));
                let a = if row > 0 { of(row - 1) } else { past(b, c) };
                let d = if row + 2 < rows {
                    of(row + 2)
                } else {
                    past(c, b)
                };
                fine[(2 * row + 1) * wide + column] = middle(a, b, c, d);
            }
        }
        let rest = self.cut.wide / (wide - 1) as f32;
        out.clear();
        for row in 0..tall {
            for column in 0..wide {
                let i = row * wide + column;
                let left = fine[if column > 0 { i - 1 } else { i }];
                let right = fine[if column + 1 < wide { i + 1 } else { i }];
                let above = fine[if row > 0 { i - wide } else { i }];
                let below = fine[if row + 1 < tall { i + wide } else { i }];
                let across = right - left;
                let n = across.cross(above - below).normalize_or_zero();
                let steps = (column > 0) as u8 + (column + 1 < wide) as u8;
                let pressed = 1. - across.length() / (rest * steps as f32);
                out.extend(fine[i].to_array());
                out.extend(n.to_array());
                out.extend([
                    column as f32 / (wide - 1) as f32,
                    row as f32 / (tall - 1) as f32,
                    pressed,
                ]);
            }
        }
    }
    pub const FLOATS: usize = 9;

    pub fn indices(&self) -> Vec<u16> {
        let (wide, tall) = (2 * self.cut.columns - 1, 2 * self.cut.rows - 1);
        let (across, up) = self.cut.gone;
        let mut indices = vec![];
        for row in 0..tall - 1 {
            for column in 0..wide - 1 {
                if column < 2 * across && row + 1 + 2 * up >= tall {
                    continue;
                }
                let a = (row * wide + column) as u16;
                let below = a + wide as u16;
                indices.extend([a, a + 1, below, a + 1, below + 1, below]);
            }
        }
        indices
    }
}

/// Both sheets at a moment of the epoch.
pub struct Washing {
    pub sheets: [Sheet; 2],
    stepped: i64,
}
impl Washing {
    /// They still have to come to rest.
    pub fn new(epoch: f64) -> Self {
        Self {
            sheets: SHEETS.each_ref().map(Sheet::new),
            stepped: (epoch * STEPS) as i64 - FORGETS,
        }
    }
    /// Steps on, but no more than so many steps. Gives how far the moment lies between the last
    /// two, once they have been caught up with.
    pub fn follow(&mut self, epoch: f64, most: usize) -> Option<f32> {
        let due = epoch * STEPS;
        let last = due as i64 + 1;
        // Where the clock was set back a little, the sheets hang still until it has come round.
        if !(-STILL..=FORGETS).contains(&(last - self.stepped)) {
            self.stepped = last - FORGETS;
        }
        for _ in 0..most {
            if self.stepped >= last {
                break;
            }
            self.stepped += 1;
            let epoch = self.stepped as f64 / STEPS;
            let air = Air::at(epoch);
            for sheet in &mut self.sheets {
                sheet.step(epoch, &air);
            }
        }
        (self.stepped >= last).then(|| (due - (self.stepped - 1) as f64).clamp(0., 1.) as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::washday_state::{Passage, MET, SLOW};
    const NOW: u64 = 3_000_000;

    fn hung(epoch: f64) -> Washing {
        let mut washing = Washing::new(epoch);
        washing.follow(epoch, usize::MAX).unwrap();
        washing
    }

    #[test]
    fn wet_cotton_does_not_stretch() {
        let carried = Passage::of(NOW).carried;
        let mut washing = hung(carried - 5.);
        for i in 0..600 {
            washing.follow(carried - 5. + i as f64 / 60., 10);
            for sheet in &washing.sheets {
                let threads = sheet.ties.iter().filter(|tie| tie.yields == 0.);
                let share = threads.fold(0., |most, tie| {
                    let way = sheet.at[tie.b as usize] - sheet.at[tie.a as usize];
                    (way.length_squared() / tie.rest).sqrt().max(most)
                });
                assert!(share < 1.13, "{i}: {share}");
            }
        }
    }

    #[test]
    fn the_far_sheet_is_up_while_the_near_one_comes_down() {
        for number in NOW..NOW + 4 {
            let carried = Passage::of(number).carried;
            let mut washing = hung(carried - 6.);
            let hems = |washing: &Washing| {
                [0, 1].map(|i| {
                    let hem = washing.sheets[i].hem::<9>(1.);
                    hem.iter().sum::<f32>() / 9.
                })
            };
            let rest = [0, 1].map(|i| SHEETS[i].from.y - SHEETS[i].tall);
            let mut lifted = |after: f64| {
                while washing.follow(carried + after, 60).is_none() {}
                let now = hems(&washing);
                [now[0] - rest[0], now[1] - rest[1]]
            };
            let (before, carries, over) = (lifted(-1.2), lifted(0.6), lifted(3.2));
            assert!(before[0] > 0.3, "{number}: {before:?}");
            assert!(carries[1] > 0.25, "{number}: {carries:?}");
            assert!(
                over[0] < 0.6 * before[0] && over[1] > 0.25,
                "{number}: {before:?} {over:?}"
            );
        }
    }

    #[test]
    fn whoever_comes_later_sees_the_same_folds() {
        let passage = Passage::of(NOW);
        // Calm, in the gust that carries, and when it has just let go.
        for at in [
            passage.begins() + 200.,
            passage.carried,
            passage.carried + 9.,
        ] {
            let mut early = hung(at - 40.);
            for i in 1..=40 {
                early.follow(at - 40. + i as f64, usize::MAX);
            }
            let late = hung(at);
            for (a, b) in early.sheets.iter().zip(&late.sheets) {
                let apart = a.at.iter().zip(&b.at).map(|(a, b)| a.distance_squared(*b));
                let mean = (apart.sum::<f32>() / a.at.len() as f32).sqrt();
                assert!(mean < 0.1, "{mean} m");
            }
        }
    }

    #[test]
    fn a_front_is_in_the_grass_when_it_is_in_the_sheets() {
        for (cut, comes) in SHEETS.iter().zip([NEAR, FAR]) {
            let middle = (cut.from + cut.to) / 2.;
            let met = (middle.x * WAY[0] + middle.z * WAY[1] - MET) * SLOW;
            assert!((met as f64 - comes).abs() < 0.02, "{met}");
        }
    }

    #[test]
    fn a_clock_set_back_does_not_lay_the_sheets_flat() {
        let at = Passage::of(NOW).carried;
        for back in [0.3, 40.] {
            let mut washing = hung(at);
            let before = washing.sheets[1].at.clone();
            washing.follow(at - back, 2);
            let moved = before.iter().zip(&washing.sheets[1].at);
            assert!(moved.map(|(a, b)| a.distance(*b)).fold(0., f32::max) < 0.3);
        }
    }
}
