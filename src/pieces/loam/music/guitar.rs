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
    /// A hand, or a sleeve, meets the wood.
    Stir {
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

/// The open string: seconds until it has died away by 60 dB at its own pitch and at 3 kHz, before
/// its two planes share them out, its stiffness, metres between two windings, if it is wound, and its weight beside the
/// lowest. A light one feels less of the bridge at each turn, and turns more often.
struct Make {
    lasting: [f32; 2],
    stiff: f32,
    windings: f32,
    weight: f32,
}
const fn make(lasting: [f32; 2], stiff: f32, windings: f32, weight: f32) -> Make {
    Make {
        lasting,
        stiff,
        windings,
        weight,
    }
}
const MAKES: [Make; 6] = [
    make([9.5, 1.8], 1.1e-4, 0.50e-3, 1.),
    make([9.5, 1.8], 8.0e-5, 0.42e-3, 0.84),
    make([9.0, 1.9], 5.5e-5, 0.34e-3, 0.70),
    make([8.0, 1.9], 4.5e-5, 0.26e-3, 0.52),
    make([7.5, 2.4], 6.0e-5, 0., 0.32),
    make([6.8, 2.2], 2.0e-5, 0., 0.22),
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
    /// How far it swings before it meets a fret, or a finger that half holds it.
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
        self.open = opening(LEVELS, rate);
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
        self.eddy.1 = 0.6 * (1. - after(lasting[0]));
        // No partial may grow.
        self.gain = self.gain.min(0.99999 - self.eddy.1);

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

    #[inline(always)]
    fn ago(&self, ago: usize) -> f32 {
        self.line[self.at.wrapping_sub(ago) & (self.line.len() - 1)]
    }

    /// What comes back to the bridge.
    #[inline(always)]
    fn back(&mut self, delay: f32) -> f32 {
        let whole = delay as usize;
        let d = delay - whole as f32;
        // Four points and the cubic through them.
        let [a, b, c, e] = [
            self.ago(whole - 1),
            self.ago(whole),
            self.ago(whole + 1),
            self.ago(whole + 2),
        ];
        let (p, m, n) = (d + 1., d - 1., d - 2.);
        let x = -d * m * n / 6. * a + p * m * n / 2. * b - p * d * n / 2. * c + p * d * m / 6. * e;
        self.dull += self.open * (x - self.dull);
        let early = self.ago((delay * self.eddy.0) as usize + 1);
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
    rubs: f32,
}

struct Strand {
    open: f32,
    clear: f32,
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
    waiting: Vec<(usize, Pluck, Random)>,
}

/// The wooden box: each mode of it swings on by itself, and is heard its own way in each ear.
struct Body {
    turn: Vec<[f32; 2]>,
    ears: Vec<[f32; 4]>,
    state: [Vec<f32>; 2],
    yields: Vec<f32>,
    /// What the modes answer at the instant they are driven, which counts half.
    ahead: f32,
    edge: [f32; 2],
    /// How much of the edge a sample takes, and how much a sample is of one at 48 kHz.
    edged: [f32; 2],
}
/// What a mode above the lowest takes, at most, from a wave that meets the bridge at its pitch, so
/// that no two partials die away alike.
const YIELD: f32 = 0.045;
/// Above this the bridge stands still.
const STANDS: f32 = 4000.;
/// How loud the box is struck, and how loud the finger is, beside the string.
const THUMP: f32 = 0.7;
const CLICK: f32 = 0.03;
const TOUCH: f32 = 0.12;
const DRAG: f32 = 0.11;
/// What a slide takes from a string over each of its first two frets, as a power of e.
const RUBBED: f32 = 0.35;
/// How far a string swings, as often as not, before it meets a fret, and the notes it is made for:
/// slackened, it swings wider.
const BUZZ: f32 = 0.18;
const MADE_FOR: [f32; 6] = [40., 45., 50., 55., 59., 64.];
/// A string that swings wide is stretched twice a swing, and tugs at the box along its length.
const STRETCH: f32 = 0.5;

impl Body {
    fn new(rate: f32) -> Self {
        // The air in the box, then the top and the back: pitch, sharpness, level, and what each takes
        // from a wave that meets the bridge at its pitch.
        const LOW: [(f32, f32, f32, f32); 11] = [
            (102., 11., 0.29, 0.009),
            (187., 15., 0.52, 0.019),
            (221., 20., 0.48, 0.016),
            (276., 26., 0.34, 0.009),
            (349., 36., 0.42, 0.011),
            (389., 38., 0.52, 0.012),
            (436., 42., 0.34, 0.009),
            (489., 44., 0.32, 0.009),
            (548., 54., 0.36, 0.008),
            (601., 54., 0.24, 0.013),
            (659., 58., 0.28, 0.006),
        ];
        let mut random = Random::new(1931);
        let mut modes = LOW.to_vec();
        let mut pitch = 659.;
        while pitch < 9000. {
            pitch += (30. + 0.030 * pitch) * random.range(0.5, 1.5);
            let level = 0.14
                * (pitch / 700.).min(4.).powf(0.55)
                * (1. + (pitch / 9000.).powi(4)).powf(-0.5);
            modes.push((
                pitch,
                random.range(42., 70.) * (1. + pitch / 9000.),
                level * random.range(0.35, 1.45),
                if pitch < STANDS {
                    YIELD * random.share().powi(2)
                } else {
                    0.
                },
            ));
        }
        let (mut turn, mut ears) = (vec![], vec![]);
        let mut yields = vec![];
        for (i, (pitch, sharpness, level, takes)) in modes.into_iter().enumerate() {
            let shrink = (-PI * pitch / (sharpness * rate)).exp();
            let (sin, cos) = (TAU * pitch / rate).sin_cos();
            turn.push([shrink * cos, shrink * sin]);
            yields.push((1. - shrink) * takes);
            let gain = 2. * (1. - shrink) * level;
            let mut heard = [0.; 4];
            // A long wave reaches both ears alike.
            let apart = 0.45 * (pitch / 900.).min(1.) * PI;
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
            ahead: 0.5 * yields.iter().sum::<f32>(),
            yields,
            edge: [0.; 2],
            edged: [opening(5300., rate), rate / 48000.],
        }
    }

    /// Takes the pull on the bridge. Gives what each ear hears, and how the bridge gives way.
    #[inline(always)]
    fn sound(&mut self, pull: f32, struck: f32) -> ([f32; 2], f32) {
        let (mut left, mut right, mut giving) = (0., 0., self.ahead * (pull + struck));
        let [re, im] = &mut self.state;
        let modes = self.turn.iter().zip(&self.ears).zip(&self.yields);
        for ((re, im), ((turn, ears), yields)) in re.iter_mut().zip(im).zip(modes) {
            let x = turn[0] * *re - turn[1] * *im + pull + struck;
            let y = turn[1] * *re + turn[0] * *im;
            (*re, *im) = (x, y);
            left += ears[0] * x + ears[1] * y;
            right += ears[2] * x + ears[3] * y;
            // Where it will be when the strings feel it, a sample from now. Any later and the
            // bridge would drag on them, the more the longer a sample is.
            giving += yields * (turn[0] * x - turn[1] * y);
        }
        // The top itself throws off some of the edge.
        let rise = self.edged[1] * (pull - self.edge[0]);
        self.edge[0] = pull;
        self.edge[1] += self.edged[0] * (rise - self.edge[1]);
        let edge = 0.33 * self.edge[1];
        ([left + edge, right + 0.8 * edge], giving)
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
        .zip(MADE_FOR)
        .map(|(note, made_for)| Strand {
            // Nobody tunes better than this.
            open: 440. * ((note - 69. + 0.022 * random.noise()) / 12.).exp2(),
            clear: BUZZ * ((note - setup.capo - made_for) / 6.).exp2(),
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
    let mut taut = 0.;
    let under = opening(260., rate);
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
            // What one act draws, and when, depends on the device. The next is not to hear of it.
            let mut own = Random::new(setup.seed.wrapping_add(977 * next as u32 + 1));
            act(
                &mut strands[string],
                string,
                deed,
                now,
                setup,
                rate,
                &mut own,
            );
            next += 1;
        }
        for (string, strand) in strands.iter_mut().enumerate() {
            follow(strand, string, now, setup, rate);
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
            let rubs = strand.travel.as_ref().map_or(0., |travel| travel.rubs);
            let mut aim = strand.gripping.max(rubs);
            if aim > strand.grip {
                aim = strand.grip + settles * (aim - strand.grip);
            }
            strand.gripped_by = spread(strand.grip, aim);
            for wave in &mut strand.waves {
                wave.step = spread(wave.delay, wave.towards);
            }
        }
        for i in 0..BLOCK {
            let (mut pull, mut strain) = (0., 0.);
            for ((strand, driven), make) in strands.iter_mut().zip(&driven).zip(&MAKES) {
                strand.grip += strand.gripped_by;
                for (plane, wave) in strand.waves.iter_mut().enumerate() {
                    wave.delay += wave.step;
                    let mut x = wave.back(wave.delay);
                    wave.slow += under * (x - wave.slow);
                    x -= strand.grip * (x - 0.62 * wave.slow);
                    x += driven[plane][i];
                    // Up and down, the string works a bridge that gives way to all six.
                    let share = [1., 0.65][plane];
                    wave.send(x - share * make.weight * giving);
                    pull += share * x;
                    strain += make.weight * x * x;
                }
            }
            taut += under * (strain - taut);
            let near;
            (near, giving) = body.sound(pull, boxed[i] + STRETCH * (strain - taut));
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
    if (fret - strand.fret).abs() > 0.1 {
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
    strand.shake.0 = 0.;
}

/// Tunes a string to where it is stopped, with the losses it has there.
fn settle(strand: &mut Strand, string: usize, setup: &Setup, rate: f32) {
    let make = &MAKES[string];
    let above = strand.fret + setup.capo;
    // A fingertip on a fret swallows more than the nut does.
    let stopped = if strand.fret > 0. { 0.88 } else { 1. } * (-above / 24.).exp2();
    let stiff = make.stiff * (above / 6.).exp2();
    let tone = pitch(strand, strand.fret);
    let fresh = 0.55 + 0.9 * setup.bright;
    for (plane, wave) in strand.waves.iter_mut().enumerate() {
        // Up and down it works the bridge and tires. Along the top it rings on.
        let tires = [0.75, 1.3][plane];
        let lasting = [
            make.lasting[0] * stopped * tires,
            make.lasting[1] * stopped.sqrt() * fresh * (0.8 + 0.2 * tires),
        ];
        // Nor is it as stiff one way as the other, so that its partials do not beat in step.
        wave.string(tone, lasting, stiff * [1., 0.72][plane], rate);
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
            press(strand, fret, random);
            settle(strand, string, setup, rate);
        }
        Deed::Pluck(pluck) => {
            // The finger lies on the string for a moment first, which quiets it.
            let ahead = (0.012 + 0.06 * random.share().powi(3)) * rate;
            let count = (ahead * random.range(0.5, 1.)) as usize;
            let ahead = ahead as usize;
            strand.waiting.push((now + ahead, pluck, random.fork()));
            // Skin drags over it, more and more, until it slips.
            let mut grit = random.fork();
            let open = opening(random.range(1800., 5200.), rate);
            let under = opening(450., rate);
            let grows = random.range(0.8, 3.);
            let (mut dull, mut duller, mut last) = (0., 0., 0.);
            let scrape = (0..count)
                .map(|i| {
                    dull += open * (grain(rate) * grit.noise() - dull);
                    duller += open * (dull - duller);
                    let x = duller - last;
                    last += under * x;
                    x * (i as f32 / count as f32).powf(grows)
                })
                .collect();
            let loud = DRAG * pluck.hard * 10_f32.powf(random.range(-1.8, -0.5));
            strand.drives.push(Drive {
                from: now + ahead - count,
                shape: scrape,
                into: [0.3 * loud, 0., loud],
            });
        }
        Deed::Hammer { fret, hard } => {
            strand.gripping = 0.;
            strand.travel = None;
            press(strand, fret, random);
            settle(strand, string, setup, rate);
            strand.waves[0].clear = strand.clear;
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
            strand.waves[0].clear = strand.clear;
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
            strand.shake.0 = 0.;
            let lasting = (over * rate) as usize;
            let passes = over * pitch(strand, fret);
            let far = (fret - strand.fret).abs().min(2.);
            let rubs = 1. - (-RUBBED * far / passes.max(1.)).exp();
            strand.gripping = 0.;
            strand.travel = Some(Travel {
                from: strand.fret,
                to: fret,
                begun: now,
                lasting,
                frets: !glass,
                rubs,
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
            // Skin on a string that still swings.
            let shape = stir(random.range(0.02, 0.07), rate, random);
            strand.drives.push(Drive {
                from: now,
                shape,
                into: [0.02 * loud, 0., TOUCH * loud],
            });
            if loud > 0. {
                // It rattles against what touches it for as long as that only half holds it.
                let wave = &mut strand.waves[0];
                let turn = wave.delay as usize;
                let last = (0..turn).map(|ago| wave.ago(ago));
                wave.clear = last.fold(0., f32::max) * random.range(0.3, 0.8);
            }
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
        Deed::Stir { loud } => {
            let shape = stir(random.range(0.03, 0.2), rate, random);
            strand.drives.push(Drive {
                from: now,
                shape,
                into: [0., 0., loud],
            });
        }
    }
}

/// Carries on what takes a string longer than a moment.
fn follow(strand: &mut Strand, string: usize, now: usize, setup: &Setup, rate: f32) {
    for (_, pluck, _) in &strand.waiting {
        strand.gripping = strand.gripping.max(0.03 + 0.07 * pluck.flesh);
    }
    while let Some(i) = strand
        .waiting
        .iter()
        .position(|(when, ..)| *when < now + BLOCK)
    {
        let (when, pluck, mut random) = strand.waiting.swap_remove(i);
        // A finger tires a string by the second, however often the wave goes by.
        let passes = pitch(strand, strand.fret) / 110.;
        strand.gripping = 0.35 * pluck.choked * pluck.choked / passes.max(1.);
        strand.askew = random.range(-ASKEW, ASKEW);
        strand.sharp = 0.009 * pluck.hard * pluck.hard * random.range(0.5, 1.5);
        let sounding = pitch(strand, strand.fret);
        // From the bridge as a share of what of the string is free to swing.
        let place = (pluck.place * ((strand.fret + setup.capo) / 12.).exp2()).min(0.5);
        // The flesh lets go first and the nail a moment after, with what is left.
        let bright = 0.75 + 0.5 * setup.bright;
        // A soft stroke is all flesh.
        let nail = ((1. - pluck.flesh) * random.range(0.7, 1.3)).clamp(0.16, 0.92)
            * (pluck.hard / 0.35).clamp(0.1, 1.);
        // What is taken softly is dark, and what is taken hard rings.
        let bright = bright * (0.35 + 1.6 * pluck.hard);
        let dull = 1000. * 10_f32.powf(random.range(0.15, 0.5)) * bright;
        let keen = (4200. + 5200. * (1. - pluck.flesh) + 3000. * pluck.hard * pluck.hard)
            * random.range(0.7, 1.3)
            * bright;
        let period = rate / sounding;
        let slip = ((0.0002 + 0.0022 * random.share().powi(2)) * rate).min(0.2 * period) as usize;
        let mut shape = tug(period, place, dull / rate, pluck.node);
        for x in &mut shape {
            *x *= 1. - nail;
        }
        let after = tug(period, place, keen / rate, pluck.node);
        shape.resize(shape.len().max(after.len() + slip), 0.);
        for (x, y) in shape[slip..].iter_mut().zip(after) {
            *x += nail * y;
        }
        let loud = 0.60 * pluck.hard.powf(0.75);
        // The strings lie low: taken hard, or pressed too lightly, they buzz on the frets for a while.
        strand.waves[0].clear = strand.clear * 10_f32.powf(random.range(-0.45, 0.35));
        for x in &mut shape {
            *x *= loud;
        }
        let tilt = random.range(0.35, 0.75) * (0.8 + 0.4 * pluck.flesh);
        strand.drives.push(Drive {
            from: when.max(now),
            shape: snap(&pluck, rate, &mut random),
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
        let quick = if travel.frets { 0.0038 } else { 0.001 };
        let quick = 1. - (-(BLOCK as f32) / (quick * rate)).exp();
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
    strand.sharp *= (-(BLOCK as f32) / (0.16 * rate)).exp();
    // No finger holds still.
    let t = now as f32 / rate + 1e4 * strand.pressed;
    let sways = if fret > 0. {
        0.0005 * ((3.7 * t).sin() + (6.1 * t).sin())
    } else {
        0.
    };
    let mut off = strand.sharp + strand.pressed + sways;
    let (cents, pace, from) = strand.shake;
    if cents > 0. && fret > 0. && now > from {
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
    let thump = random.range(0.0008, 0.0030) * rate;
    let clean = 1. - 0.7 * pluck.choked;
    let deep = THUMP * 10_f32.powf(random.range(-0.8, 0.2)) * (1.45 - pluck.flesh) * clean;
    let click = CLICK
        * 10_f32.powf(random.range(-0.9, 0.3))
        * (1.3 - 0.6 * pluck.flesh)
        * clean
        * (2.4 * pluck.hard).min(1.4);
    let quick = random.range(0.003, 0.008) * rate;
    let slow = random.range(0.0004, 0.004) * rate;
    let open = opening(random.range(2200., 7000.), rate);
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
            soft += open * (grain(rate) * grit.noise() - soft);
            deep * push + click * soft * left * (i / slow).min(1.) * (-i / quick).exp()
        })
        .collect()
}

/// How much of a step a filter that lets through what lies below a pitch takes at once.
pub(super) fn opening(pitch: f32, rate: f32) -> f32 {
    1. - (-TAU * pitch / rate).exp()
}

/// Keeps noise as loud at each pitch whatever the rate.
fn grain(rate: f32) -> f32 {
    (rate / 48000.).sqrt()
}

/// Skin or cloth on wood and strings: a tap, or a brush that comes and goes in little catches.
fn stir(over: f32, rate: f32, random: &mut Random) -> Vec<f32> {
    let count = (over * rate) as usize;
    let mut grit = random.fork();
    let open = opening(10_f32.powf(random.range(2.95, 3.6)), rate);
    let under = opening(random.range(150., 600.), rate);
    let sudden = random.share();
    let peaks = 0.5 - 0.45 * sudden;
    let catches = random.range(18., 60.) / rate;
    let (mut dull, mut duller, mut deep) = (0., 0., 0.);
    let (mut catch, mut towards) = (0.5, 0.5);
    let level = (0.3 / open).sqrt();
    (0..count)
        .map(|i| {
            let noise = grit.noise();
            dull += open * (level * noise - dull);
            duller += open * (dull - duller);
            deep += under * (duller - deep);
            if grit.share() < catches {
                towards = grit.share();
            }
            catch += 0.004 * (48000. / rate) * (towards - catch);
            let along = i as f32 / count as f32;
            let swell = if along < peaks {
                (0.5 * PI * along / peaks).sin().powi(2)
            } else {
                (0.5 * PI * (along - peaks) / (1. - peaks)).cos().powi(3)
            };
            (duller - 0.8 * deep) * swell * (sudden + (1. - sudden) * 1.6 * catch)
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
    let grime = opening(random.range(31., 155.), rate);
    let (high, below) = (opening(4600., rate), opening(470., rate));
    (0..count)
        .map(|i| {
            let t = i as f32 / count as f32;
            let speed = (PI * t.powf(lean)).sin().powi(2);
            let noise = grain(rate) * grit.noise();
            wander += grime * (noise - wander);
            let pace = way / over * 2. * speed * (1. + 5. * wander).max(0.);
            let loud = (pace / fastest).min(1.).powf(0.8);
            dull += high * (noise - dull);
            under += below * (dull - under);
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
