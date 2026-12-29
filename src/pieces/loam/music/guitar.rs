//! A steel-string guitar: six strings that share a bridge, the wooden box it stands on, the room
//! about it, and what fingers do to them.
use super::room::Room;
use crate::rest::rest;
use crate::synth::Random;
use std::f32::consts::{PI, TAU};

/// What the hands do to one string, and when.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Act {
    pub at: f32,
    /// From the lowest.
    pub string: usize,
    pub deed: Deed,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Deed {
    /// A finger of the left hand comes down, or the string is left open at 0.
    Stop {
        fret: f32,
    },
    /// The right hand lets go of the string.
    Pluck(Pluck),
    /// Comes down hard enough to sound the string.
    Hammer {
        fret: f32,
        hard: f32,
    },
    /// Leaves it with a tug, so that it sounds at a lower fret.
    Pull {
        fret: f32,
        hard: f32,
    },
    /// The finger stays down and travels over the frets.
    /// Or a glass does, which no fret stops.
    Glide {
        fret: f32,
        over: f32,
        squeak: f32,
        glass: bool,
    },
    Shake {
        cents: f32,
        pace: f32,
        after: f32,
    },
    /// A finger rests on it until it is still, and may be heard to come down.
    Lift {
        over: f32,
        loud: f32,
    },
    /// A finger travels along a string that is not sounded.
    Rub {
        from: f32,
        to: f32,
        over: f32,
        loud: f32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pluck {
    pub hard: f32,
    /// How far from the bridge, as a share of the open string.
    pub place: f32,
    /// From the nail at 0 to the soft of the finger at 1.
    pub flesh: f32,
    /// Over 1, only every so manieth partial sounds: a harmonic.
    pub node: u32,
    /// How much of the note a finger left lying on the string swallows.
    pub choked: f32,
}

/// The open string: its pitch in MIDI numbers with cents, seconds until it has died away by 60 dB
/// at its own pitch and at 3 kHz, its stiffness, and metres between two windings, if it is wound.
struct Make {
    lasting: [f32; 2],
    stiff: f32,
    windings: f32,
}
const fn make(lasting: [f32; 2], stiff: f32, windings: f32) -> Make {
    Make {
        lasting,
        stiff,
        windings,
    }
}
const MAKES: [Make; 6] = [
    make([7.5, 4.4], 1.1e-4, 0.50e-3),
    make([7.5, 4.2], 8.0e-5, 0.42e-3),
    make([7.0, 4.0], 5.5e-5, 0.34e-3),
    make([6.0, 3.6], 4.5e-5, 0.26e-3),
    make([4.4, 2.6], 6.0e-5, 0.),
    make([3.6, 2.1], 2.0e-5, 0.),
];
const SCALE: f32 = 0.645;
const BLOCK: usize = 32;
/// Below the lowest pitch a string is tuned to.
const LOWEST: f32 = 40.;
const PASSES: usize = 3;
/// How far apart the two planes of a string are tuned, at most. Much more, and their partials beat
/// in step, which is heard as a whine that falls.
const ASKEW: f32 = 1.5e-4;

/// One plane in which a string swings, as a wave that goes round.
struct Wave {
    line: Vec<f32>,
    at: usize,
    delay: f32,
    /// Where the delay is bound.
    towards: f32,
    step: f32,
    gain: f32,
    lost: f32,
    open: f32,
    dull: f32,
    bend: f32,
    held: [f32; PASSES],
    /// How far round, and how much, a little of the wave turns back early. Some partials then
    /// tire sooner than their neighbours.
    eddy: (f32, f32),
    /// How far it swings before it meets a fret.
    clear: f32,
    /// The slow part of its swing, which a finger on it takes least of.
    slow: f32,
}

/// Pitch over which a string's losses level off.
const LEVELS: f32 = 4200.;

/// What a string keeps of a turn, and how late it is, when so much of the highs is lost.
fn dulling(lost: f32, open: f32, turn: f32) -> (f32, f32) {
    let keep = 1. - open;
    let (sin, cos) = turn.sin_cos();
    let below = 1. + keep * keep - 2. * keep * cos;
    let re = 1. - lost + lost * open * (1. - keep * cos) / below;
    let im = lost * open * keep * sin / below;
    (re.hypot(im), im.atan2(re) / turn)
}
fn phase_of_bend(bend: f32, turn: f32) -> f32 {
    1. - 2. * (bend * turn.sin()).atan2(1. + bend * turn.cos()) / turn
}

impl Wave {
    fn new(rate: f32) -> Self {
        Self {
            line: vec![0.; ((rate / LOWEST) as usize).next_power_of_two()],
            at: 0,
            delay: 400.,
            towards: 400.,
            step: 0.,
            gain: 0.99,
            lost: 0.1,
            open: 0.1,
            dull: 0.,
            bend: 0.,
            held: [0.; PASSES],
            eddy: (0.3, 0.),
            clear: f32::MAX,
            slow: 0.,
        }
    }

    /// Sets how it dies away and how stiff it is at a pitch.
    fn string(&mut self, pitch: f32, lasting: [f32; 2], stiff: f32, rate: f32) {
        const HIGH: f32 = 3000.;
        let (low, high) = (TAU * pitch / rate, TAU * HIGH / rate);
        let after = |seconds: f32| 10_f32.powf(-3. / (seconds * pitch));
        let wanted = after(lasting[1]) / after(lasting[0]);
        self.open = 1. - (-TAU * LEVELS / rate).exp();
        let ratio = |lost: f32| dulling(lost, self.open, high).0 / dulling(lost, self.open, low).0;
        let (mut least, mut most) = (0_f32, 0.9_f32);
        for _ in 0..24 {
            let lost = 0.5 * (least + most);
            if ratio(lost) > wanted {
                least = lost;
            } else {
                most = lost;
            }
        }
        self.lost = least;
        self.gain = after(lasting[0]) / dulling(least, self.open, low).0;
        // What turns back is taken from the rest, so that no partial grows.
        let tires = 1. - after(lasting[0]);
        self.eddy.1 = 0.75 * tires;
        self.gain -= self.eddy.1;

        // Upper partials of a stiff string run ahead.
        let partial = (2500. / pitch).clamp(4., 24.).floor();
        let period = rate / pitch;
        let ahead = period * (1. - ((1. + stiff) / (1. + stiff * partial * partial)).sqrt());
        let (mut least, mut most) = (-0.92_f32, 0_f32);
        for _ in 0..24 {
            let bend = 0.5 * (least + most);
            let gap = phase_of_bend(bend, low) - phase_of_bend(bend, low * partial);
            if PASSES as f32 * gap > ahead {
                least = bend;
            } else {
                most = bend;
            }
        }
        self.bend = most;
    }

    fn delay_for(&self, pitch: f32, rate: f32) -> f32 {
        let turn = TAU * pitch / rate;
        // One sample goes by between sending and hearing it back.
        let spent = 1.
            + dulling(self.lost, self.open, turn).1
            + PASSES as f32 * phase_of_bend(self.bend, turn);
        (rate / pitch - spent).clamp(4., self.line.len() as f32 - 8.)
    }

    /// What comes back to the bridge.
    #[inline(always)]
    fn back(&mut self, delay: f32) -> f32 {
        let whole = delay as usize;
        let d = delay - whole as f32;
        let read = |ago: usize| self.line[(self.at.wrapping_sub(ago)) & (self.line.len() - 1)];
        // Four points and the cubic through them.
        let [a, b, c, e] = [
            read(whole - 1),
            read(whole),
            read(whole + 1),
            read(whole + 2),
        ];
        let (p, m, n) = (d + 1., d - 1., d - 2.);
        let x = -d * m * n / 6. * a + p * m * n / 2. * b - p * d * n / 2. * c + p * d * m / 6. * e;
        self.dull += self.open * (x - self.dull);
        let early = read((delay * self.eddy.0) as usize + 1);
        let mut x = self.gain * (x - self.lost * (x - self.dull)) + self.eddy.1 * early;
        for held in &mut self.held {
            let y = self.bend * x + *held;
            *held = x - self.bend * y;
            x = y;
        }
        x
    }
    #[inline(always)]
    fn send(&mut self, x: f32) {
        let x = if x > self.clear {
            self.clear + 0.25 * (x - self.clear)
        } else {
            x
        };
        self.at = (self.at + 1) & (self.line.len() - 1);
        self.line[self.at] = x;
    }
}

/// Something that drives a string or the box from a moment on.
struct Drive {
    from: usize,
    shape: Vec<f32>,
    /// Into each plane, and straight into the box.
    into: [f32; 3],
}

struct Travel {
    from: f32,
    to: f32,
    begun: usize,
    lasting: usize,
    frets: bool,
}

struct Strand {
    open: f32,
    waves: [Wave; 2],
    fret: f32,
    travel: Option<Travel>,
    shake: (f32, f32, usize),
    /// How much a finger takes from each pass, and how much it is about to.
    grip: f32,
    gripping: f32,
    gripped_by: f32,
    sharp: f32,
    /// How far off the finger that stops it bends it, as a share.
    pressed: f32,
    askew: f32,
    drives: Vec<Drive>,
    waiting: Vec<(usize, Pluck)>,
}

/// The wooden box: each mode of it swings on by itself, and is heard its own way in each ear.
struct Body {
    turn: Vec<[f32; 2]>,
    ears: Vec<[f32; 4]>,
    state: [Vec<f32>; 2],
    yields: [f32; YIELDS.len()],
    edge: [f32; 2],
}
/// What the lowest modes take from a wave that meets the bridge at their own pitch.
const YIELDS: [f32; 8] = [0.009, 0.019, 0.016, 0.009, 0.011, 0.012, 0.009, 0.009];
/// How loud the box is struck, and how loud the finger is, beside the string.
const THUMP: f32 = 0.6;
const CLICK: f32 = 0.07;
const TOUCH: f32 = 0.2;

impl Body {
    fn new(rate: f32) -> Self {
        // The air in the box, then the top and the back.
        const LOW: [(f32, f32, f32); 11] = [
            (102., 13., 0.52),
            (187., 18., 0.92),
            (221., 26., 0.70),
            (276., 26., 0.34),
            (331., 30., 0.42),
            (389., 30., 0.40),
            (436., 32., 0.18),
            (489., 32., 0.17),
            (548., 34., 0.20),
            (601., 34., 0.13),
            (659., 36., 0.16),
        ];
        let mut random = Random::new(1931);
        let mut modes: Vec<(f32, f32, f32)> = LOW.to_vec();
        let mut pitch = 659.;
        while pitch < 9000. {
            pitch += (30. + 0.030 * pitch) * random.range(0.5, 1.5);
            let level = 0.11
                * (pitch / 700.).min(4.).powf(0.55)
                * (1. + (pitch / 9000.).powi(4)).powf(-0.5);
            modes.push((
                pitch,
                random.range(26., 44.) * (1. + pitch / 9000.),
                level * random.range(0.35, 1.45),
            ));
        }
        let (mut turn, mut ears) = (vec![], vec![]);
        let mut yields = YIELDS;
        for (i, (pitch, sharpness, level)) in modes.into_iter().enumerate() {
            let shrink = (-PI * pitch / (sharpness * rate)).exp();
            let (sin, cos) = (TAU * pitch / rate).sin_cos();
            turn.push([shrink * cos, shrink * sin]);
            if let Some(yields) = yields.get_mut(i) {
                *yields *= 1. - shrink;
            }
            let gain = 2. * (1. - shrink) * level;
            let mut heard = [0.; 4];
            // A long wave reaches both ears alike.
            let apart = (pitch / 900.).min(1.) * PI;
            let phase = if i < 2 { 0. } else { random.range(-PI, PI) };
            for ear in 0..2 {
                let own = phase + random.range(-0.5, 0.5) * apart;
                let level = gain * random.range(1. - 0.5 * apart / PI, 1. + 0.5 * apart / PI);
                heard[2 * ear] = level * own.cos();
                heard[2 * ear + 1] = level * own.sin();
            }
            ears.push(heard);
        }
        let zero = vec![0.; turn.len()];
        Self {
            turn,
            ears,
            state: [zero.clone(), zero],
            yields,
            edge: [0.; 2],
        }
    }

    /// Takes the pull on the bridge. Gives what each ear hears, and how the bridge gives way.
    #[inline(always)]
    fn sound(&mut self, pull: f32, struck: f32) -> ([f32; 2], f32) {
        let (mut left, mut right) = (0., 0.);
        let [re, im] = &mut self.state;
        for (((re, im), turn), ears) in re.iter_mut().zip(im).zip(&self.turn).zip(&self.ears) {
            let x = turn[0] * *re - turn[1] * *im + pull + struck;
            let y = turn[1] * *re + turn[0] * *im;
            (*re, *im) = (x, y);
            left += ears[0] * x + ears[1] * y;
            right += ears[2] * x + ears[3] * y;
        }
        // The top itself throws off some of the edge.
        let rise = pull - self.edge[0];
        self.edge[0] = pull;
        self.edge[1] += 0.5 * (rise - self.edge[1]);
        let edge = 0.33 * self.edge[1];
        (
            [left + edge, right + 0.8 * edge],
            self.state[0]
                .iter()
                .zip(&self.yields)
                .map(|(re, yields)| re * yields)
                .sum(),
        )
    }
}

/// How the instrument is strung and held, and where.
pub struct Setup {
    /// MIDI numbers of the open strings, from the lowest, with the capo on.
    pub tuning: [f32; 6],
    pub capo: f32,
    /// Seconds the room rings, and how much of it is heard.
    pub room: (f32, f32),
    /// From old and dull at 0 to new at 1.
    pub bright: f32,
    pub seed: u32,
}

/// Plays what the hands do. Gives sound for each ear, `lasting` seconds of it.
pub async fn play(setup: &Setup, acts: &[Act], lasting: f32, rate: f32) -> Vec<[f32; 2]> {
    let mut random = Random::new(setup.seed);
    let mut strands: Vec<Strand> = setup
        .tuning
        .iter()
        .map(|note| Strand {
            // Nobody tunes better than this.
            open: 440. * ((note - 69. + 0.022 * random.noise()) / 12.).exp2(),
            waves: [Wave::new(rate), Wave::new(rate)],
            fret: 0.,
            travel: None,
            shake: (0., 5., 0),
            grip: 0.,
            gripping: 0.,
            gripped_by: 0.,
            sharp: 0.,
            pressed: 0.,
            askew: 0.,
            drives: vec![],
            waiting: vec![],
        })
        .collect();
    let mut body = Body::new(rate);
    let mut room = Room::new(setup.room.0, rate);
    let mut acts: Vec<Act> = acts.to_vec();
    acts.sort_by(|a, b| a.at.total_cmp(&b.at));
    let mut next = 0;
    let count = (lasting * rate) as usize;
    let mut heard = Vec::with_capacity(count);
    let mut giving = 0.;
    let under = 1. - (-TAU * 260. / rate).exp();
    let settles = 1. - (-(BLOCK as f32) / (0.008 * rate)).exp();

    for (string, strand) in strands.iter_mut().enumerate() {
        settle(strand, string, setup, rate);
        for wave in &mut strand.waves {
            wave.delay = wave.towards;
        }
    }

    while heard.len() < count {
        let now = heard.len();
        if now % (BLOCK * 32) == 0 {
            rest().await;
        }
        while next < acts.len() && ((acts[next].at * rate) as usize) < now + BLOCK {
            let Act { string, deed, .. } = acts[next];
            act(
                &mut strands[string],
                string,
                deed,
                now,
                setup,
                rate,
                &mut random,
            );
            next += 1;
        }
        for (string, strand) in strands.iter_mut().enumerate() {
            follow(strand, string, now, setup, rate, &mut random);
        }

        let mut driven = [[[0_f32; BLOCK]; 2]; 6];
        let mut boxed = [0_f32; BLOCK];
        for (strand, driven) in strands.iter_mut().zip(&mut driven) {
            strand.drives.retain(|drive| {
                let first = drive.from.max(now) - now;
                for i in first..BLOCK {
                    if let Some(x) = drive.shape.get(now + i - drive.from) {
                        driven[0][i] += drive.into[0] * x;
                        driven[1][i] += drive.into[1] * x;
                        boxed[i] += drive.into[2] * x;
                    }
                }
                drive.from + drive.shape.len() > now + BLOCK
            });
            let spread = |from: f32, to: f32| (to - from) / BLOCK as f32;
            // Skin is soft and settles on a string, but leaves it at once.
            let aim = if strand.gripping > strand.grip {
                strand.grip + settles * (strand.gripping - strand.grip)
            } else {
                strand.gripping
            };
            strand.gripped_by = spread(strand.grip, aim);
            for wave in &mut strand.waves {
                wave.step = spread(wave.delay, wave.towards);
            }
        }
        for i in 0..BLOCK {
            let mut pull = 0.;
            for (strand, driven) in strands.iter_mut().zip(&driven) {
                strand.grip += strand.gripped_by;
                for (plane, wave) in strand.waves.iter_mut().enumerate() {
                    wave.delay += wave.step;
                    let mut x = wave.back(wave.delay);
                    wave.slow += under * (x - wave.slow);
                    x -= strand.grip * (x - 0.62 * wave.slow);
                    x += driven[plane][i];
                    // Up and down, the string works a bridge that gives way to all six.
                    let share = [1., 0.65][plane];
                    wave.send(x - share * giving);
                    pull += share * x;
                }
            }
            let near;
            (near, giving) = body.sound(pull, boxed[i]);
            let far = room.sound(near);
            heard.push([0, 1].map(|ear| near[ear] + setup.room.1 * far[ear]));
        }
        for strand in &mut strands {
            for wave in &mut strand.waves {
                wave.delay = wave.towards;
            }
        }
    }
    heard.truncate(count);
    heard
}

fn pitch(strand: &Strand, fret: f32) -> f32 {
    strand.open * (fret / 12.).exp2()
}

/// A finger stops a string at a fret, never quite as it did before.
fn press(strand: &mut Strand, fret: f32, random: &mut Random) {
    if fret != strand.fret {
        strand.pressed = if fret > 0. {
            random.range(-0.0006, 0.0032)
        } else {
            0.
        };
        for wave in &mut strand.waves {
            wave.eddy.0 = random.range(0.13, 0.43);
        }
    }
    strand.fret = fret;
}

/// Tunes a string to where it is stopped, with the losses it has there.
fn settle(strand: &mut Strand, string: usize, setup: &Setup, rate: f32) {
    let make = &MAKES[string];
    let above = strand.fret + setup.capo;
    // A fingertip on a fret swallows more than the nut does.
    let stopped = if strand.fret > 0. { 0.80 } else { 1. } * (-above / 20.).exp2();
    let stiff = make.stiff * (above / 6.).exp2();
    let tone = pitch(strand, strand.fret);
    let fresh = 0.55 + 0.9 * setup.bright;
    for (plane, wave) in strand.waves.iter_mut().enumerate() {
        // Up and down it works the bridge and tires. Along the top it rings on.
        let tires = [0.82, 1.15][plane];
        let lasting = [
            make.lasting[0] * stopped * tires,
            make.lasting[1] * stopped.sqrt() * fresh * (0.8 + 0.2 * tires),
        ];
        wave.string(tone, lasting, stiff, rate);
        wave.towards = wave.delay_for(tone * (1. + [-0.5, 0.5][plane] * strand.askew), rate);
    }
}

fn act(
    strand: &mut Strand,
    string: usize,
    deed: Deed,
    now: usize,
    setup: &Setup,
    rate: f32,
    random: &mut Random,
) {
    match deed {
        Deed::Stop { fret } => {
            strand.travel = None;
            strand.shake.0 = 0.;
            press(strand, fret, random);
            settle(strand, string, setup, rate);
        }
        Deed::Pluck(pluck) => {
            // The finger lies on the string for a moment first, which quiets it.
            let ahead = ((0.008 + 0.06 * random.share().powi(3)) * rate) as usize;
            strand.waiting.push((now + ahead, pluck));
            let count = (random.range(0.008, 0.016) * rate) as usize;
            let mut grit = random.fork();
            let mut dull = 0.;
            let mut last = 0.;
            let coarse = if MAKES[string].windings > 0. {
                0.35
            } else {
                0.55
            };
            let scrape = (0..count)
                .map(|i| {
                    dull += coarse * (grit.noise() - dull);
                    let x = dull - last;
                    last = dull;
                    x * (PI * i as f32 / count as f32).sin()
                })
                .collect();
            let loud = 0.024 * pluck.hard * random.share().powi(5);
            strand.drives.push(Drive {
                from: now + ahead - count,
                shape: scrape,
                into: [0.3 * loud, 0., 2. * loud],
            });
        }
        Deed::Hammer { fret, hard } => {
            strand.gripping = 0.;
            strand.travel = None;
            press(strand, fret, random);
            settle(strand, string, setup, rate);
            let width = rate * random.range(0.0011, 0.0018);
            let shape = blow(rate / pitch(strand, fret), width);
            strand.drives.push(Drive {
                from: now,
                shape,
                into: [0.55 * hard, 0.12 * hard, 0.10 * hard],
            });
        }
        Deed::Pull { fret, hard } => {
            strand.gripping = 0.;
            let share = ((fret - strand.fret) / 12.).exp2();
            strand.travel = None;
            press(strand, fret, random);
            settle(strand, string, setup, rate);
            let shape = tug(rate / pitch(strand, fret), 1. - share, 2100. / rate, 1);
            strand.drives.push(Drive {
                from: now,
                shape,
                into: [0.5 * hard, 0.5 * hard, 0.],
            });
        }
        Deed::Glide {
            fret,
            over,
            squeak,
            glass,
        } => {
            strand.gripping = 0.;
            strand.shake.0 = 0.;
            let lasting = (over * rate) as usize;
            strand.travel = Some(Travel {
                from: strand.fret,
                to: fret,
                begun: now,
                lasting,
                frets: !glass,
            });
            let shape = rub(strand.fret, fret, over, string, setup, rate, random);
            strand.drives.push(Drive {
                from: now,
                shape,
                into: [0.10 * squeak, 0.05 * squeak, squeak],
            });
        }
        Deed::Shake { cents, pace, after } => {
            strand.shake = (cents, pace, now + (after * rate) as usize);
        }
        Deed::Lift { over, loud } => {
            // Skin on a string that still swings: a dull touch with no edge to it.
            let mut grit = random.fork();
            let count = (random.range(0.03, 0.06) * rate) as usize;
            let soft = 1. - (-TAU * random.range(180., 420.) / rate).exp();
            let mut dull = [0.; 3];
            let shape = (0..count)
                .map(|i| {
                    let mut x = grit.noise() * (soft / 0.05).recip().sqrt();
                    for dull in &mut dull {
                        *dull += soft * (x - *dull);
                        x = *dull;
                    }
                    x * (PI * i as f32 / count as f32).sin().powi(2)
                })
                .collect();
            strand.drives.push(Drive {
                from: now,
                shape,
                into: [0.02 * loud, 0., TOUCH * loud],
            });
            let passes = over * pitch(strand, strand.fret);
            strand.gripping = 1. - (-5. / passes.max(1.)).exp();
        }
        Deed::Rub {
            from,
            to,
            over,
            loud,
        } => {
            let shape = rub(from, to, over, string, setup, rate, random);
            strand.drives.push(Drive {
                from: now,
                shape,
                into: [0.12 * loud, 0.05 * loud, loud],
            });
        }
    }
}

/// Carries on what takes a string longer than a moment.
fn follow(
    strand: &mut Strand,
    string: usize,
    now: usize,
    setup: &Setup,
    rate: f32,
    random: &mut Random,
) {
    for (_, pluck) in &strand.waiting {
        strand.gripping = strand.gripping.max(0.03 + 0.07 * pluck.flesh);
    }
    while let Some(i) = strand
        .waiting
        .iter()
        .position(|(when, _)| *when < now + BLOCK)
    {
        let (when, pluck) = strand.waiting.swap_remove(i);
        // A finger tires a string by the second, however often the wave goes by.
        let passes = pitch(strand, strand.fret) / 110.;
        strand.gripping = 0.35 * pluck.choked * pluck.choked / passes.max(1.);
        strand.askew = random.range(-ASKEW, ASKEW);
        strand.sharp = 0.0035 * pluck.hard * pluck.hard;
        let sounding = pitch(strand, strand.fret);
        // From the bridge as a share of what of the string is free to swing.
        let place = (pluck.place * ((strand.fret + setup.capo) / 12.).exp2()).min(0.5);
        let open = (2500. + 6000. * (1. - pluck.flesh).powi(2) + 3200. * pluck.hard * pluck.hard)
            * random.range(0.85, 1.2)
            * (0.75 + 0.5 * setup.bright);
        let mut shape = tug(rate / sounding, place, open / rate, pluck.node);
        let loud = 0.60 * pluck.hard.powf(0.75);
        // Now and then it is pressed too lightly, and buzzes on the fret.
        let firm = random.share().powf(0.2);
        strand.waves[0].clear = loud * (0.2 + 1.5 * firm);
        for x in &mut shape {
            *x *= loud;
        }
        let tilt = random.range(0.35, 0.75) * (0.8 + 0.4 * pluck.flesh);
        strand.drives.push(Drive {
            from: when.max(now),
            shape: snap(&pluck, rate, random),
            into: [0., 0., loud],
        });
        strand.drives.push(Drive {
            from: when.max(now),
            shape,
            into: [tilt.cos(), tilt.sin(), 0.],
        });
    }

    let mut fret = strand.fret;
    if let Some(travel) = &strand.travel {
        let along = ((now - travel.begun) as f32 / travel.lasting as f32).min(1.);
        let eased = 0.5 - 0.5 * (PI * along).cos();
        let place = travel.from + (travel.to - travel.from) * eased;
        let aim = if !travel.frets {
            place
        } else if travel.to > travel.from {
            // The string is stopped by the fret before the finger.
            (place + 0.35).floor().max(travel.from.min(travel.to))
        } else {
            (place + 0.65).ceil().min(travel.from).max(travel.to)
        };
        let quick = if travel.frets { 0.16 } else { 0.5 };
        strand.fret += quick * (aim - strand.fret);
        fret = strand.fret;
        let still = along >= 1. && (travel.to - fret).abs() < 0.01;
        if still {
            strand.fret = travel.to;
            fret = travel.to;
            strand.travel = None;
            settle(strand, string, setup, rate);
        }
    }
    strand.sharp *= (-(BLOCK as f32) / (0.11 * rate)).exp();
    let mut off = strand.sharp + strand.pressed;
    let (cents, pace, from) = strand.shake;
    if cents > 0. && now > from {
        let t = (now - from) as f32 / rate;
        let deep = (t / 0.5).min(1.);
        off += cents / 1200. * std::f32::consts::LN_2 * deep * (0.5 - 0.5 * (TAU * pace * t).cos());
    }
    let tone = pitch(strand, fret) * (1. + off);
    for (plane, wave) in strand.waves.iter_mut().enumerate() {
        wave.towards = wave.delay_for(tone * (1. + [-0.5, 0.5][plane] * strand.askew), rate);
    }
}

/// What the box and the air get of a string let go: a thump, and the click of skin and nail.
fn snap(pluck: &Pluck, rate: f32, random: &mut Random) -> Vec<f32> {
    let count = (0.045 * rate) as usize;
    let thump = random.range(0.0016, 0.0026) * rate;
    let clean = 1. - 0.7 * pluck.choked;
    let deep = THUMP * random.range(0.1, 1.5) * (1.45 - pluck.flesh) * clean;
    let click = CLICK * random.range(0.4, 1.7) * (1.3 - 0.6 * pluck.flesh) * clean;
    let quick = random.range(0.0035, 0.0075) * rate;
    let mut grit = random.fork();
    let mut soft = 0.;
    (0..count)
        .map(|i| {
            let i = i as f32;
            let left = 1. - i / count as f32;
            let push = if i < 2. * thump {
                (PI * i / thump).sin()
            } else {
                0.
            };
            soft += 0.75 * (grit.noise() - soft);
            deep * push + click * soft * left * (-i / quick).exp()
        })
        .collect()
}

/// The pull of a plucked string on the bridge over one round of the wave.
fn tug(period: f32, place: f32, open: f32, node: u32) -> Vec<f32> {
    let extra = (4. / open).min(period) as usize;
    let count = period as usize;
    let mut raw = vec![0.; count + extra];
    let each = period / node as f32;
    let place = (place * node as f32).min(0.5);
    for part in 0..node {
        let begin = part as f32 * each;
        for (i, x) in raw.iter_mut().take(count).enumerate() {
            let along = (i as f32 - begin) / each;
            if (0. ..1.).contains(&along) {
                *x = if along < place { 1. - place } else { -place };
            }
        }
    }
    // The finger is soft and takes time to let go.
    let share = 1. - (-TAU * open).exp();
    let (mut a, mut b) = (0., 0.);
    for x in &mut raw {
        a += share * (*x - a);
        b += (1.5 * share).min(1.) * (a - b);
        *x = b;
    }
    raw
}

/// A finger comes down on a string.
fn blow(period: f32, width: f32) -> Vec<f32> {
    let count = period.max(2. * width) as usize;
    let bump = |i: usize| {
        let along = i as f32 / width;
        if along < 1. {
            (PI * along).sin().powi(2)
        } else {
            0.
        }
    };
    let mean = (0..count).map(bump).sum::<f32>() / count as f32;
    (0..count).map(|i| bump(i) - mean).collect()
}

/// Skin over the windings of a string. It whistles as many times a second as it meets one.
fn rub(
    from: f32,
    to: f32,
    over: f32,
    string: usize,
    setup: &Setup,
    rate: f32,
    random: &mut Random,
) -> Vec<f32> {
    let along = |fret: f32| SCALE * (1. - (-(fret + setup.capo) / 12.).exp2());
    let way = (along(to) - along(from)).abs();
    let count = (over * rate) as usize;
    let windings = MAKES[string].windings;
    let wound = windings > 0.;
    let (mut round, mut wander, mut dull, mut under) = (random.share(), 0., 0., 0.);
    let mut grit = random.fork();
    let fastest = 1.6;
    // It is off with a jerk, or drags and then lets go. The windings are uneven, and grimy.
    let lean = random.range(0.5, 1.9);
    let clear = random.range(0.05, 0.5);
    let grime = random.range(0.004, 0.02);
    (0..count)
        .map(|i| {
            let t = i as f32 / count as f32;
            let speed = (PI * t.powf(lean)).sin().powi(2);
            let noise = grit.noise();
            wander += grime * (noise - wander);
            let pace = way / over * 2. * speed * (1. + 5. * wander).max(0.);
            let loud = (pace / fastest).min(1.).powf(0.8);
            dull += 0.45 * (noise - dull);
            under += 0.06 * (dull - under);
            let hiss = dull - under;
            if wound {
                round = (round + pace / windings / rate).fract();
                let turn = TAU * round;
                let whistle = turn.sin() + 0.45 * (2. * turn + 1.).sin() + 0.2 * (3. * turn).sin();
                loud * (clear * whistle * (0.2 + 3. * hiss.abs()) + 1.1 * hiss)
            } else {
                0.35 * loud * hiss
            }
        })
        .collect()
}
