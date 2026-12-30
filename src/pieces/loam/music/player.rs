//! The one who plays: picks a tune for the time of year, goes through it a line at a time and never
//! the same way twice, and has two hands, which hesitate, slip and squeak.
use super::guitar::{Act, Deed, Pluck, Setup};
use super::round_the_year;
use super::tunes::{waltzed, Grip, Phrase, Tuning, Turn, Way, FOURS, THREES, TUNINGS};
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
    /// How often the thumb keeps time through a line.
    pub thumb: f32,
    /// How likely its melodies end lower than they begin.
    pub sinks: f32,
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
            pace: year([76., 90., 60., 60., 64., 58., 52., 58.]),
            fill: year([0.42, 0.58, 0.20, 0.26, 0.46, 0.32, 0.18, 0.22]),
            thumb: year([0.92, 0.96, 0.92, 0.90, 0.92, 0.80, 0.55, 0.70]),
            sinks: year([0.10, 0.05, 0.60, 0.7, 0.9, 1., 0.85, 0.6]),
            breath: year([2.4, 2.0, 3.4, 3.2, 2.8, 3.2, 4.2, 3.8]),
            glass: year([0., 0., 0.55, 0.4, 0., 0., 0., 0.]),
            harmonics: year([0.18, 0.08, 0.02, 0.02, 0.05, 0.08, 0.22, 0.24]),
            bare: year([0.20, 0.18, 0.18, 0.15, 0.15, 0.20, 0.25, 0.25]),
            low: year([0.22, 0.24, 0.16, 0.22, 0.32, 0.38, 0.34, 0.24]),
            threes: year([0.4, 0.3, 0.5, 0.6, 0.1, 0.5, 0.3, 0.4]),
            loud: year([0.50, 0.60, 0.58, 0.60, 0.62, 0.52, 0.42, 0.42]),
            bright: year([0.50, 0.60, 0.60, 0.52, 0.52, 0.46, 0.46, 0.50]),
            room: (
                year([0.45, 0.42, 0.4, 0.42, 0.45, 0.48, 0.52, 0.5]),
                year([0.070, 0.062, 0.060, 0.060, 0.062, 0.062, 0.064, 0.062]),
            ),
            height: year([3., 3.5, 0., 0.5, 1., 0.5, 0., 1.]),
            near: year([2.7, 2.3, 2.3, 2.2, 2.1, 2.5, 2.8, 2.8]),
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
    /// The turns it goes away on.
    away: [&'static [Turn]; 2],
    way: [usize; 4],
    /// Where among the tuning's other phrases it begins to count.
    aside: usize,
    /// Where on the guitar its melody lies.
    start: f32,
    sinks: bool,
    glass: bool,
    stop: u64,
}

/// Four bars, or the last two of them, and what is left to ring after them.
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
    /// Picked at another fret, and a finger comes down on this one at once.
    Grace(f32),
    /// Goes to its neighbour above and back in one stroke.
    Turn(f32),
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
    /// The side of the hand lies on the thick strings at the bridge.
    palmed: bool,
    /// One of the notes that are to be followed, not of those that go with them.
    tune: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Part {
    /// After a jump: the phrase all know, slowly, on the thick strings.
    Returns,
    /// The phrase all know.
    Theme,
    /// Another one, and home.
    Aside,
    /// What comes to mind.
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
            away: [other(0), other(1)],
            way: *pick(tuning.leaves, &mut random),
            aside: random.count(0, tuning.asides.len() - 1),
            start: 57. + 1.7 * (manner.height + random.range(-1.5, 1.5)),
            sinks: random.share() < manner.sinks,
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
        let mut lines: Vec<(Line, f32)> = vec![];
        let mut missed = 0;
        for turn in 1.. {
            let mut line = self.line(self.part(turn, &mut random), turn);
            line.at = at;
            // One answers another in the same breath, or lets it ring for a good while.
            let waits = if random.share() < 0.45 {
                random.range(0.05, 0.4)
            } else {
                random.range(1., 2.1)
            };
            let waits = (0.7 * self.manner.breath * waits).min(5.);
            let next = at + line.lasting - RING + waits;
            // Where a whole line no longer fits, half of one may.
            if next > last {
                missed += 1;
                if missed > 9 {
                    break;
                }
                continue;
            }
            lines.push((line, waits + 5.));
            at = next;
        }
        // What time is left over goes between them, the most of it to the long waits.
        let spare = (last - at).max(0.) / lines.iter().map(|line| line.1).sum::<f32>();
        let mut later = 0.;
        let mut lines: Vec<Line> = lines
            .into_iter()
            .map(|(line, waits)| {
                let at = line.at + later;
                later += spare * waits;
                Line { at, ..line }
            })
            .collect();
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
        if turn == 1 {
            return Part::Returns;
        }
        let mut chance = random.share();
        let mut comes = |share: f32| {
            chance -= share;
            turn > 2 && chance < 0.
        };
        if comes(manner.bare) {
            Part::Bare
        } else if comes(manner.low) {
            Part::Low
        } else if comes(0.5 * manner.harmonics) {
            Part::Chimes
        } else {
            match turn % 5 {
                2 | 0 => Part::Theme,
                1 | 3 => Part::Aside,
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
        let told = self.told(part, turn);
        let way = match part {
            _ if told.is_some() => told.map_or(self.way, |[asks, answers]| {
                [asks.over[0], asks.over[1], answers.over[0], answers.over[1]]
            }),
            Part::Chimes => [self.tuning.home; 4],
            Part::Bare if random.share() < 0.5 => *pick(self.tuning.begins, &mut random),
            Part::Bare => *pick(self.tuning.leaves, &mut random),
            _ => self.way,
        };
        let grips = way.map(|i| &self.tuning.grips[i]);
        let mut wants = match told {
            Some(phrases) => self.tell(phrases, part, &mut random),
            None => self.melody(part, grips, &mut random),
        };
        self.accompany(part, grips, &mut wants, &mut random);
        if part != Part::Chimes {
            self.murmur(grips, &mut wants, &mut drawn(self.stop, 300 + turn));
        }
        // Some say only the second half of what they might.
        let half = 2. * self.bar as f32;
        let short = turn > 2 && part != Part::Chimes && random.share() < 0.35;
        if short {
            wants.retain(|want| want.beat > half - 0.02);
        }
        wants.sort_by(|a, b| a.beat.total_cmp(&b.beat));
        if short {
            // The note that the first on a string would have grown out of is not there.
            let mut fresh = [true; 6];
            for want in &mut wants {
                if std::mem::take(&mut fresh[want.string]) && want.how.goes_on() {
                    want.how = if self.glass && want.fret > 0. {
                        How::Glass(0.)
                    } else {
                        How::Pick
                    };
                }
            }
        }
        let held = if short {
            [grips[2], grips[2], grips[2], grips[3]]
        } else {
            grips
        };
        let slow = if part == Part::Returns { 0.82 } else { 1. };
        let (mut acts, mut played) = self.perform(held, &wants, slow, &mut random);
        if short {
            let struck = |act: &&Act| matches!(act.deed, Deed::Pluck(_));
            let first = acts.iter().filter(struck).map(|act| act.at);
            let early = (first.fold(f32::MAX, f32::min) - LEAD).clamp(0., played);
            for act in &mut acts {
                act.at = (act.at - early).max(0.);
            }
            played -= early;
        }
        fidget(&mut acts, &mut drawn(self.stop, 200 + turn));
        Line {
            at: 0.,
            acts,
            lasting: played + RING,
        }
    }

    /// The two phrases a line is made of, where it is not made up.
    fn told(&self, part: Part, turn: u64) -> Option<[&'static Phrase; 2]> {
        let Tuning {
            theme, low, asides, ..
        } = self.tuning;
        let aside = &asides[(self.aside + turn as usize / 2) % asides.len()];
        // Now and then the thick strings answer.
        let answer = if chance(self.stop, 500 + turn) < 0.4 {
            &low[1]
        } else {
            &theme[1]
        };
        match part {
            Part::Returns => Some([&low[0], &low[1]]),
            Part::Close => Some([&theme[0], &theme[1]]),
            Part::Theme => Some([&theme[0], answer]),
            Part::Aside => Some([aside, answer]),
            _ => None,
        }
    }

    /// Plays phrases the fingers know, with small liberties.
    fn tell(&self, phrases: [&Phrase; 2], part: Part, random: &mut Random) -> Vec<Want> {
        let mut wants: Vec<Want> = vec![];
        let plain = matches!(part, Part::Returns | Part::Close);
        for (half, phrase) in phrases.into_iter().enumerate() {
            // The last note played, by its beat as written.
            let mut last: Option<(f32, Want)> = None;
            let mut dropped = false;
            // One of its notes is leant on, seldom the same.
            let leans = random.count(0, 4);
            for (i, &(written, string, fret, way)) in phrase.notes.iter().enumerate() {
                let beat = if self.bar == 3 {
                    waltzed(written)
                } else {
                    written
                };
                let beat = beat + 2. * (self.bar * half) as f32;
                // It is known by how it begins. In a bar of three not all of it has room.
                let forgets = i > 2 && !plain && random.share() < 0.15;
                let crowds = last.is_some_and(|(at, note)| at < written && note.beat >= beat);
                if forgets || crowds {
                    dropped = true;
                    continue;
                }
                let with = last.is_some_and(|(at, _)| at == written);
                let next = phrase.notes[i..].iter().find(|note| note.0 > written);
                let stays = next.map_or(8., |next| next.0) - written;
                let fret = fret as f32;
                let from = last
                    .filter(|(_, note)| note.string == string && !dropped)
                    .map(|(_, note)| note.fret);
                // No slide is a habit.
                let way = match (way, random.share()) {
                    (Way::Drawn(_), ..0.6) => Way::Pick,
                    (Way::Drawn(_), 0.8..) => Way::Drawn(fret - 1.),
                    _ => way,
                };
                let slurs = matches!(way, Way::Slur);
                let how = match (way, from) {
                    _ if self.glass && fret > 0. => match way {
                        Way::Drawn(from) => How::Glass(fret - from),
                        _ if slurs && from.is_some_and(|from| from != fret) => How::Slid,
                        _ => How::Glass(0.),
                    },
                    (Way::Slur, Some(from)) if from < fret => How::Hammer,
                    (Way::Slur, Some(from)) if from > fret => How::Pull,
                    (Way::Drawn(from), _) => How::Drawn(from),
                    (Way::Grace(from), _) => How::Grace(from),
                    (Way::Pick, _)
                        if !plain && fret > 1. && stays >= 1.5 && random.share() < 0.14 =>
                    {
                        How::Grace(fret - 2.)
                    }
                    _ => How::Pick,
                };
                let loud = 0.70 + 0.13 * stays.min(2.) - 0.08 * half as f32
                    + if i == leans { 0.24 } else { 0. };
                let want = Want {
                    beat: beat + if with { 0.01 } else { 0. },
                    string,
                    fret,
                    how,
                    loud: if with { 0.7 * loud } else { loud },
                    under: false,
                    palmed: false,
                    tune: !with,
                };
                wants.push(want);
                last = Some((written, want));
                dropped = false;
            }
        }
        wants
    }

    fn melody(&self, part: Part, grips: [&Grip; 4], random: &mut Random) -> Vec<Want> {
        let turns = match part {
            Part::Bare => return vec![],
            Part::Chimes => return self.chimes(random),
            Part::Low => [self.away[1], self.away[0]],
            _ => self.away,
        };
        let bars = 2. * self.bar as f32;
        let mut wants: Vec<Want> = vec![];
        let start = self.start + random.range(-0.8, 0.8);
        // One slide says enough in a line; each after it is less likely.
        let mut slides = 1.;
        let mut graces = 0.4;
        for (half, turn) in turns.into_iter().enumerate() {
            // The second half answers: it comes from elsewhere and ends sooner.
            let turns_back = half == 1 && random.share() < 0.3;
            let rises = turn[turn.len() - 1].1 > turn[0].1;
            let flip = (rises == self.sinks) != turns_back;
            let shift = if half == 1 {
                random.range(-3.5, 2.)
            } else {
                0.
            };
            for (i, &(beat, step)) in turn.iter().enumerate() {
                if i > 0 && random.share() < 0.12 {
                    continue;
                }
                let step = if flip { -step } else { step } as f32;
                let step = if i > 0 && random.share() < 0.3 {
                    step + random.range(-1.5, 1.5).round()
                } else {
                    step
                };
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
                // Only a note that lasts is worth a slide.
                let stays = turn.get(i + 1).is_none_or(|next| next.0 - turn[i].0 >= 1.5);
                let settled = half == 1 && beat >= self.bar as f32;
                let how = if low || (settled && !self.glass) {
                    How::Pick
                } else if self.glass && fret > 0 {
                    if near && stays && up != 0. && up.abs() <= 4. && random.share() < 0.8 * slides
                    {
                        How::Slid
                    } else if !stays || random.share() > 0.8 * slides {
                        How::Glass(0.)
                    } else {
                        How::Glass(
                            random.range(0.4, 2.2) * if random.share() < 0.25 { -1. } else { 1. },
                        )
                    }
                } else if near && up > 0. && up <= 3. && random.share() < 0.55 {
                    if from > 0. && stays && random.share() < 0.7 * slides {
                        How::Drawn(from)
                    } else {
                        How::Hammer
                    }
                } else if near && (-3. ..0.).contains(&up) && random.share() < 0.6 {
                    How::Pull
                } else if let Some(above) = [1, 2]
                    .into_iter()
                    .find(|up| self.in_scale(self.pitch(string, fret + up)))
                    .filter(|_| stays && random.share() < 0.25 * graces)
                {
                    How::Turn((fret + above) as f32)
                } else if fret >= 1 && random.share() < 0.28 * graces {
                    How::Grace((fret as f32 - 2.).max(0.))
                } else if fret >= 3 && stays && random.share() < 0.15 * slides {
                    How::Drawn(fret as f32 - if random.share() < 0.4 { 1. } else { 2. })
                } else {
                    How::Pick
                };
                if matches!(how, How::Grace(_) | How::Turn(_)) {
                    graces *= 0.4;
                }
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
                    palmed: false,
                    tune: true,
                });
                // Now and then another finger takes a third or a sixth below it along.
                if strong && !low && how == How::Pick && random.share() < 0.45 {
                    let below = rungs.iter().rev().find(|rung| {
                        let apart = self.pitch(string, fret) - rung.2;
                        rung.3 && rung.0 < string && rung.0 > 1 && (3..=9).contains(&apart)
                    });
                    wants.extend(below.map(|rung| Want {
                        beat: beat + 0.01,
                        string: rung.0,
                        fret: rung.1 as f32,
                        how,
                        loud: 0.62 * loud,
                        under: false,
                        palmed: false,
                        tune: false,
                    }));
                }
            }
        }
        wants
    }

    /// Two notes up the thick strings to where a pitch lies.
    fn run_up(&self, to: i8) -> Option<[(usize, i8); 2]> {
        let mut rungs: Vec<(i8, usize, i8)> = (0..3)
            .flat_map(|string| (0..5).map(move |fret| (string, fret)))
            .map(|(string, fret)| (self.pitch(string, fret), string, fret))
            .filter(|rung| (to - 5..to).contains(&rung.0) && self.in_scale(rung.0))
            .collect();
        rungs.sort_by_key(|rung| (rung.0, rung.2));
        rungs.dedup_by_key(|rung| rung.0);
        let [.., (_, a, b), (_, c, d)] = rungs[..] else {
            return None;
        };
        Some([(a, b), (c, d)])
    }

    /// Open strings touched where they divide evenly, let ring one over another.
    fn chimes(&self, random: &mut Random) -> Vec<Want> {
        let mut wants = vec![];
        let mut beat = 0.;
        for _ in 0..random.count(3, 6) {
            let string = random.count(1, 4);
            let node = [2, 3, 2, 2][random.count(0, 3)];
            let above = [0, 0, 12, 19, 24][node as usize];
            if !self.in_scale(self.pitch(string, above)) {
                continue;
            }
            wants.push(Want {
                beat,
                string,
                fret: 0.,
                how: How::Harmonic(node),
                loud: random.range(0.8, 1.05),
                under: false,
                palmed: false,
                tune: true,
            });
            beat += [0.5, 1., 1., 1.5][random.count(0, 3)];
        }
        wants
    }

    fn accompany(&self, part: Part, grips: [&Grip; 4], wants: &mut Vec<Want>, random: &mut Random) {
        let manner = &self.manner;
        let bare = part == Part::Bare;
        let keeps = random.share() < manner.thumb;
        let palms = keeps && random.share() < 0.45;
        for (bar, grip) in grips.into_iter().enumerate() {
            let begin_beat = bar * self.bar;
            let begin = begin_beat as f32;
            let ends = bar == 3;
            if part == Part::Chimes && bar < 2 {
                continue;
            }
            if matches!(part, Part::Low | Part::Returns) && !ends {
                // Two or three thin strings, brushed after the beat.
                if random.share() < 0.75 {
                    let beat = begin + (self.bar / 2) as f32 + 0.5;
                    let sings = |s: usize| {
                        let near =
                            |w: &Want| w.string == s && (-1.8..1.).contains(&(w.beat - beat));
                        wants.iter().any(near)
                    };
                    let thin = (3..6).filter(|s| grip.frets[*s] >= 0 && !sings(*s));
                    for (i, string) in thin.collect::<Vec<_>>().into_iter().enumerate() {
                        wants.push(Want {
                            beat: beat + 0.03 * i as f32,
                            string,
                            fret: grip.frets[string] as f32,
                            how: How::Pick,
                            loud: random.range(0.36, 0.5),
                            under: true,
                            palmed: false,
                            tune: false,
                        });
                    }
                }
                continue;
            }
            let [root, other] = grip.bass;
            let fret = |string: usize| grip.frets[string].max(0) as f32;
            let mut walk = vec![];
            let mut add = |beat: f32, string: usize, loud: f32, under: bool| {
                // A finger leaves the melody its string while a note of it is fresh.
                let near = |want: &Want| {
                    let gap = beat - want.beat;
                    (gap.abs() < 0.3 && (want.string == string || !under))
                        || (!under && want.string == string && (0. ..0.8).contains(&gap))
                        || (under
                            && !want.under
                            && want.string == string
                            && (-0.6..1.4).contains(&gap))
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
                        palmed: palms && under && string < 3,
                        tune: false,
                    });
                }
            };
            if ends {
                // What the line ends on is spread, and left alone.
                add(begin, root, random.range(0.34, 0.86), true);
                // Rolled, brushed with the thumb, taken all at once, or a finger at a time.
                let (each, uneven) =
                    [(0.05, 0.05), (0.018, 0.006), (0., 0.012), (0.5, 0.06)][random.count(0, 3)];
                let begin_all = random.range(0., 0.05);
                for (i, string) in (2..6)
                    .filter(|s| *s != root && grip.frets[*s] >= 0)
                    .enumerate()
                {
                    if random.share() < if bare { 0.85 } else { 0.6 } {
                        let late = each * (i + 1) as f32 + random.range(0., uneven);
                        add(
                            begin + begin_all + late,
                            string,
                            random.range(0.4, 0.68),
                            true,
                        );
                    }
                }
                continue;
            }
            if keeps || random.share() < if bar == 0 && !bare { 0.72 } else { 0.94 } {
                add(begin, root, random.range(0.36, 0.80), true);
            }
            // Now and then what lies over it is spread out after it.
            if !keeps && random.share() < 0.55 {
                let each = 0.30 * random.share().powi(2) + 0.015;
                let over = (2..6).filter(|s| *s != root && grip.frets[*s] >= 0);
                for (i, string) in over.enumerate() {
                    if random.share() < 0.75 {
                        add(
                            begin + each * (i + 1) as f32,
                            string,
                            random.range(0.26, 0.5),
                            true,
                        );
                    }
                }
            }
            if keeps {
                let next = grips[bar + 1];
                let to = self.pitch(next.bass[0], next.frets[next.bass[0]]);
                let run = self.run_up(to).filter(|_| random.share() < 0.4);
                for beat in 1..self.bar - run.is_some() as usize {
                    let (string, loud) = if beat % 2 == 1 {
                        (other, random.range(0.34, 0.50))
                    } else {
                        // It need not come back to the string it set out from.
                        let low = (0..3).filter(|s| grip.frets[*s] >= 0);
                        let low: Vec<usize> = low.collect();
                        let string = if random.share() < 0.4 {
                            *pick(&low, random)
                        } else {
                            root
                        };
                        (string, random.range(0.42, 0.62))
                    };
                    if beat % 2 == 1 && random.share() < 0.72 {
                        // A light brush over the thin strings, up as often as down.
                        let mut thin: Vec<_> = (3..6).filter(|s| grip.frets[*s] >= 0).collect();
                        if random.share() < 0.5 {
                            thin.reverse();
                        }
                        let loud = random.range(0.24, 0.48);
                        for (i, string) in thin.into_iter().enumerate() {
                            let beat = (begin_beat + beat) as f32 + 0.022 * i as f32;
                            add(beat, string, loud * random.range(0.75, 1.1), true);
                        }
                        if random.share() < 0.6 {
                            continue;
                        }
                    }
                    add(begin + beat as f32, string, loud, true);
                }
                for (i, (string, fret)) in run.into_iter().flatten().enumerate() {
                    walk.push(Want {
                        beat: begin + self.bar as f32 - 1. + 0.5 * i as f32,
                        string,
                        fret: fret as f32,
                        how: How::Pick,
                        loud: random.range(0.44, 0.58),
                        under: true,
                        palmed: palms,
                        tune: false,
                    });
                }
            } else {
                let half = begin + if self.bar == 3 { 1. } else { 2. };
                if random.share() < 0.35 + 0.6 * manner.fill {
                    add(half, other, 0.58, true);
                }
                if self.bar == 4 && random.share() < 1.1 * manner.fill - 0.35 {
                    add(begin + 3., root, 0.6, true);
                }
            }
            let inner: Vec<usize> = (2..6)
                .filter(|s| *s != root && *s != other && grip.frets[*s] >= 0)
                .collect();
            let fill = if bare {
                0.25 + 0.75 * manner.fill
            } else {
                manner.fill
            } * if keeps { 0.6 } else { 1. };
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
            // It gives way to the tune.
            walk.retain(|step| {
                !wants.iter().any(|want| {
                    !want.under && want.string == step.string && (want.beat - step.beat).abs() < 0.6
                })
            });
            wants.extend(walk);
        }
    }

    /// Where nothing is played for a while the pulse goes on under the breath: a string of the grip
    /// is barely touched.
    fn murmur(&self, grips: [&Grip; 4], wants: &mut Vec<Want>, random: &mut Random) {
        let share = 0.42 + 0.5 * self.manner.fill;
        for half in 1..6 * self.bar {
            let beat = 0.5 * half as f32;
            let grip = grips[half / (2 * self.bar)];
            let busy = |want: &Want| (-0.4..0.9).contains(&(beat - want.beat));
            let weight = if half % 2 == 0 { 1. } else { 0.45 };
            if wants.iter().any(busy) || random.share() > share * weight {
                continue;
            }
            // The thumb goes on by itself, and nobody touches a string that still sings.
            let within = if half % 2 == 0 { 0..3 } else { 2..6 };
            let sings =
                |s: usize| (wants.iter()).any(|w| w.string == s && (w.beat - beat).abs() < 2.);
            let free: Vec<usize> = within
                .filter(|s| grip.frets[*s] >= 0 && !sings(*s))
                .collect();
            if free.is_empty() {
                continue;
            }
            let string = *pick(&free, random);
            wants.push(Want {
                beat,
                string,
                fret: grip.frets[string] as f32,
                how: How::Pick,
                loud: random.range(0.17, 0.38),
                under: true,
                palmed: false,
                tune: false,
            });
        }
    }

    /// Turns what is wanted into what two hands do, and tells how long until the last of it.
    fn perform(
        &self,
        grips: [&Grip; 4],
        wants: &[Want],
        slow: f32,
        random: &mut Random,
    ) -> (Vec<Act>, f32) {
        let beats = 4 * self.bar;
        let beat_of = 60. / (slow * self.manner.pace) * random.range(0.88, 1.12);
        // No line is touched as the one before it was.
        let mood = random.range(0.88, 1.10);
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
        let wrong = (random.share() < 0.16).then(|| random.count(1, wants.len().max(2) - 1));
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
        // Where the finger that holds the melody was, and when.
        let mut led = (0_usize, 0_f32, f32::MIN);
        // Whether the last note on each string was one of the tune.
        let mut sung = [false; 6];
        let mut treads = 0.45;
        // When a string was last heard under a finger that went along it, and how long the hand thought
        // about the last note of the melody.
        let mut scraped = f32::MIN;
        let mut thought = (-1., 0.);
        // Squeaks, like slides, are heard once and then hardly.
        let mut squeaks = random.range(0.2, 1.);
        // Where along the strings each part is plucked in this line, and how softly: that of the
        // tune, and that of the thumb.
        let lies = [
            [random.range(0.10, 0.24), random.range(0.25, 0.55)],
            [random.range(0.12, 0.30), random.range(0.20, 0.60)],
        ];
        let mut touch = lies;
        for (i, want) in wants.iter().enumerate() {
            let within = ((want.beat / self.bar as f32) as usize).min(3);
            let mut at = when(want.beat) + 0.014 * (random.noise() + random.noise());
            at += if want.under {
                -random.range(0., 0.014)
            } else {
                random.range(0., 0.022)
            };
            // It thinks before a note, now and then.
            // The change of grip does not wait for it, and two notes at once are one thought.
            let ready = at;
            if !want.under {
                let thinks = random.share() < 0.12;
                let long = random.range(0.04, 0.17) * beat_of;
                if want.beat - thought.0 > 0.02 {
                    thought = (want.beat, if thinks { long } else { 0. });
                }
                at += thought.1;
            }
            if within != bar {
                let next = grips[within].frets;
                let rubbed = change(
                    next,
                    ready,
                    &wants[i..],
                    &mut held,
                    &mut struck,
                    squeaks,
                    &mut acts,
                    random,
                );
                if rubbed {
                    squeaks *= 0.3;
                    scraped = at;
                }
                bar = within;
            }
            let wrong = wrong == Some(i);
            if wrong && random.share() < 0.4 {
                at += random.range(0.03, 0.09);
            }
            at = at.max(struck[want.string] + 0.06);
            let even = if want.tune {
                (0.72, 1.18)
            } else {
                (0.52, 1.24)
            };
            let hard = mood * self.manner.loud * want.loud * random.range(even.0, even.1);
            // The thin end of the thin strings is taken with care.
            let high = self.pitch(want.string, want.fret as i8) as f32;
            let hard = hard * (1. - 0.3 * ((high - 62.) / 10.).clamp(0., 1.));
            // Of two notes in a row the second is as often as not an afterthought, off the soft of the
            // finger, and nothing is struck as hard as it might be.
            let follows = !want.under && (0.1..1.1).contains(&(at - led.2));
            let tender = follows && random.share() < 0.55;
            let hard = if tender {
                hard * random.range(0.55, 0.8)
            } else {
                hard.min(0.55 + 0.4 * (hard - 0.55))
            };
            let string = want.string;
            // The thumb stops the string it leaves, or a finger comes up off the last note, though
            // often enough it is let ring.
            let thumb = string < 3;
            let hand = (want.under || thumb) as usize;
            let plays = if want.under { thumb } else { want.tune };
            if let Some(left) = last[hand].filter(|left| plays && *left != string) {
                let goes_on = wants[i..].iter().find(|want| want.string == left);
                let still = want.beat < 3. * self.bar as f32
                    && struck[left] > at - 4.
                    && !goes_on.is_some_and(|want| want.how.goes_on());
                // A low tune is let ring as it asks, and kept short as it answers.
                let answers = want.beat >= 2. * self.bar as f32;
                let (its_own, stops) = match (want.under, thumb) {
                    (true, _) => (!sung[left], 0.7),
                    (false, true) => (true, if answers { 0.75 } else { 0.15 }),
                    (false, false) => (sung[left] && held[left] > 0., 0.6),
                };
                if still && its_own && random.share() < stops {
                    // The thumb takes its time. The finger is wanted elsewhere.
                    let (ahead, over, loud) = if thumb {
                        let over = random.range(0.06, 0.8) * random.range(0.4, 1.);
                        (random.range(-0.03, 0.09), over, hard)
                    } else {
                        let ahead = random
                            .range(0.02, 0.30)
                            .min(0.5 * (at - struck[left]).max(0.));
                        (ahead, random.range(0.05, 0.20), 1.6 * hard)
                    };
                    acts.push(Act {
                        at: at - ahead,
                        string: left,
                        deed: Deed::Lift { over, loud },
                    });
                }
            }
            if plays {
                last[hand] = Some(string);
            }
            let mut push = |at: f32, deed: Deed| acts.push(Act { at, string, deed });
            // A finger stills the string before it is held anywhere else.
            let first = match want.how {
                How::Drawn(from) | How::Grace(from) => from,
                How::Glass(below) => (want.fret - below).max(0.),
                _ => want.fret,
            };

            let rang = at - struck[string];
            let on = |from: f32| sung[string] && held[string] == from && rang <= 1.2;
            let slides = matches!(want.how, How::Drawn(from) if on(from));
            let plants = rang < 4. && random.share() < 0.6;
            let anew = !slides && !matches!(want.how, How::Hammer | How::Pull | How::Slid);
            if anew && ((first != held[string] && rang < 8.) || plants) {
                // It comes to rest on it, sooner or later, and is heard to where it still rings.
                let over = random.range(0.035, 0.10).min(0.35 * rang);
                let early = if plants {
                    random.range(0.08, 0.36).min(0.4 * rang)
                } else {
                    0.
                };
                let loud = hard * random.range(0.2, 1.2);
                push(at - 0.02 - over - early, Deed::Lift { over, loud });
            }
            // The hand wanders over the strings and turns, but does not leap about.
            let [place, flesh] = &mut touch[hand];
            *place += 0.2 * (lies[hand][0] + 0.10 * random.noise() - *place);
            *flesh += 0.2 * (lies[hand][1] + 0.45 * random.noise() - *flesh);
            let (place, flesh) = (*place, *flesh);
            let pluck = Pluck {
                hard,
                place: (place + 0.02 * random.noise()).clamp(0.05, 0.40)
                    - 0.03 * (self.manner.bright - 0.5),
                flesh: (flesh
                    + 0.10 * random.noise()
                    + if tender { 0.2 } else { 0. }
                    + 0.3 * ((high - 62.) / 12.).clamp(0., 1.)
                    + if want.under {
                        0.
                    } else {
                        FINGERS[string % 3] - 0.4
                    })
                .clamp(0., 1.),
                node: 1,
                choked: if wrong {
                    random.range(0.15, 0.36)
                } else if want.palmed {
                    random.range(0.08, 0.32)
                } else {
                    0.
                },
            };
            match want.how {
                How::Pick => {
                    push(at - 0.02, Deed::Stop { fret: want.fret });
                    push(at, Deed::Pluck(pluck));
                }
                How::Harmonic(node) => {
                    push(at - 0.02, Deed::Stop { fret: 0. });
                    push(
                        at,
                        Deed::Pluck(Pluck {
                            node,
                            place: random.range(0.12, 0.2),
                            flesh: 0.5,
                            hard: 0.85 * hard,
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
                            hard: (0.6 * hard).max(1.1 * FAINT),
                        },
                    );
                }
                How::Drawn(from) => {
                    let over = 0.07 * 10_f32.powf(random.range(0., 0.7));
                    if !slides {
                        push(at - 0.02, Deed::Stop { fret: from });
                        push(at, Deed::Pluck(pluck));
                        at += random.range(0.05, 0.10);
                    }
                    push(
                        at,
                        Deed::Glide {
                            fret: want.fret,
                            over,
                            squeak: 0.05 * hard * random.share(),
                            glass: false,
                        },
                    );
                    // It is there when the slide is over.
                    at += over;
                }
                How::Grace(from) => {
                    push(at - 0.02, Deed::Stop { fret: from });
                    push(at, Deed::Pluck(pluck));
                    let fret = want.fret;
                    let hard = 0.8 * hard;
                    at += random.range(0.075, 0.14);
                    push(at, Deed::Hammer { fret, hard });
                }
                How::Turn(above) => {
                    push(at - 0.02, Deed::Stop { fret: want.fret });
                    push(at, Deed::Pluck(pluck));
                    let up = at + random.range(0.08, 0.24);
                    let hard = (hard * random.range(0.35, 0.6)).max(1.1 * FAINT);
                    push(up, Deed::Hammer { fret: above, hard });
                    let fret = want.fret;
                    at = up + random.range(0.06, 0.22);
                    push(at, Deed::Pull { fret, hard });
                }
                How::Glass(below) => {
                    let over = random.range(0.07, 0.26);
                    push(
                        at - 0.03,
                        Deed::Stop {
                            fret: (want.fret - below).max(0.),
                        },
                    );
                    push(at, Deed::Pluck(pluck));
                    push(
                        at + 0.02,
                        Deed::Glide {
                            fret: want.fret + random.range(-0.06, 0.04),
                            over,
                            squeak: 0.05 * hard * random.share().powi(2),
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
                    at += 0.02 + over;
                }
                How::Slid => {
                    let over = random.range(0.10, 0.28);
                    push(
                        at - 0.4 * over,
                        Deed::Glide {
                            fret: want.fret + random.range(-0.06, 0.05),
                            over,
                            squeak: 0.05 * hard * random.share().powi(2),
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
                    at += 0.6 * over;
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
                && random.share() < 0.55
            {
                push(
                    at + 0.25,
                    Deed::Shake {
                        cents: random.range(4., 22.),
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
            if !want.under && want.fret > 0. {
                // The hand is heard on its way when it has far to go.
                let (from, fret, when) = led;
                let far = (want.fret - fret).abs();
                let mut later = wants[i..].iter().filter(|want| want.string == from);
                let goes_on = later.next().is_some_and(|want| want.how.goes_on());
                let ringing = (0.5..3.).contains(&(at - when)) && struck[from] <= when;
                let heard = from < 4 && ringing && at - scraped > 3.;
                if fret > 0. && !goes_on && far >= 2. && heard && random.share() < treads {
                    treads *= 0.3;
                    scraped = at;
                    // It sets out while the note it leaves still sounds, and is there in good time.
                    let over = random.range(0.12, 0.20 + 0.04 * far).min(0.4 * (at - when));
                    let begins = at - over - random.range(0.02, 0.09);
                    let begins = begins.max(when + 0.26);
                    struck[from] = f32::MIN;
                    let (string, loud) =
                        (from, (self.manner.loud * random.range(0.12, 0.26)).powi(2));
                    let quiets = Deed::Lift {
                        over: 2. * over,
                        loud: 0.,
                    };
                    acts.push(Act {
                        at: begins,
                        string,
                        deed: quiets,
                    });
                    let deed = Deed::Rub {
                        from: fret,
                        to: want.fret,
                        over,
                        loud,
                    };
                    acts.push(Act {
                        at: begins,
                        string,
                        deed,
                    });
                }
                led = (string, want.fret, at);
            }
            held[string] = want.fret;
            struck[string] = at;
            sung[string] = want.tune;
        }
        settle(&mut acts);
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
    struck: &mut [f32; 6],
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
            .find(|want| want.string == string)
            .is_some_and(|want| want.how.goes_on());
        if fret == held[string] || goes_on {
            continue;
        }
        // What is about to be plucked is not given away.
        let soon = coming
            .iter()
            .take_while(|want| want.beat < coming[0].beat + 1.)
            .any(|want| want.string == string);
        let ahead = random.range(0.03, 0.20);
        // A note that was only just struck keeps its finger until the string is needed.
        if at - ahead < struck[string] + 0.25 {
            continue;
        }
        let rings = at - ahead < struck[string] + 2.;
        let mut push = |deed: Deed| {
            acts.push(Act {
                at: at - ahead,
                string,
                deed,
            })
        };
        // A string sounds a little of itself when a finger leaves it, and when one comes down.
        if fret < held[string] && !soon && random.share() < 0.5 {
            let hard = random.range(0.015, FAINT);
            push(Deed::Pull { fret, hard });
        } else if fret > held[string] && !soon && random.share() < 0.5 {
            let hard = random.range(0.015, 0.05);
            push(Deed::Hammer { fret, hard });
        } else if held[string] > 0. && struck[string] > f32::MIN {
            push(Deed::Lift {
                over: random.range(0.05, 0.16),
                loud: random.range(0.1, 0.4),
            });
            struck[string] = f32::MIN;
        } else if struck[string] > f32::MIN {
            // An open string that rings is stilled before it is stopped.
            push(Deed::Lift {
                over: 0.05,
                loud: 0.,
            });
            struck[string] = f32::MIN;
        }
        // Skin drags along a wound string when the finger stays on it.
        let drags = held[string] > 0. && fret > 0. && string < 4 && rings;
        if drags && !rubbed && random.share() < 0.45 {
            rubbed = true;
            push(Deed::Rub {
                from: held[string],
                to: fret,
                over: (ahead * random.range(0.4, 1.3)).max(0.09),
                loud: squeaks * random.range(0.10, 0.22).powi(2) + 0.002,
            });
        }
        held[string] = fret;
    }
    rubbed
}

/// How hard a string sounds, at most, when a finger only leaves it or comes down on the way to a grip.
pub const FAINT: f32 = 0.06;

/// When an act sounds a note, and until when it is still on its way there.
pub fn sounds(act: &Act) -> Option<(f32, f32)> {
    match act.deed {
        Deed::Pluck(_) => Some((act.at, act.at)),
        Deed::Hammer { hard, .. } | Deed::Pull { hard, .. } if hard > FAINT => {
            Some((act.at, act.at))
        }
        Deed::Glide { over, .. } => Some((act.at, act.at + over)),
        _ => None,
    }
}

/// No finger comes to rest on a string that has only just sounded a note or is still on its way to
/// one, unless to strike it again.
fn settle(acts: &mut Vec<Act>) {
    let notes: Vec<Act> = acts
        .iter()
        .filter(|act| sounds(act).is_some())
        .copied()
        .collect();
    acts.retain(|act| {
        let mut on = notes.iter().filter(|note| note.string == act.string);
        let fresh =
            |note: &Act| sounds(note).is_some_and(|(from, to)| (from..to + 0.25).contains(&act.at));
        let again = |note: &Act| {
            matches!(note.deed, Deed::Pluck(_)) && (0. ..0.2).contains(&(note.at - act.at))
        };
        let rests = matches!(act.deed, Deed::Lift { .. });
        !rests || on.clone().any(again) || !on.any(fresh)
    });
}

/// How soft each of the three fingers is that pluck.
const FINGERS: [f32; 3] = [0.50, 0.32, 0.42];
/// Seconds before the first note, for the hands to settle, and after the last beat, to ring.
const LEAD: f32 = 1.1;
const RING: f32 = 7.;

/// A finger finds its string, or a palm turns on the wood, on the way from one note to the next and
/// as softly as that is played. The rests are left alone.
fn fidget(acts: &mut Vec<Act>, random: &mut Random) {
    let mut struck: Vec<(f32, f32, usize)> = acts
        .iter()
        .filter_map(|act| match act.deed {
            Deed::Pluck(pluck) => Some((act.at, pluck.hard, act.string)),
            _ => None,
        })
        .collect();
    struck.sort_by(|a, b| a.0.total_cmp(&b.0));
    for pair in struck.windows(2) {
        let (gap, (at, hard, string)) = (pair[1].0 - pair[0].0, pair[1]);
        if (0.25..1.2).contains(&gap) && random.share() < 0.4 {
            let loud = 0.025 * hard * 10_f32.powf(random.range(-0.8, 0.3));
            acts.push(Act {
                at: at - gap * random.range(0.15, 0.7),
                string,
                deed: Deed::Stir { loud },
            });
        }
    }
}

/// When the next line begins, the hand takes itself off the strings it needs.
fn hush(line: &mut Line, at: f32, random: &mut Random) {
    for string in 0..6 {
        // One finger after another, the last of them only just before the first note.
        let at = at + LEAD * random.range(0.25, 1.) - 0.1;
        if at + 0.8 < line.lasting {
            let over = random.range(0.25, 0.9);
            // It is heard only where the string still rings.
            let rings = line.acts.iter().any(|act| {
                act.string == string
                    && matches!(act.deed, Deed::Pluck(_))
                    && (0. ..3.).contains(&(at - act.at))
            });
            let loud = if rings {
                0.3 * random.share().powi(2)
            } else {
                0.
            };
            let deed = Deed::Lift { over, loud };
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

fn pick<'a, T>(from: &'a [T], random: &mut Random) -> &'a T {
    &from[random.count(0, from.len() - 1)]
}
