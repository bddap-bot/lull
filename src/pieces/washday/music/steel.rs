//! Steel strings on a small wooden box, tuned to a chord. A glass moves along one of them and the
//! bare thumb takes the low ones. The others are never touched and hum along.
use super::reed::{eased, Push};
use super::room::Room;
use crate::rest::rest;
use crate::synth::{ease, rounded, Band, Random};
use std::f32::consts::{PI, TAU};

/// The glass on its way: seconds, how long it takes, and where to, as a MIDI number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Move {
    pub at: f32,
    pub over: f32,
    pub to: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pluck {
    pub at: f32,
    pub hard: f32,
    /// How much of the nail is in it.
    pub keen: f32,
}
/// The hand rocks the glass about a note, by so many cents.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shake {
    pub at: f32,
    pub until: f32,
    pub cents: f32,
}
/// The thumb on an open string.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thumb {
    pub at: f32,
    pub string: usize,
    pub hard: f32,
}

pub const STRINGS: usize = 5;

#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub starts: f32,
    pub moves: Vec<Move>,
    pub plucks: Vec<Pluck>,
    /// How much of it is let through, from second to second. All of it when nothing is said.
    pub lets_up: Vec<Push>,
    pub shakes: Vec<Shake>,
    pub thumbs: Vec<Thumb>,
    /// Open strings, as MIDI numbers from the lowest.
    pub tuning: [f32; STRINGS],
    /// When everything has been left to ring out.
    pub lasting: f32,
    pub seed: u32,
}

impl Part {
    /// Goes on with another, whose first note is plucked at a second.
    pub fn then(&mut self, next: Part, at: f32) {
        self.moves.push(Move {
            at: at - 0.45,
            over: 0.4,
            to: next.starts,
        });
        self.moves.extend(next.moves);
        self.plucks.extend(next.plucks);
        self.shakes.extend(next.shakes);
        self.thumbs.extend(next.thumbs);
        self.lasting = next.lasting;
    }
}

fn hertz(note: f32) -> f32 {
    440. * ((note - 69.) / 12.).exp2()
}
fn opening(pitch: f32, rate: f32) -> f32 {
    1. - (-TAU * pitch / rate).exp()
}

/// A wave going round a string in one plane.
struct Round {
    line: Vec<f32>,
    at: usize,
    late: f32,
    step: f32,
    dull: f32,
    keep: f32,
    lost: f32,
}
impl Round {
    fn new() -> Self {
        Self {
            line: vec![0.; 4096],
            at: 0,
            late: 200.,
            step: 0.,
            dull: 0.,
            keep: 0.99,
            lost: 0.3,
        }
    }
    /// Seconds until it has died away at its own pitch, and how much of the highs goes each round.
    fn rings(&mut self, pitch: f32, seconds: f32, lost: f32) {
        self.keep = 10_f32.powf(-3. / (seconds * pitch));
        self.lost = lost;
    }
    fn late_for(&self, pitch: f32, rate: f32) -> f32 {
        // The filter holds a wave back too, and so does the step from hearing to sending.
        let held = self.lost / (1. - self.lost);
        (rate / pitch - held - 1.).clamp(3., 4090.)
    }
    #[inline]
    fn turn(&mut self, driven: f32) -> f32 {
        self.late += self.step;
        let whole = self.late as usize;
        let d = self.late - whole as f32;
        let ago = |ago: usize| self.line[self.at.wrapping_sub(ago) & 4095];
        let (a, b, c, e) = (ago(whole - 1), ago(whole), ago(whole + 1), ago(whole + 2));
        let (p, m, n) = (d + 1., d - 1., d - 2.);
        let x = -d * m * n / 6. * a + p * m * n / 2. * b - p * d * n / 2. * c + p * d * m / 6. * e;
        self.dull = (1. - self.lost) * x + self.lost * self.dull;
        let y = self.keep * self.dull + driven;
        self.at = (self.at + 1) & 4095;
        self.line[self.at] = y;
        y
    }
}

/// What a fingertip does to a string as it slips off: a pull that comes back from the other end.
struct Let {
    from: usize,
    shape: Vec<f32>,
    planes: [f32; 2],
}
fn let_go(
    pitch: f32,
    place: f32,
    (hard, keen): (f32, f32),
    rate: f32,
    random: &mut Random,
) -> Vec<f32> {
    let period = rate / pitch;
    let count = period as usize;
    let mut shape: Vec<f32> = (0..count + (0.006 * rate) as usize)
        .map(|i| {
            let along = i as f32 / period;
            if along < place {
                1. - place
            } else if along < 1. {
                -place
            } else {
                0.
            }
        })
        .collect();
    // Flesh is soft, and softer on a soft stroke.
    let open = opening((600. + 2500. * keen) * random.range(0.65, 1.45), rate);
    let (mut a, mut b) = (0., 0.);
    for x in &mut shape {
        a += open * (*x - a);
        b += open * (a - b);
        *x = b * hard.powf(0.8);
    }
    shape
}

/// The box. Its lowest modes are the air in it and the top; above, they crowd.
struct Wood {
    turn: Vec<[f32; 2]>,
    gain: Vec<[f32; 2]>,
    state: Vec<[f32; 2]>,
    edge: f32,
    open: f32,
    /// What the whole top moves as one, whatever the pitch.
    broad: Band,
}
impl Wood {
    fn new(rate: f32) -> Self {
        const LOW: [(f32, f32, f32); 9] = [
            (121., 7., 0.42),
            (214., 9., 0.52),
            (262., 11., 0.34),
            (331., 12., 0.36),
            (412., 13., 0.42),
            (498., 14., 0.40),
            (587., 14., 0.44),
            (668., 15., 0.40),
            (790., 16., 0.42),
        ];
        let mut random = Random::new(1927);
        let mut modes = LOW.to_vec();
        let mut pitch = 790.;
        while pitch < 7200. {
            pitch *= random.range(1.045, 1.12);
            // A narrow box speaks through its nose.
            let nose = (-(pitch / 1350.).ln().powi(2) / 0.35).exp();
            let level = (0.26 + 0.50 * nose) * (900. / pitch).powf(0.35);
            modes.push((
                pitch,
                random.range(15., 30.),
                level * random.range(0.5, 1.4),
            ));
        }
        let mut wood = Self {
            turn: vec![],
            gain: vec![],
            state: vec![[0.; 2]; modes.len()],
            edge: 0.,
            open: opening(2800., rate),
            broad: Band::default(),
        };
        wood.broad.tune(620., 0.5, rate);
        for (i, (pitch, sharp, loud)) in modes.into_iter().enumerate() {
            let shrink = (-PI * pitch / (sharp * rate)).exp();
            let (sin, cos) = (TAU * pitch / rate).sin_cos();
            wood.turn.push([shrink * cos, shrink * sin]);
            let phase = if i < 2 { 0. } else { random.range(-PI, PI) };
            let gain = 2. * (1. - shrink) * loud;
            wood.gain.push([gain * phase.cos(), gain * phase.sin()]);
        }
        wood
    }
    #[inline]
    fn sound(&mut self, pull: f32) -> f32 {
        let mut sum = 0.;
        for ((state, turn), gain) in self.state.iter_mut().zip(&self.turn).zip(&self.gain) {
            let x = turn[0] * state[0] - turn[1] * state[1] + pull;
            let y = turn[1] * state[0] + turn[0] * state[1];
            *state = [x, y];
            sum += gain[0] * x + gain[1] * y;
        }
        self.edge += self.open * (pull - self.edge);
        sum + 0.10 * self.edge + 0.42 * self.broad.pass(pull).1
    }
}

/// Where the glass is, in semitones.
pub fn glass(part: &Part, t: f32) -> f32 {
    let mut place = part.starts;
    for go in part.moves.iter().take_while(|go| go.at <= t) {
        let along = ((t - go.at) / go.over.max(0.02)).clamp(0., 1.);
        // Off gently, and the last of the way is felt for.
        let eased = 1. - (1. - ease(along)).powf(1.35);
        place += (go.to - place) * eased;
    }
    place
}

const BLOCK: usize = 32;
/// Seconds the string is stopped for before a pluck somewhere else.
const STOPS: f32 = 0.10;

/// Gives what each ear hears, the yard with it.
pub async fn play(part: &Part, aside: f32, rate: f32) -> Vec<[f32; 2]> {
    let count = (part.lasting * rate) as usize;
    let mut random = Random::new(part.seed);
    let (mut grit, mut wrist) = (random.fork(), random.fork());
    let grain = (rate / 48000.).sqrt();
    let mut heard = Vec::with_capacity(count);
    let mut lead = [Round::new(), Round::new()];
    let mut open: Vec<[Round; 2]> = part
        .tuning
        .iter()
        .map(|&note| {
            let pitch = hertz(note + 0.03 * random.noise());
            let seconds = 15. * (110. / pitch).powf(0.35);
            [(0.99996, 1.), (1.00007, 0.45)].map(|(off, share)| {
                let mut round = Round::new();
                round.rings(pitch, seconds * share, (0.24 + 20. / pitch).min(0.5));
                round.late = round.late_for(pitch * off, rate);
                round
            })
        })
        .collect();
    let mut lets: Vec<(Option<usize>, Let)> = vec![];
    let mut wood = Wood::new(rate);
    let mut room = Room::new(0.30, 1.5, rate);
    let (mut whisper, mut rough) = (Band::default(), Band::default());
    rough.tune(2600., 0.6, rate);
    let (mut next, mut thumb) = (0, 0);
    let (mut place, mut level) = (glass(part, 0.), 0_f32);
    let (mut damps, mut stops) = (0_f32, 0_f32);
    let (pace, mut drift) = (random.range(4.3, 5.4), 0.);
    let mut rocks = random.share();
    let mut depth = 0.;
    let drag = random.range(0.8, 1.2);
    let [left, right] = crate::synth::ears(aside);

    for block in 0..count.div_ceil(BLOCK) {
        let now = block * BLOCK;
        let t = now as f32 / rate;
        if block % 32 == 0 {
            rest().await;
        }
        // The hand that plucks rests on the string for a moment before it does.
        let soon = part.plucks.get(next).map_or(9., |pluck| pluck.at - t);
        let rests = if (0. ..0.045).contains(&soon) { 1. } else { 0. };
        damps += (rests - damps) * if rests > damps { 0.10 } else { 0.5 };
        // Before a leap it stops the string, or what still rings would be heard to leap as well.
        let leaps = (0. ..STOPS).contains(&soon)
            && (glass(part, t + soon) - glass(part, t + soon - STOPS)).abs() > 1.5;
        stops += (leaps as u8 as f32 - stops) * if leaps { 0.06 } else { 0.5 };
        while part.plucks.get(next).is_some_and(|pluck| pluck.at <= t) {
            let Pluck { hard, keen, .. } = part.plucks[next];
            let pitch = hertz(glass(part, t));
            let place = random.range(0.08, 0.33);
            let tilt = random.range(0.45, 0.95);
            lets.push((
                None,
                Let {
                    from: now,
                    shape: let_go(pitch, place, (hard, keen), rate, &mut random),
                    planes: [tilt.cos(), tilt.sin()],
                },
            ));
            next += 1;
        }
        while part.thumbs.get(thumb).is_some_and(|low| low.at <= t) {
            let Thumb { string, hard, .. } = part.thumbs[thumb];
            let pitch = hertz(part.tuning[string]);
            lets.push((
                Some(string),
                Let {
                    from: now,
                    shape: let_go(
                        pitch,
                        random.range(0.13, 0.2),
                        (0.75 * hard, 0.75 * hard),
                        rate,
                        &mut random,
                    ),
                    planes: [0.85, 0.5],
                },
            ));
            thumb += 1;
        }

        let to = glass(part, t + BLOCK as f32 / rate);
        let speed = (to - place).abs() * rate / BLOCK as f32;
        place = to;
        let wanted = part
            .shakes
            .iter()
            .find(|shake| (shake.at..shake.until).contains(&t))
            .map_or(0., |shake| {
                let grown = ease((t - shake.at) / 0.7);
                shake.cents * grown * (1. - 0.7 * ease((t - shake.at - 0.9) / 2.2))
            });
        depth += 0.02 * (wanted - depth);
        // A wrist does not keep time.
        drift += 0.012 * (3. * wrist.noise() - drift);
        let rocking = pace * (1. + 0.9 * drift).clamp(0.6, 1.5);
        rocks = (rocks + rocking * BLOCK as f32 / rate).fract();
        // No hand holds a glass quite still.
        let still = 3.5 * ((2.3 * t + part.seed as f32 % 7.).sin() + (4.1 * t).sin());
        let note = place + (depth * (TAU * rocks).sin() + still) / 100.;
        let pitch = hertz(note);
        // Glass is hard, but a moving one rubs the highs away.
        let lost = (0.045 + 14. / pitch + 0.006 * speed.min(14.)).min(0.5);
        for (round, (off, seconds)) in lead.iter_mut().zip([(0.9998, 30.), (1.0004, 14.)]) {
            round.rings(
                pitch,
                seconds * (330. / pitch).powf(0.3) / (1. + 9. * damps + 150. * stops),
                lost,
            );
            let late = round.late_for(pitch * off, rate);
            round.step = (late - round.late) / BLOCK as f32;
        }
        let rocked = depth * rocking * 0.06;
        // Even at rest it is glass on wire.
        let rubs = (drag * ((speed + rocked) / 30.).min(1.).powf(0.9)).max(0.035);
        let lets_up = if part.lets_up.is_empty() {
            1.
        } else {
            eased(&part.lets_up, t)
        };
        whisper.tune(1500. + 60. * (speed * 2.).min(40.), 0.9, rate);

        let mut driven = [[0_f32; BLOCK]; 2];
        let mut low = [[[0_f32; BLOCK]; 2]; STRINGS];
        lets.retain(|(string, slips)| {
            let into = match string {
                None => &mut driven,
                Some(string) => &mut low[*string],
            };
            for plane in 0..2 {
                for (i, into) in into[plane].iter_mut().enumerate() {
                    if let Some(x) = slips.shape.get(now + i - slips.from) {
                        *into += slips.planes[plane] * x;
                    }
                }
            }
            slips.from + slips.shape.len() > now + BLOCK
        });
        for i in 0..BLOCK {
            let noise = grain * grit.noise();
            let (_, hush) = whisper.pass(noise);
            let (_, rasp) = rough.pass(noise * grit.share());
            // It can only be heard to rub a string that is still sounding.
            let rubbed = rubs * (0.15 * hush + 0.09 * rasp) * (level * 2.5).min(1.);
            let (a, b) = (
                lead[0].turn(driven[0][i] + 0.20 * rubbed),
                lead[1].turn(driven[1][i]),
            );
            let mut pull = a + 0.8 * b;
            level += 0.0008 * (pull.abs() - level);
            let shared = 0.0022 * pull;
            let mut hum = 0.;
            for (string, rounds) in open.iter_mut().enumerate() {
                for (plane, round) in rounds.iter_mut().enumerate() {
                    hum += round.turn(low[string][plane][i] + shared);
                }
            }
            pull += 0.9 * hum;
            let x = lets_up * (wood.sound(pull) + 0.55 * rubbed);
            let back = room.back(x);
            heard.push([x * left + back[0], x * right + back[1]]);
        }
    }
    heard.truncate(count);
    // Nothing is cut off.
    let end = 1.2 * rate;
    for (i, frame) in heard.iter_mut().enumerate() {
        if i % 4096 == 0 {
            rest().await;
        }
        let quiet = ((count - 1 - i) as f32 / end).min(1.).powi(2);
        *frame = frame.map(|x| quiet * rounded(x, 1.5));
    }
    heard
}
