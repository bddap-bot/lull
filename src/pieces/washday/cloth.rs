//! Two wet sheets, each a net of points that keep their distance, hung from pegs on a line that gives.
//! They are stepped at a fixed rate counted from the epoch, and after a while have all but
//! forgotten how they began, so that nearly the same folds hang everywhere.
use crate::noise::noise;
use crate::washday_brush::Brush;
use crate::washday_grass::Stem;
use crate::washday_line::Line;
use crate::washday_state::{Air, FAR, NEAR, WAY};
use macroquad::math::{vec2, vec3, Vec2, Vec3};

pub const STEPS: f64 = 60.;
/// Steps after which it hardly matters how a sheet hung before them.
pub const FORGETS: i64 = 660;
const STILL: i64 = 60;
const WITHIN: usize = 8;
const GRAVITY: f32 = 9.8;
/// How readily the cloth bends, and slants, and bends where it is hemmed.
const LIMP: f32 = 90.;
const SHEAR: f32 = 12.;
const HEM: f32 = 3.;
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
    /// How hard the line is drawn.
    pub taut: f32,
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
    /// How old it is: where it is worn it is limp, and has stretched.
    age: f32,
    /// How much of the wind gets to it between the lines.
    open: f32,
    pub own: f32,
}

/// The middle of the mend on the near sheet, across and down, and half its side.
pub const MEND: [f32; 3] = [1.98, 0.84, 0.17];

pub const SHEETS: [Cut; 2] = [
    Cut {
        from: vec3(-2.50, 2.00, 2.30),
        to: vec3(-0.16, 1.97, 2.92),
        line: [vec3(-4.2, 2.21, 1.85), vec3(3.34, 2.14, 3.85)],
        spare: &[0.285, 0.335, 0.71],
        taut: 62_000.,
        dense: 0.62,
        wide: 2.78,
        tall: 1.62,
        columns: 42,
        rows: 25,
        pegs: &[0., 0.36, 0.70, 1.],
        gone: (0, 0),
        after: NEAR,
        age: 1.,
        open: 0.72,
        own: 3.7,
    },
    Cut {
        from: vec3(0.72, 1.96, 4.92),
        to: vec3(2.66, 2.00, 4.62),
        line: [vec3(-3.4, 2.20, 5.55), vec3(3.34, 2.14, 4.52)],
        spare: &[0.71],
        taut: 26_000.,
        dense: 0.86,
        wide: 2.13,
        tall: 1.50,
        columns: 32,
        rows: 22,
        pegs: &[0., 0.48, 1.],
        gone: (5, 5),
        after: FAR,
        age: 0.12,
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
    /// How worn each vertex is.
    worn: Vec<f32>,
    ties: Vec<Tie>,
    /// Those from a peg, by where that is on the line.
    held: Vec<(usize, Tie)>,
    /// Which points are pegged.
    pegged: Vec<usize>,
    pub line: Line,
}

impl Cut {
    /// Whether a point of the net lies in the corner that was cut out.
    fn missing(&self, column: usize, row: usize) -> bool {
        column < self.gone.0 && row + self.gone.1 >= self.rows
    }
    /// Whether it lies on an edge, which is turned over and sewn: of the four, or of the cut.
    fn hemmed(&self, column: usize, row: usize) -> bool {
        let cut = (column == self.gone.0 && row + 1 + self.gone.1 >= self.rows)
            || (row + 1 + self.gone.1 == self.rows && column <= self.gone.0);
        let edge = row == 0 || row + 1 == self.rows || column == 0 || column + 1 == self.columns;
        edge || (self.gone.0 > 0 && cut)
    }
    /// Whether it lies under the mend, where there are two cloths.
    fn mended(&self, column: usize, row: usize) -> bool {
        let across = column as f32 / (self.columns - 1) as f32 * self.wide - MEND[0];
        let down = row as f32 / (self.rows - 1) as f32 * self.tall - MEND[1];
        self.gone.0 == 0 && across.abs().max(down.abs()) < MEND[2]
    }
    /// How worn it is at a share of its width and height, in 0..1: most where someone has lain.
    pub fn wear(&self, u: f32, v: f32) -> f32 {
        let lain = (-((u - 0.50) / 0.27).powi(2) - ((v - 0.60) / 0.30).powi(2)).exp();
        let here = noise(u * 7. + self.own, v * 4.3) - 0.5 + 0.5 * (noise(u * 17., v * 11.) - 0.5);
        self.age * (0.22 + 0.55 * lain + 0.85 * here).clamp(0., 1.)
    }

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
                // A hem is four cloths thick, and the lowest is turned over widest.
                let weighs = if row == rows - 1 {
                    2.8
                } else if cut.hemmed(column, row) {
                    2.3
                } else if cut.mended(column, row) {
                    2.1
                } else {
                    1. - 0.25
                        * cut.wear(
                            column as f32 / (columns - 1) as f32,
                            row as f32 / (rows - 1) as f32,
                        )
                };
                light.push(if cut.missing(column, row) {
                    0.
                } else {
                    1. / weighs
                });
            }
        }
        let hangs: Vec<(usize, Vec3)> = cut
            .pegs
            .iter()
            .map(|u| {
                let column = (u * (columns - 1) as f32).round() as usize;
                let mut p = cut.from + along * (column as f32 / (columns - 1) as f32);
                p.y -= 0.035 * (std::f32::consts::PI * u).sin();
                (column, p)
            })
            .collect();
        // It is gathered in the jaws, so that more of it hangs right below them.
        for (i, _) in &hangs {
            for row in 1..4 {
                for column in i.saturating_sub(1)..=(i + 1).min(columns - 1) {
                    let light = &mut light[row * columns + column];
                    *light = light.min(1. / (3.6 - 0.7 * row as f32));
                }
            }
        }
        for (i, p) in &hangs {
            light[*i] = 0.;
            at[*i] = *p;
        }
        let mut ties = vec![];
        // How limp the cloth is at a place, and by how much it has stretched there.
        let worn = |(column, row): (usize, usize)| {
            let wear = cut.wear(
                column as f32 / (columns - 1) as f32,
                row as f32 / (rows - 1) as f32,
            );
            let limp = if cut.mended(column, row) {
                0.3
            } else {
                1. + 7. * wear * wear
            };
            // The thread of a hem has drawn it in, and the mend has shrunk less often.
            let long = if cut.hemmed(column, row) {
                -0.006 * cut.age
            } else {
                0.02 * wear
            };
            (limp, 1. + long)
        };
        let mut tie = |a: (usize, usize), b: (usize, usize), yields: f32| {
            if cut.missing(a.0, a.1) || cut.missing(b.0, b.1) {
                return;
            }
            let across = (a.0 as f32 - b.0 as f32) * dx;
            let down = (a.1 as f32 - b.1 as f32) * dy;
            let ((limp, long), (limper, longer)) = (worn(a), worn(b));
            let long = 0.5 * (long + longer);
            ties.push(Tie {
                a: (a.1 * columns + a.0) as u16,
                b: (b.1 * columns + b.0) as u16,
                rest: (across * across + down * down) * long * long,
                yields: yields * 0.5 * (limp + limper),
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
                    tie(here, (column + 1, row + 1), SHEAR);
                    tie((column + 1, row), (column, row + 1), SHEAR);
                }
                // A hem will not fold so small.
                let stiff = |b: (usize, usize)| {
                    let hem = cut.hemmed(column, row) && cut.hemmed(b.0, b.1);
                    if hem {
                        HEM
                    } else {
                        LIMP
                    }
                };
                if column + 2 < columns {
                    let b = (column + 2, row);
                    tie(here, b, stiff(b));
                }
                if row + 2 < rows {
                    let b = (column, row + 2);
                    tie(here, b, stiff(b));
                }
            }
        }
        ties.retain(|tie| light[tie.a as usize] + light[tie.b as usize] > 0.);
        let (held, ties): (Vec<Tie>, _) = ties
            .into_iter()
            .partition(|tie| light[tie.a as usize] * light[tie.b as usize] == 0.);
        let (wide, tall) = (2 * columns - 1, 2 * rows - 1);
        let worn = (0..wide * tall)
            .map(|i| {
                let (u, v) = (i % wide, i / wide);
                cut.wear(u as f32 / (wide - 1) as f32, v as f32 / (tall - 1) as f32)
            })
            .collect();
        let (pegged, pegs): (Vec<usize>, Vec<Vec3>) = hangs.into_iter().unzip();
        let line = Line::new(cut, &pegs);
        let held = held.into_iter().map(|tie| {
            let on = |i: u16| pegged.iter().position(|peg| *peg == i as usize);
            match (on(tie.a), on(tie.b)) {
                (Some(k), _) => (line.pegged[k], tie),
                (_, Some(k)) => {
                    let (a, b) = (tie.b, tie.a);
                    (line.pegged[k], Tie { a, b, ..tie })
                }
                _ => unreachable!("a point that cannot move and is no peg"),
            }
        });
        let held = held.collect();
        let mut sheet = Self {
            cut,
            was: at.clone(),
            speed: vec![Vec3::ZERO; at.len()],
            at,
            light,
            worn,
            ties,
            held,
            pegged,
            line,
        };
        // Each thread has a length of its own, which the net has to come to at rest, or it would leap.
        for _ in 0..60 {
            sheet.hold();
        }
        sheet.pad();
        sheet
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
                // No more in a step than would carry it along with the wind.
                let most = 0.6 * STEPS as f32;
                let push = straight * (CATCHES * self.light[i].max(0.3) * straight.abs()).min(most);
                // What slides along the cloth drags on it a little.
                let force = push * n + 0.16 * (meets - straight * n);
                force - vec3(0., GRAVITY, 0.)
            })
            .collect();
        self.was.copy_from_slice(&self.at);

        self.line.begin();
        let mut before = self.at.clone();
        for _ in 0..WITHIN {
            let calm = 1. - 0.9 * dt;
            for (i, speed) in self.speed.iter_mut().enumerate() {
                before[i] = self.at[i];
                if self.light[i] > 0. {
                    *speed = *speed * calm + pushes[i] * dt;
                    self.at[i] += *speed * dt;
                }
            }
            self.line.step(dt);
            for (i, on) in self.pegged.iter().zip(&self.line.pegged) {
                self.at[*i] = self.line.at[*on];
            }
            // The line holds the peg, and gives with it.
            for (on, tie) in &self.held {
                let (on, peg, cloth) = (*on, tie.a as usize, tie.b as usize);
                let (holds, light) = (self.line.light(on, dt), self.light[cloth]);
                let way = self.at[cloth] - self.at[peg];
                let far = way.length_squared();
                let pull = (far - tie.rest) / ((far + tie.rest) * (holds + light + tie.yields));
                self.line.tug(on, way * (holds * pull), dt);
                self.at[peg] = self.line.at[on];
                self.at[cloth] -= way * (light * pull);
            }
            self.hold();
            for (i, speed) in self.speed.iter_mut().enumerate() {
                *speed = (self.at[i] - before[i]) / dt;
            }
        }
        self.pad();
    }

    /// Brings what the threads tie together to their length, each once.
    fn hold(&mut self) {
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
    }

    /// Lays what is missing in line with what is there, for the curves that end at its edge.
    fn pad(&mut self) {
        let (columns, rows) = (self.cut.columns, self.cut.rows);
        let (across, up) = self.cut.gone;
        for row in rows - up..rows {
            for column in (0..across).rev() {
                let i = row * columns + column;
                let aside = 2. * self.at[i + 1] - self.at[i + 2];
                let above = 2. * self.at[i - columns] - self.at[i - 2 * columns];
                // Nearer the one edge, or the other.
                let share =
                    (across - column) as f32 / (across - column + row + up + 1 - rows) as f32;
                self.at[i] = aside.lerp(above, share);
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

    /// Between what it hangs just now one way from a place: the least and the most of its points.
    pub fn spans(&self, from: Vec3, way: Vec3) -> [f32; 2] {
        let there = self
            .at
            .iter()
            .zip(&self.light)
            .filter(|(_, light)| **light > 0.);
        there.fold([f32::MAX, f32::MIN], |[least, most], (p, _)| {
            let far = (*p - from).dot(way);
            [least.min(far), most.max(far)]
        })
    }

    /// Whether the hem is on its way somewhere.
    pub fn hurries(&self) -> bool {
        let first = self.speed.len() - self.cut.columns + self.cut.gone.0;
        let hem = &self.speed[first..];
        hem.iter().map(|speed| speed.length_squared()).sum::<f32>() > 0.1 * hem.len() as f32
    }

    /// The cloth where what grows from a place meets it, from the hem up: metres from there one way,
    /// and up. No more of it than hangs so high, as it is or as it is about to be.
    pub fn edge(
        &self,
        from: Vec3,
        way: Vec3,
        along: Vec3,
        bow: &[Vec3],
        (high, ahead): (f32, f32),
        out: &mut Vec<Vec2>,
    ) {
        out.clear();
        let (columns, rows) = (self.cut.columns, self.cut.rows);
        let last = (columns - 1) as f32;
        // What leans along the line comes to another part of the cloth with its tip.
        let tip = bow[bow.len() - 1];
        let leans = |y: f32| tip.z * (y / tip.y.max(0.05)).clamp(0., 1.).powi(2);
        let from_end = from.dot(along);
        let mut column = last * (from.x - self.cut.from.x) / (self.cut.to.x - self.cut.from.x);
        for row in (0..rows).rev() {
            let mut p = Vec3::ZERO;
            for _ in 0..if row + 1 == rows { 3 } else { 1 } {
                let i = column.clamp(0., last - 1.) as usize;
                let (a, b) = (row * columns + i, row * columns + i + 1);
                let share = column - i as f32;
                p = self.at[a].lerp(self.at[b], share)
                    + self.speed[a].lerp(self.speed[b], share) * ahead;
                let apart = (self.at[b] - self.at[a]).dot(along).max(0.02);
                let seek = from_end + leans(p.y);
                column = (column + (seek - p.dot(along)) / apart).clamp(-1., last + 1.);
            }
            let gone = column < self.cut.gone.0 as f32 && row + self.cut.gone.1 >= rows;
            if gone || !(0. ..=last).contains(&column) {
                continue;
            }
            out.push(vec2((p - from).dot(way), p.y));
            if p.y > high {
                break;
            }
        }
    }

    /// At so many places along it: how high the lower hem hangs, how far that is behind the line, and
    /// how much farther the cloth goes for each metre up from there.
    pub fn hangs<const N: usize>(&self, share: f32) -> [[f32; N]; 3] {
        let (columns, rows) = (self.cut.columns, self.cut.rows);
        let at = |row: usize, i: usize| {
            let at = row * columns + i * (columns - 1) / (N - 1);
            let p = self.was[at].lerp(self.at[at], share);
            (p.y, p.z - self.cut.depth(p.x))
        };
        let mut hangs = [[0.; N]; 3];
        for i in 0..N {
            let ((low, out), (high, there)) = (at(rows - 1, i), at(rows * 2 / 3, i));
            let slant = (there - out) / (high - low).max(0.1);
            (hangs[0][i], hangs[1][i], hangs[2][i]) = (low, out, slant.clamp(-1.5, 0.5));
        }
        hangs
    }

    /// Which way the cloth pulls each of the pegs that hold it.
    pub fn pulls(&self, share: f32) -> Vec<Vec3> {
        let points = self.between(share);
        let way = |i: &usize| (points[i + 2 * self.cut.columns] - points[*i]).normalize();
        self.pegged.iter().map(way).collect()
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
        let share = |i: usize, most: usize| i as f32 / (most - 1) as f32;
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
                out.extend([share(column, wide), share(row, tall), pressed, self.worn[i]]);
            }
        }
    }
    pub const FLOATS: usize = 10;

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
    pub grass: [Brush; 2],
    stepped: i64,
}
impl Washing {
    /// They still have to come to rest.
    pub fn new(epoch: f64, [near, far]: [Vec<Stem>; 2]) -> Self {
        Self {
            sheets: SHEETS.each_ref().map(Sheet::new),
            grass: [Brush::new(&SHEETS[0], near), Brush::new(&SHEETS[1], far)],
            stepped: (epoch * STEPS) as i64 - FORGETS,
        }
    }
    /// The second of the epoch they have come to.
    pub fn reached(&self) -> f64 {
        self.stepped as f64 / STEPS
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
            for (sheet, grass) in self.sheets.iter_mut().zip(&mut self.grass) {
                sheet.step(epoch, &air);
                grass.step(sheet, epoch, &air, 1. / STEPS as f32);
            }
        }
        (self.stepped >= last).then(|| (due - (self.stepped - 1) as f64).clamp(0., 1.) as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::washday_grass::Yard;
    use crate::washday_state::{Passage, MET, SLOW};
    const NOW: u64 = 3_000_000;

    fn hung(epoch: f64) -> Washing {
        let mut washing = Washing::new(epoch, Default::default());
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
                let threads = sheet
                    .ties
                    .iter()
                    .chain(sheet.held.iter().map(|(_, tie)| tie))
                    .filter(|tie| tie.yields == 0.);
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
                    let [hem, ..] = washing.sheets[i].hangs::<9>(1.);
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
        // A fold may fall to either side, so that one moment tells little.
        let apart = std::thread::scope(|scope| {
            let passages = (NOW..NOW + 4).map(Passage::of);
            let asked = passages.map(|passage| {
                scope.spawn(move || {
                    // Calm, in the gust that carries, and when it has just let go.
                    let moments = [
                        passage.begins() + 200.,
                        passage.carried,
                        passage.carried + 9.,
                    ];
                    moments.map(|at| {
                        let mut early = hung(at - 9.);
                        for i in 1..=9 {
                            early.follow(at - 9. + i as f64, usize::MAX);
                        }
                        let late = hung(at);
                        [0, 1].map(|i| {
                            let (a, b) = (&early.sheets[i].at, &late.sheets[i].at);
                            let apart = a.iter().zip(b).map(|(a, b)| a.distance_squared(*b));
                            (apart.sum::<f32>() / a.len() as f32).sqrt()
                        })
                    })
                })
            });
            let asked: Vec<_> = asked.collect();
            let told = asked.into_iter().map(|one| one.join().unwrap());
            told.collect::<Vec<_>>().concat().concat()
        });
        let mean = apart.iter().sum::<f32>() / apart.len() as f32;
        assert!(mean < 0.06, "{mean} m: {apart:?}");
        assert!(apart.iter().all(|apart| *apart < 0.25), "{apart:?}");
    }

    #[test]
    fn grass_keeps_out_of_the_cloth() {
        let tall = Yard::grown().tall();
        std::thread::scope(|scope| {
            for number in NOW..NOW + 3 {
                let tall = tall.clone();
                scope.spawn(move || {
                    let carried = Passage::of(number).carried;
                    let from = carried - 7.;
                    let mut washing = Washing::new(from, tall);
                    washing.follow(from, usize::MAX);
                    let (mut through, mut passed) = (0, 0);
                    let mut before = [vec![], vec![]];
                    for i in 1..=1200 {
                        let epoch = from + i as f64 / 60.;
                        washing.follow(epoch, usize::MAX);
                        let at = washing.reached();
                        for ((sheet, grass), before) in
                            (washing.sheets.iter().zip(&washing.grass)).zip(&mut before)
                        {
                            let now = grass.through(sheet, at, &Air::at(at));
                            through += now.iter().filter(|now| now.0).count();
                            let pairs = before.iter().zip(&now);
                            passed += pairs
                                .filter(|(was, now): &(&(bool, Option<bool>), _)| {
                                    was.1.is_some_and(|was| now.1 == Some(!was))
                                })
                                .count();
                            *before = now;
                        }
                    }
                    // A few are caught for a step or two when the cloth comes down on them fastest.
                    assert!(through < 20 && passed < 4, "{number}: {through}, {passed}");
                    for (sheet, grass) in washing.sheets.iter().zip(&washing.grass) {
                        let over = |push: [f32; 2]| push[0].hypot(push[1]);
                        let most = grass.pushed(sheet.cut, 1.).map(over).fold(0., f32::max);
                        assert!(most < 0.8, "{number}: one still lies, {most}");
                    }
                });
            }
        });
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
