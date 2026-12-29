//! The one who plays: picks a tune for the time of year, goes through it a line at a time and never
//! the same way twice, and has two hands, which hesitate, slip and squeak.
use super::guitar::{Act, Deed, Pluck, Setup};
use super::round_the_year;
use super::tunes::{Grip, Tuning, Turn, FOURS, THREES, TUNINGS};
use crate::loam_state::{chance, Year};
use crate::synth::Random;
use std::f32::consts::PI;
use std::ops::Range;

/// How one plays at a time of year. Each follows eight points round it, from the thaw on.
#[derive(Clone, Copy, Debug)]
pub struct Manner {
    /// Beats a minute.
    pub pace: f32,
    /// Of the places between melody and bass, the share that sounds.
    pub fill: f32,
    /// Seconds left to ring between two lines.
    pub breath: f32,
    pub glass: f32,
    pub harmonics: f32,
    /// How likely the melody is left out for a while.
    pub bare: f32,
    /// How likely it goes down to the thick strings.
    pub low: f32,
    pub threes: f32,
    pub loud: f32,
    pub bright: f32,
    pub room: (f32, f32),
    /// Steps of the scale the melody starts above the middle of the guitar.
    pub height: f32,
    /// How near the microphone is: a soft season is not a faint one.
    pub near: f32,
}

impl Manner {
    pub fn at(phase: f32) -> Self {
        let year = |points| round_the_year(phase, points);
        Self {
            pace: year([56., 66., 58., 62., 70., 58., 44., 46.]),
            fill: year([0.30, 0.54, 0.30, 0.38, 0.62, 0.34, 0.06, 0.15]),
            breath: year([3.6, 2.2, 3.4, 2.6, 1.8, 3.6, 6.0, 5.2]),
            glass: year([0., 0., 0.55, 0.4, 0., 0., 0., 0.]),
            harmonics: year([0.30, 0.10, 0.02, 0.02, 0.05, 0.10, 0.34, 0.40]),
            bare: year([0.20, 0.18, 0.18, 0.15, 0.15, 0.20, 0.25, 0.25]),
            low: year([0.12, 0.05, 0.12, 0.15, 0.18, 0.30, 0.34, 0.20]),
            threes: year([0.4, 0.3, 0.5, 0.6, 0.1, 0.5, 0.3, 0.4]),
            loud: year([0.50, 0.60, 0.58, 0.60, 0.62, 0.52, 0.42, 0.42]),
            bright: year([0.55, 0.65, 0.60, 0.50, 0.50, 0.38, 0.32, 0.42]),
            room: (
                year([1.1, 0.8, 0.7, 0.8, 0.8, 1.1, 1.8, 1.6]),
                year([0.20, 0.16, 0.14, 0.16, 0.16, 0.21, 0.32, 0.29]),
            ),
            height: year([5., 6., 4., 4., 4., 3., 2., 4.]),
            near: year([3.0, 2.4, 2.3, 2.2, 2.1, 2.5, 3.2, 3.2]),
        }
    }
}

/// What is played between two jumps of the year.
pub struct Tune {
    pub manner: Manner,
    tuning: &'static Tuning,
    capo: i8,
    /// Beats in a bar.
    bar: usize,
    /// The turns it is known by, and one it goes away on.
    known: [&'static [Turn]; 2],
    away: &'static [Turn],
    ways: [[usize; 4]; 2],
    /// Where on the guitar its melody lies.
    start: f32,
    glass: bool,
    stop: u64,
}

/// Four bars, and what is left to ring after them.
pub struct Line {
    /// Seconds from the beginning of the tune.
    pub at: f32,
    pub acts: Vec<Act>,
    pub lasting: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum How {
    Pick,
    Harmonic(u32),
    Hammer,
    Pull,
    /// Picked at another fret and drawn to this one.
    Drawn(f32),
    Glass(f32),
    /// The glass goes on to another note without a new stroke.
    Slid,
}
impl How {
    /// Whether it needs the string's last note still to sound.
    fn goes_on(self) -> bool {
        matches!(self, How::Hammer | How::Pull | How::Drawn(_) | How::Slid)
    }
}

#[derive(Clone, Copy, Debug)]
struct Want {
    beat: f32,
    string: usize,
    fret: f32,
    how: How,
    loud: f32,
    /// Under the melody: struck a little early, and by the thumb.
    under: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Known(usize),
    Away,
    /// Chords alone.
    Bare,
    /// The melody goes down to the thick strings, and chords answer from the thin ones.
    Low,
    /// Harmonics, and a chord under them.
    Chimes,
    Close,
}

fn drawn(stop: u64, which: u64) -> Random {
    Random::new((chance(stop, which) * (1 << 24) as f32) as u32)
}

impl Tune {
    /// The one that belongs to a stop of the year.
    pub fn new(stop: u64) -> Self {
        let phase = Year::of(stop).phase;
        let mut random = drawn(stop, 40);
        let manner = Manner::at(phase);
        let fits = |tuning: &Tuning| round_the_year(phase, tuning.when).powi(2);
        let mut left = random.share() * TUNINGS.iter().map(fits).sum::<f32>();
        let tuning = TUNINGS
            .iter()
            .find(|tuning| {
                left -= fits(tuning);
                left < 0.
            })
            .unwrap_or(&TUNINGS[0]);
        let three = random.share() < manner.threes;
        let turns: &[&'static [Turn]] = if three { &THREES } else { &FOURS };
        let first = random.count(0, turns.len() - 1);
        let step = random.count(1, turns.len() - 2);
        let other = |n: usize| turns[(first + n * step) % turns.len()];
        let glass = tuning.glass && random.share() < manner.glass;
        Self {
            manner: Manner {
                pace: manner.pace * random.range(0.94, 1.06),
                ..manner
            },
            tuning,
            capo: random.count(tuning.capo.0, tuning.capo.1) as i8,
            bar: if three { 3 } else { 4 },
            known: [other(0), other(1)],
            away: turns[(first + 2 * step + 1) % turns.len()],
            ways: [
                *pick(tuning.begins, &mut random),
                *pick(tuning.leaves, &mut random),
            ],
            start: 57. + 1.7 * (manner.height + random.range(-1.5, 1.5)),
            glass,
            stop,
        }
    }

    pub fn setup(&self) -> Setup {
        Setup {
            tuning: self.tuning.open.map(|note| (note + self.capo) as f32),
            capo: self.capo as f32,
            room: self.manner.room,
            bright: self.manner.bright,
            seed: drawn(self.stop, 41).count(0, 1 << 20) as u32,
        }
    }

    /// Fills so many seconds with lines, the last of which comes to rest just before they end and
    /// rings on over it.
    pub fn lines(&self, seconds: f32) -> Vec<Line> {
        let mut random = drawn(self.stop, 42);
        let closing = self.line(Part::Close, 0);
        // Its last chord is struck before the seconds are over, and most of it rings on after.
        let last = seconds - closing.lasting + 3.5;
        let mut at = random.range(3., 6.);
        let mut lines: Vec<Line> = vec![];
        for turn in 1.. {
            let mut line = self.line(self.part(turn, &mut random), turn);
            line.at = at;
            let next = at + line.lasting - RING + self.manner.breath * random.range(0.5, 1.5);
            if next > last {
                break;
            }
            lines.push(line);
            at = next;
        }
        // What time is left over goes between the lines.
        let spare = (last - at).max(0.) / lines.len().max(1) as f32;
        for (i, line) in lines.iter_mut().enumerate() {
            line.at += spare * i as f32;
        }
        lines.push(Line {
            at: last,
            ..closing
        });
        for i in 1..lines.len() {
            let gone = lines[i].at - lines[i - 1].at;
            hush(&mut lines[i - 1], gone, &mut random);
        }
        lines
    }

    fn part(&self, turn: u64, random: &mut Random) -> Part {
        let manner = &self.manner;
        let mut chance = random.share();
        let mut comes = |share: f32| {
            chance -= share;
            turn > 1 && chance < 0.
        };
        if comes(manner.bare) {
            Part::Bare
        } else if comes(manner.low) {
            Part::Low
        } else if comes(0.5 * manner.harmonics) {
            Part::Chimes
        } else {
            match turn % 5 {
                1 | 4 => Part::Known(0),
                2 | 0 => Part::Known(1),
                _ => Part::Away,
            }
        }
    }

    fn pitch(&self, string: usize, fret: i8) -> i8 {
        self.tuning.open[string] + fret
    }
    fn in_scale(&self, pitch: i8) -> bool {
        self.tuning.scale.contains(&pitch.rem_euclid(12))
    }

    /// Where a melody can be played while the hand holds a grip: string, fret and pitch, and
    /// whether the note belongs to the chord.
    fn rungs(&self, grip: &Grip, strings: Range<usize>) -> Vec<(usize, i8, i8, bool)> {
        let held: Vec<i8> = grip.frets.iter().copied().filter(|f| *f > 0).collect();
        let low = held.iter().copied().min().unwrap_or(1);
        let reach = if held.len() < 3 { low + 4 } else { low + 3 };
        let chord: Vec<i8> = (0..6)
            .filter(|s| grip.frets[*s] >= 0)
            .map(|s| self.pitch(s, grip.frets[s]).rem_euclid(12))
            .collect();
        let mut rungs = vec![];
        for string in strings {
            if string == grip.bass[0] && string > 1 {
                continue;
            }
            let own = grip.frets[string].max(0);
            for fret in 0..=reach {
                let pitch = self.pitch(string, fret);
                let within = chord.contains(&pitch.rem_euclid(12));
                if (fret == own || (fret >= low && fret > own)) && (within || self.in_scale(pitch))
                {
                    rungs.push((string, fret, pitch, within));
                }
            }
        }
        rungs.sort_by_key(|rung| rung.2);
        rungs
    }

    fn line(&self, part: Part, turn: u64) -> Line {
        let mut random = drawn(self.stop, 100 + turn);
        let way = match part {
            Part::Known(_) => self.ways[0],
            Part::Away | Part::Low => self.ways[1],
            Part::Chimes => [way_home(self.tuning, &mut random); 4],
            Part::Bare if random.share() < 0.5 => *pick(self.tuning.begins, &mut random),
            Part::Bare => *pick(self.tuning.leaves, &mut random),
            Part::Close => *pick(self.tuning.closes, &mut random),
        };
        let grips = way.map(|i| &self.tuning.grips[i]);
        let mut wants = self.melody(part, grips, &mut random);
        self.accompany(part, grips, &mut wants, &mut random);
        wants.sort_by(|a, b| a.beat.total_cmp(&b.beat));
        let (acts, played) = self.perform(grips, &wants, &mut random);
        Line {
            at: 0.,
            acts,
            lasting: played + RING,
        }
    }

    fn melody(&self, part: Part, grips: [&Grip; 4], random: &mut Random) -> Vec<Want> {
        let turns = match part {
            Part::Bare => return vec![],
            Part::Chimes => return self.chimes(random),
            Part::Low => [self.away, self.known[1]],
            Part::Known(i) => [self.known[i], self.known[1 - i]],
            Part::Away => [self.away, self.known[0]],
            Part::Close => [self.known[0], self.known[0]],
        };
        let bars = 2. * self.bar as f32;
        let mut wants: Vec<Want> = vec![];
        let start = self.start + random.range(-0.8, 0.8);
        // One slide says enough in a line; each after it is less likely.
        let mut slides = 1.;
        for (half, turn) in turns.into_iter().enumerate() {
            // The second half answers: it comes from elsewhere and ends sooner.
            let flip = half == 1 && random.share() < 0.4;
            let shift = if half == 1 {
                random.range(-3.5, 2.)
            } else {
                0.
            };
            for (i, &(beat, step)) in turn.iter().enumerate() {
                let resting = half == 1 && part == Part::Close && beat >= self.bar as f32;
                if resting || (i > 0 && random.share() < 0.12) {
                    continue;
                }
                let step = if flip { -step } else { step } as f32;
                let grip = grips[2 * half + (beat / self.bar as f32) as usize];
                let low = part == Part::Low;
                let rungs = self.rungs(grip, if low { 0..4 } else { 2..6 });
                let aim = start + shift + 1.75 * step - if low { 14. } else { 0. };
                let strong = beat % 2. == 0.;
                let last = wants.last().copied();
                let cost = |rung: &(usize, i8, i8, bool)| {
                    let mut cost = (rung.2 as f32 - aim).abs();
                    if strong && !rung.3 {
                        cost += 3.;
                    }
                    if last.is_some_and(|last| self.pitch(last.string, last.fret as i8) == rung.2) {
                        cost += 3.5;
                    }
                    cost
                };
                let Some(&(string, fret, _, _)) =
                    rungs.iter().min_by(|a, b| cost(a).total_cmp(&cost(b)))
                else {
                    continue;
                };
                let whole = 4 * half + (4. * beat / bars) as usize;
                let loud = [0.86, 0.94, 1., 0.98, 0.98, 0.92, 0.84, 0.74][whole.min(7)];
                let beat = beat + bars * half as f32;
                // Within a bar the hand stays where it is, and can go on without a new stroke.
                let near = last.is_some_and(|last| {
                    let bar = |beat: f32| (beat / self.bar as f32) as usize;
                    let steady = bar(beat) == bar(last.beat) || beat % self.bar as f32 == 0.;
                    last.string == string && beat - last.beat < 1.1 && steady
                });
                let from = last.map_or(0., |last| last.fret);
                let up = fret as f32 - from;
                let settled = half == 1 && beat >= self.bar as f32;
                let how = if (low && random.share() < 0.7) || (settled && !self.glass) {
                    How::Pick
                } else if self.glass && fret > 0 {
                    if near && up != 0. && random.share() < 0.7 * slides {
                        How::Slid
                    } else if random.share() > 0.6 * slides {
                        How::Glass(0.)
                    } else {
                        How::Glass(
                            random.range(0.4, 3.) * if random.share() < 0.2 { -1. } else { 1. },
                        )
                    }
                } else if near && up > 0. && up <= 3. && random.share() < 0.55 {
                    if from > 0. && random.share() < 0.5 * slides {
                        How::Drawn(from)
                    } else {
                        How::Hammer
                    }
                } else if near && (-3. ..0.).contains(&up) && random.share() < 0.6 {
                    How::Pull
                } else if fret >= 3 && random.share() < 0.10 * slides {
                    How::Drawn(fret as f32 - if random.share() < 0.4 { 1. } else { 2. })
                } else {
                    How::Pick
                };
                if matches!(how, How::Slid | How::Drawn(_))
                    || matches!(how, How::Glass(x) if x != 0.)
                {
                    slides *= 0.35;
                }
                wants.push(Want {
                    beat,
                    string,
                    fret: fret as f32,
                    how,
                    loud,
                    under: false,
                });
            }
        }
        wants
    }

    /// Open strings touched where they divide evenly, let ring one over another.
    fn chimes(&self, random: &mut Random) -> Vec<Want> {
        let mut wants = vec![];
        let mut beat = 0.;
        for _ in 0..random.count(3, 6) {
            let string = random.count(2, 5);
            let node = [2, 3, 4, 2][random.count(0, 3)];
            let above = [0, 0, 12, 19, 24][node as usize];
            if !self.in_scale(self.pitch(string, above)) {
                continue;
            }
            wants.push(Want {
                beat,
                string,
                fret: 0.,
                how: How::Harmonic(node),
                loud: random.range(0.55, 0.8),
                under: false,
            });
            beat += [0.5, 1., 1., 1.5][random.count(0, 3)];
        }
        wants
    }

    fn accompany(&self, part: Part, grips: [&Grip; 4], wants: &mut Vec<Want>, random: &mut Random) {
        let manner = &self.manner;
        let bare = part == Part::Bare;
        for (bar, grip) in grips.into_iter().enumerate() {
            let begin = (bar * self.bar) as f32;
            let ends = bar == 3;
            if part == Part::Chimes && bar < 2 {
                continue;
            }
            if part == Part::Low && !ends {
                // Two or three thin strings, brushed after the beat.
                if random.share() < 0.75 {
                    let beat = begin + (self.bar / 2) as f32 + 0.5;
                    let thin = (3..6).filter(|s| grip.frets[*s] >= 0);
                    for (i, string) in thin.enumerate() {
                        wants.push(Want {
                            beat: beat + 0.03 * i as f32,
                            string,
                            fret: grip.frets[string] as f32,
                            how: How::Pick,
                            loud: random.range(0.36, 0.5),
                            under: true,
                        });
                    }
                }
                continue;
            }
            let [root, other] = grip.bass;
            let fret = |string: usize| grip.frets[string].max(0) as f32;
            let mut add = |beat: f32, string: usize, loud: f32, under: bool| {
                // A finger leaves the melody its string while a note of it is fresh.
                let near = |want: &Want| {
                    let gap = beat - want.beat;
                    (gap.abs() < 0.3 && (want.string == string || !under))
                        || (!under && want.string == string && (0. ..0.8).contains(&gap))
                        || (!under && want.loud > 0.7 && want.string == string && gap.abs() < 1.6)
                };
                if !wants.iter().any(near) {
                    wants.push(Want {
                        beat,
                        string,
                        fret: fret(string),
                        how: How::Pick,
                        loud,
                        under,
                    });
                }
            };
            if ends {
                // What the line ends on is spread, and left alone.
                add(begin, root, 0.86, true);
                let harmonic = random.share() < manner.harmonics;
                for (i, string) in (2..6)
                    .filter(|s| *s != root && grip.frets[*s] >= 0)
                    .enumerate()
                {
                    if random.share() < if bare { 0.85 } else { 0.6 } {
                        let beat = begin + 0.02 + 0.05 * i as f32 + random.range(0., 0.03);
                        add(beat, string, 0.6, true);
                    }
                }
                if harmonic {
                    let node = [2, 3, 4][random.count(0, 2)];
                    let beat = begin + self.bar as f32 - random.range(0.8, 1.6);
                    let string = random.count(3, 5);
                    wants.push(Want {
                        beat,
                        string,
                        fret: 0.,
                        how: How::Harmonic(node),
                        loud: 0.6,
                        under: false,
                    });
                }
                continue;
            }
            // The first bass note is sure; after it, fewer.
            if bar == 0 || random.share() < 0.93 {
                add(begin, root, random.range(0.52, 0.76), true);
            }
            let half = begin + if self.bar == 3 { 1. } else { 2. };
            if random.share() < 0.35 + 0.6 * manner.fill {
                add(half, other, 0.58, true);
            }
            if self.bar == 4 && random.share() < 1.1 * manner.fill - 0.35 {
                add(begin + 3., root, 0.6, true);
            }
            let inner: Vec<usize> = (2..6)
                .filter(|s| *s != root && *s != other && grip.frets[*s] >= 0)
                .collect();
            let fill = if bare {
                0.25 + 0.75 * manner.fill
            } else {
                manner.fill
            };
            // Fingers follow one another up the strings and back.
            let mut finger = random.count(0, inner.len() - 1);
            let mut rising = random.share() < 0.7;
            for half in 1..2 * self.bar {
                if half == 2 * self.bar - 1 && random.share() < 0.5 {
                    continue;
                }
                let weight = if half % 2 == 1 { 1. } else { 0.6 };
                if random.share() < fill * weight {
                    let loud = random.range(0.38, 0.56) + if bare { 0.12 } else { 0. };
                    add(begin + 0.5 * half as f32, inner[finger], loud, false);
                    if (rising && finger + 1 == inner.len()) || (!rising && finger == 0) {
                        rising = !rising;
                    }
                    if inner.len() > 1 {
                        finger = if rising { finger + 1 } else { finger - 1 };
                    }
                }
            }
        }
    }

    /// Turns what is wanted into what two hands do, and tells how long until the last of it.
    fn perform(&self, grips: [&Grip; 4], wants: &[Want], random: &mut Random) -> (Vec<Act>, f32) {
        let beats = 4 * self.bar;
        let beat_of = 60. / self.manner.pace;
        // Where each quarter of a beat falls. The pace wanders, leans on into the middle of the
        // line and holds back at its end, and a hand that has far to go comes late.
        const PARTS: usize = 4;
        let mut falls = vec![0_f32];
        let mut late = [0_f32; 5];
        let mut wander = random.range(-0.02, 0.02);
        for bar in 1..4 {
            let way = shift(grips[bar - 1], grips[bar]);
            if random.share() < 0.18 + 0.10 * way {
                late[bar] = random.range(0.03, 0.06 + 0.035 * way) * beat_of.max(0.8);
            }
        }
        for i in 0..(beats + 2) * PARTS {
            let along = i as f32 / (beats * PARTS) as f32;
            wander += 0.10 * (0.030 * random.noise() * 3. - wander);
            let arc = 0.05 * (1. - along * 5.).max(0.) - 0.03 * (PI * along).sin()
                + 0.24 * ((along - 0.72) / 0.28).clamp(0., 1.).powi(2);
            let mut step = beat_of / PARTS as f32 * (1. + wander + arc);
            if (i + 1) % (self.bar * PARTS) == 0 {
                step += late[((i + 1) / (self.bar * PARTS)).min(4)];
            }
            falls.push(falls[i] + step);
        }
        // Offbeats come a little after the half.
        let swing = if self.manner.fill > 0.4 { 0.10 } else { 0.04 };
        let when = |beat: f32| {
            let whole = beat.floor();
            let part = beat - whole;
            let part = if (part - 0.5).abs() < 0.01 {
                0.5 + 0.5 * swing
            } else {
                part
            };
            let at = (whole + part) * PARTS as f32;
            let i = (at as usize).min(falls.len() - 2);
            LEAD + falls[i] + (falls[i + 1] - falls[i]) * (at - i as f32)
        };

        let mut acts: Vec<Act> = vec![];
        let mut held = [0_f32; 6];
        let mut struck = [f32::MIN; 6];
        // Of a whole line, now and then one note goes wrong.
        let wrong = (random.share() < 0.30).then(|| random.count(1, wants.len().max(2) - 1));
        for (string, held) in held.iter_mut().enumerate() {
            *held = grips[0].frets[string].max(0) as f32;
            let deed = Deed::Stop { fret: *held };
            acts.push(Act {
                at: 0.,
                string,
                deed,
            });
        }
        let mut bar = 0;
        // The strings the thumb and the melody were last on.
        let mut last: [Option<usize>; 2] = [None; 2];
        // Squeaks, like slides, are heard once and then hardly.
        let mut squeaks = 1.;
        for (i, want) in wants.iter().enumerate() {
            let within = ((want.beat / self.bar as f32) as usize).min(3);
            let mut at = when(want.beat) + 0.007 * (random.noise() + random.noise());
            at += if want.under {
                -random.range(0., 0.014)
            } else {
                random.range(0., 0.022)
            };
            if within != bar {
                let next = grips[within].frets;
                let rubbed = change(
                    next,
                    at,
                    &wants[i..],
                    &mut held,
                    &struck,
                    squeaks,
                    &mut acts,
                    random,
                );
                if rubbed {
                    squeaks *= 0.3;
                }
                bar = within;
            }
            let wrong = wrong == Some(i);
            if wrong && random.share() < 0.4 {
                at += random.range(0.03, 0.09);
            }
            at = at.max(struck[want.string] + 0.06);
            let mut hard = self.manner.loud * want.loud * random.range(0.78, 1.18);
            if !want.under && want.loud > 0.7 {
                hard *= 1.12;
            }
            let string = want.string;
            // The thumb stops the string it leaves, or a finger comes up off the last note, though
            // as often as not it is let ring.
            let hand = want.under as usize;
            let plays = want.under == (string < 3);
            if let Some(left) = last[hand].filter(|left| plays && *left != string) {
                let goes_on = wants[i..].iter().find(|want| want.string == left);
                let still = want.beat < 3. * self.bar as f32
                    && struck[left] > at - 4.
                    && !goes_on.is_some_and(|want| want.how.goes_on());
                let stops = if want.under { 0.6 } else { 0.25 };
                if still && random.share() < stops && (want.under || held[left] > 0.) {
                    let over = random.range(0.06, 0.22);
                    acts.push(Act {
                        at: at - random.range(-0.03, 0.09),
                        string: left,
                        deed: Deed::Lift { over, loud: hard },
                    });
                }
            }
            if plays {
                last[hand] = Some(string);
            }
            let mut push = |at: f32, deed: Deed| acts.push(Act { at, string, deed });
            let pluck = Pluck {
                hard,
                place: if want.under {
                    random.range(0.17, 0.24)
                } else {
                    random.range(0.11, 0.21)
                } - 0.03 * (self.manner.bright - 0.5),
                flesh: if want.under {
                    0.72
                } else {
                    FINGERS[string % 3]
                } + 0.14 * random.noise(),
                node: 1,
                choked: if wrong { random.range(0.25, 0.7) } else { 0. },
            };
            match want.how {
                How::Pick => {
                    push(at - 0.03, Deed::Stop { fret: want.fret });
                    push(at, Deed::Pluck(pluck));
                }
                How::Harmonic(node) => {
                    push(at - 0.03, Deed::Stop { fret: 0. });
                    push(
                        at,
                        Deed::Pluck(Pluck {
                            node,
                            place: 0.10,
                            flesh: 0.35,
                            hard: 0.9 * hard,
                            ..pluck
                        }),
                    );
                }
                How::Hammer => {
                    push(
                        at,
                        Deed::Hammer {
                            fret: want.fret,
                            hard: 0.75 * hard,
                        },
                    );
                }
                How::Pull => {
                    push(
                        at,
                        Deed::Pull {
                            fret: want.fret,
                            hard: 0.6 * hard,
                        },
                    );
                }
                How::Drawn(from) => {
                    let over = random.range(0.09, 0.32);
                    if held[string] != from || at - struck[string] > 1.2 {
                        push(at - 0.03, Deed::Stop { fret: from });
                        push(at, Deed::Pluck(pluck));
                        at += random.range(0.05, 0.10);
                    }
                    push(
                        at,
                        Deed::Glide {
                            fret: want.fret,
                            over,
                            squeak: random.range(0.01, 0.05),
                            glass: false,
                        },
                    );
                }
                How::Glass(below) => {
                    let over = random.range(0.08, 0.55);
                    push(
                        at - 0.03,
                        Deed::Stop {
                            fret: want.fret - below,
                        },
                    );
                    push(at, Deed::Pluck(pluck));
                    push(
                        at + 0.02,
                        Deed::Glide {
                            fret: want.fret + random.range(-0.06, 0.04),
                            over,
                            squeak: random.range(0.01, 0.04),
                            glass: true,
                        },
                    );
                    push(
                        at + over + 0.08,
                        Deed::Shake {
                            cents: random.range(4., 30.),
                            pace: random.range(3.9, 5.8),
                            after: random.range(0.05, 0.6),
                        },
                    );
                }
                How::Slid => {
                    let over = random.range(0.12, 0.40);
                    push(
                        at - 0.4 * over,
                        Deed::Glide {
                            fret: want.fret + random.range(-0.06, 0.05),
                            over,
                            squeak: random.range(0.01, 0.04),
                            glass: true,
                        },
                    );
                    push(
                        at + over,
                        Deed::Shake {
                            cents: random.range(6., 26.),
                            pace: random.range(3.9, 5.6),
                            after: random.range(0.1, 0.5),
                        },
                    );
                }
            }
            let long = wants
                .get(i + 1..)
                .and_then(|rest| rest.iter().find(|later| !later.under))
                .is_none_or(|later| later.beat - want.beat > 1.4);
            if want.how == How::Pick
                && !want.under
                && want.fret > 0.
                && long
                && random.share() < 0.5
            {
                push(
                    at + 0.25,
                    Deed::Shake {
                        cents: random.range(5., 12.),
                        pace: random.range(4.4, 5.4),
                        after: 0.2,
                    },
                );
            }
            // A finger that brushes the next string on its way.
            if wrong && string > 0 && random.share() < 0.6 {
                let string = string - 1;
                acts.push(Act {
                    at: at - 0.02,
                    string,
                    deed: Deed::Pluck(Pluck {
                        hard: 0.14,
                        choked: 0.5,
                        ..pluck
                    }),
                });
            }
            held[string] = want.fret;
            struck[string] = at;
        }
        (acts, LEAD + falls[beats * PARTS])
    }
}

/// The left hand goes from one grip to the next. Tells whether it was heard to.
#[allow(clippy::too_many_arguments)]
fn change(
    next: [i8; 6],
    at: f32,
    coming: &[Want],
    held: &mut [f32; 6],
    struck: &[f32; 6],
    squeaks: f32,
    acts: &mut Vec<Act>,
    random: &mut Random,
) -> bool {
    let mut rubbed = false;
    for string in 0..6 {
        let fret = next[string].max(0) as f32;
        // A finger that is about to go on from its note stays down for it.
        let goes_on = coming
            .iter()
            .take_while(|want| want.beat < coming[0].beat + 0.3)
            .any(|want| want.string == string && want.how.goes_on());
        if fret == held[string] || goes_on {
            continue;
        }
        let ahead = random.range(0.05, 0.16);
        let mut push = |deed: Deed| {
            acts.push(Act {
                at: at - ahead,
                string,
                deed,
            })
        };
        if held[string] > 0. && struck[string] > f32::MIN {
            push(Deed::Lift {
                over: random.range(0.05, 0.16),
                loud: random.range(0.1, 0.4),
            });
        }
        // Skin drags along a wound string when the finger stays on it.
        let drags = held[string] > 0. && fret > 0. && string < 4;
        if drags && random.share() < 0.75 {
            rubbed = true;
            push(Deed::Rub {
                from: held[string],
                to: fret,
                over: ahead * random.range(0.8, 1.1),
                loud: squeaks * random.range(0.012, 0.05) + 0.003,
            });
        }
        held[string] = fret;
    }
    rubbed
}

/// How soft each of the three fingers is that pluck.
const FINGERS: [f32; 3] = [0.60, 0.42, 0.50];
/// Seconds before the first note, for the hands to settle, and after the last beat, to ring.
const LEAD: f32 = 0.25;
const RING: f32 = 7.;

/// When the next line begins, the hand takes itself off the strings it needs.
fn hush(line: &mut Line, at: f32, random: &mut Random) {
    for string in 0..6 {
        let at = at + random.range(0., 0.3);
        if at + 0.8 < line.lasting {
            let over = random.range(0.25, 0.6);
            let deed = Deed::Lift { over, loud: 0. };
            line.acts.push(Act { at, string, deed });
        }
    }
}

/// How many frets the fingers go between two grips, all told.
fn shift(from: &Grip, to: &Grip) -> f32 {
    let frets = from.frets.iter().zip(&to.frets);
    let way = frets.map(|(a, b)| (a.max(&0) - b.max(&0)).abs() as f32);
    way.sum::<f32>().min(8.)
}

/// The grip a tuning rests on.
fn way_home(tuning: &Tuning, random: &mut Random) -> usize {
    pick(tuning.closes, random)[3]
}

fn pick<'a, T>(from: &'a [T], random: &mut Random) -> &'a T {
    &from[random.count(0, from.len() - 1)]
}
