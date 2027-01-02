//! What the reed and the steel play, and when. A passage has one tune. The reed tries the start of
//! it again and again, and the steel answers late or not at all. Once it does not come late.
pub mod reed;
mod room;
pub mod steel;
mod tunes;

use crate::synth::{ears, rounded, Random};
use crate::washday_state::{Passage, PASSAGE};
use reed::{breath, leans, spent, Fails, Key};
use room::Room;
use steel::{Move, Pluck, Shake, Thumb};
use tunes::{Tune, TUNES};

/// One thing one of them plays.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// The reed climbs until the air is gone.
    Climb,
    /// The one before it is carried. It is pumped up once more and breaks off.
    Breaks,
    /// It gives out as well, and is answered there and then.
    Goes,
    Answer,
    /// The steel takes the note before the reed is done with it.
    Carry,
    /// The reed with both hands.
    Verse,
    /// The left hand's share of that, with nobody to sing to it.
    Waits,
    /// The steel for itself.
    Muse,
    /// The steel for itself, and the reed holds a chord under it.
    Under,
    /// What the left hand waited with, and the steel sings to it.
    Sung,
}

pub struct Take {
    /// Seconds of the epoch.
    pub begins: f64,
    pub lasting: f32,
    pub kind: Kind,
    reed: Option<reed::Part>,
    steel: Option<steel::Part>,
}

#[derive(Clone, Copy)]
enum Turn {
    Tries {
        answered: bool,
    },
    Verse,
    Waits,
    Muse,
    /// The steel has an answer when nothing has been asked.
    Alone,
    /// The last that the reed tries before it is carried.
    Breaks,
}
/// How a passage may go before the gust. It begins with the two of them missing one another.
const ORDERS: [[Turn; 7]; 3] = {
    use Turn::{Alone, Breaks, Muse, Verse, Waits};
    const A: Turn = Turn::Tries { answered: true };
    const N: Turn = Turn::Tries { answered: false };
    [
        [A, N, Muse, Verse, Waits, Alone, Breaks],
        [A, Muse, Verse, N, Waits, Alone, Breaks],
        [A, Muse, N, Verse, Waits, Alone, Breaks],
    ]
};

/// How the reed goes about a climb.
struct Climbs {
    /// Which of the tune's ways up.
    way: usize,
    /// Seconds on the note it ends on.
    struggles: f32,
    loud: f32,
    keeps: bool,
    fails: Fails,
    /// It does not get as far as the top.
    short: bool,
}

/// Before the first sound of a take.
const LEAD: f32 = 0.4;
/// Seconds before the reed gives out at which the glass is on its note.
const MEETS: f32 = 0.85;

fn number(text: &str) -> f32 {
    text.parse()
        .unwrap_or_else(|_| panic!("{text:?} is no number"))
}
fn notes(line: &str) -> impl Iterator<Item = (Option<f32>, f32)> + '_ {
    line.split(' ').map(|word| {
        let (note, lasts) = word.split_once(':').unwrap();
        ((note != ".").then(|| number(note)), number(lasts))
    })
}
fn lasts(line: &str) -> f32 {
    notes(line).map(|(_, lasts)| lasts).sum()
}

/// Presses keys for a line from a moment on, each a hair after the last is let go. Gives when it ends.
fn press(
    keys: &mut Vec<Key>,
    line: &str,
    (from, home, open): (f32, f32, f32),
    pace: &[f32],
    random: &mut Random,
) -> f32 {
    let whole = lasts(line);
    let (mut at, mut gone) = (from, 0.);
    for (i, (note, lasts)) in notes(line).enumerate() {
        let own = lasts * pace[i % pace.len()];
        if let Some(note) = note {
            keys.push(Key {
                at: at + random.range(-0.012, 0.018),
                until: at + own + random.range(0.05, 0.13),
                note: home + note,
                open: open * leans(gone / whole) * random.range(0.94, 1.04),
            });
        }
        gone += lasts;
        at += own;
    }
    at
}

fn strays(random: &mut Random) -> Vec<f32> {
    let broad = random.range(0.94, 1.1);
    (0..7).map(|_| broad * random.range(0.9, 1.12)).collect()
}

/// Reads what the steel does. The first pluck is at `from`. It takes its own time unless it is given one.
fn bends(
    line: &str,
    (from, home, loud): (f32, f32, f32),
    (tune, shift): (&Tune, f32),
    time: Option<f32>,
    random: &mut Random,
) -> steel::Part {
    let mut part = steel::Part {
        starts: 0.,
        moves: vec![],
        plucks: vec![],
        lets_up: vec![],
        shakes: vec![],
        thumbs: vec![],
        tuning: tune.tuning.map(|note| note + shift),
        lasting: 0.,
        seed: (random.share() * 1e6) as u32,
    };
    let broad = random.range(0.95, 1.1);
    let mut at = from;
    let mut place = None;
    for word in line.split(' ') {
        let (word, hard) = match word.split_once('*') {
            Some((word, hard)) => (word, number(hard)),
            None => (word, 0.3),
        };
        let (mut what, lasts) = word.split_once(':').unwrap();
        let lasts = number(lasts) * time.unwrap_or_else(|| broad * random.range(0.93, 1.1));
        let hard = hard * loud * random.range(0.88, 1.12);
        if let Some((string, rest)) = what.split_once('/') {
            part.thumbs.push(Thumb {
                at: at - random.range(0., 0.035),
                string: string.parse().unwrap(),
                hard: 0.8 * hard,
            });
            what = rest;
        }
        if what != "." {
            let tied = what.starts_with('(');
            let shakes = what.ends_with('~');
            let what = what.trim_start_matches('(').trim_end_matches('~');
            let slow = what.contains(">>");
            let mut stops = what
                .split('>')
                .filter(|stop| !stop.is_empty())
                .map(|stop| home + number(stop));
            let mut first = stops.next().unwrap();
            let next = stops.clone().next().unwrap_or(first);
            // The glass need not come all the way each time. A long way up it never does, for that would
            // be a whoop.
            if !tied
                && !slow
                && (next - first).abs() >= 2.
                && (random.share() < 0.8 || next > first)
            {
                first = next - random.range(0.4, 0.9) * (next - first).signum();
            }
            match place {
                None => part.starts = first,
                Some(place) if place != first => {
                    let over = if tied {
                        0.14 + 0.045 * f32::abs(first - place)
                    } else {
                        0.055
                    };
                    let ahead = if tied { 0. } else { 0.06 };
                    part.moves.push(Move {
                        at: at - ahead,
                        over,
                        to: first,
                    });
                }
                _ => {}
            }
            if !tied {
                part.plucks.push(Pluck {
                    at,
                    hard,
                    keen: hard * random.range(0.55, 1.6),
                });
            }
            let (mut ready, mut last) = (at, first);
            for stop in stops {
                let way = f32::abs(stop - last);
                let (waits, over) = if slow {
                    (0.16 * lasts, (0.42 * lasts).max(0.5))
                } else {
                    (
                        random.range(0.03, 0.16),
                        (0.30 + 0.06 * way) * random.range(0.9, 1.3),
                    )
                };
                part.moves.push(Move {
                    at: ready + waits,
                    over,
                    to: stop,
                });
                ready += waits + over;
                last = stop;
            }
            // Some of what may be shaken is left to ring, and most of the rest only sways at the end.
            let sways = random.share();
            if shakes && sways > 0.3 {
                let (waits, cents) = if sways > 0.72 {
                    (random.range(0.5, 0.9), random.range(11., 18.))
                } else {
                    (random.range(0.7, 1.2), random.range(7., 12.))
                };
                part.shakes.push(Shake {
                    at: ready + waits,
                    until: at + lasts,
                    cents,
                });
            }
            place = Some(last);
        }
        at += lasts;
    }
    part.lasting = at + 3.2;
    part
}

/// A voice of the reed's as the steel has it: it slides where the step is small, and shakes what is long.
fn sung(voice: &str) -> String {
    let mut before: Option<f32> = None;
    let words = notes(voice).map(|(note, lasts)| {
        let note = note.expect("a voice that is sung does not rest");
        let tied =
            before.is_some_and(|before| (1. ..=2.).contains(&(note - before).abs()) && lasts < 2.);
        before = Some(note);
        let (tie, shake) = (
            if tied { "(" } else { "" },
            if lasts > 1.7 { "~" } else { "" },
        );
        format!("{tie}{note}{shake}:{lasts}*.36")
    });
    words.collect::<Vec<_>>().join(" ")
}

/// What is played in a passage, in order.
pub fn takes(passage: &Passage) -> Vec<Take> {
    let mut random = Random::new(passage.number as u32 ^ 0x0dd5);
    let tune = &TUNES[passage.tune];
    let shift = passage.shift as f32;
    let home = tune.home as f32 + shift;
    let begins = passage.begins();
    let mut takes: Vec<Take> = vec![];
    let mut way = random.count(0, tune.climbs.len() - 1);
    let mut said = random.count(0, tune.answers.len() - 1);
    let mut muse = random.count(0, tune.muses.len() - 1);

    // The reed climbs, and gives out at a moment of the epoch.
    // And how many seconds into it the air is out.
    let climb = |at: f64, kind: Kind, how: Climbs, random: &mut Random| {
        let Climbs {
            way,
            struggles,
            loud,
            keeps,
            fails,
            short,
        } = how;
        let line = tune.climbs[way % tune.climbs.len()];
        let pace = strays(random);
        let mut keys = vec![];
        let (mut body, mut top) = line.rsplit_once(' ').unwrap();
        if short {
            (body, top) = body.rsplit_once(' ').unwrap();
        }
        let ends = press(&mut keys, body, (LEAD, home, 0.92), &pace, random);
        let out = ends + struggles;
        // Some notes on the way are kept, and the chord they come to goes with the rest of it.
        if keeps {
            let sits = |note: f32| [0., 3., 4., 7.].contains(&(note - home).rem_euclid(12.));
            let mut kept = vec![];
            for key in &mut keys {
                if sits(key.note)
                    && !kept.contains(&key.note)
                    && key.note < home + 12.
                    && kept.len() < 2
                {
                    kept.push(key.note);
                    key.until = out - random.range(0.1, 0.5);
                    key.open *= 0.62;
                }
            }
        }
        let note = home + notes(top).next().unwrap().0.unwrap();
        keys.push(Key {
            at: ends,
            until: out + 1.5,
            note,
            open: 1.,
        });
        keys.push(Key {
            at: LEAD - 0.05,
            until: out - random.range(0.5, 1.1),
            note: home + number(tune.under),
            open: 0.55,
        });
        let pushes = spent(LEAD, out, loud, fails, random);
        let take = Take {
            begins: at - LEAD as f64,
            lasting: out + 2.6,
            kind,
            reed: Some(reed::Part {
                keys,
                pushes,
                tires: (out - 3.5).max(LEAD + 0.3)..out + 2.2,
                chokes: match how.fails {
                    Fails::Rising => out - 0.10,
                    Fails::Held => out + 0.45,
                    _ => f32::INFINITY,
                },
                lasting: out + 2.2,
                seed: random.count(1, 1 << 20) as u32,
            }),
            steel: None,
        };
        (take, out)
    };
    let pluck = |at: f64, line: &str, loud: f32, kind: Kind, random: &mut Random| {
        let part = bends(line, (LEAD, home, loud), (tune, shift), None, random);
        Take {
            begins: at - LEAD as f64,
            lasting: part.lasting,
            kind,
            reed: None,
            steel: Some(part),
        }
    };
    let mut answer = |at: f64, random: &mut Random| {
        said += 1;
        pluck(
            at,
            tune.answers[said % tune.answers.len()],
            random.range(0.85, 1.05),
            Kind::Answer,
            random,
        )
    };
    let verse = |at: f64, kind: Kind, random: &mut Random| {
        let (mut keys, mut pushes) = (vec![], vec![]);
        let mut from = LEAD;
        let mut steel: Option<steel::Part> = None;
        for voices in tune.verse {
            let pace = strays(random)[0];
            let mut ends = from;
            let silent = (kind != Kind::Verse) as usize;
            for (voice, open) in voices
                .iter()
                .zip(if silent > 0 {
                    [0., 0.66, 0.74]
                } else {
                    [0.85, 0.5, 0.6]
                })
                .skip(silent)
            {
                ends = press(&mut keys, voice, (from, home, open), &[pace], random);
            }
            if kind == Kind::Sung {
                // Behind the beat, as a singer is.
                let from = from + random.range(0.05, 0.16);
                let part = bends(
                    &sung(voices[0]),
                    (from, home, 0.95),
                    (tune, shift),
                    Some(pace),
                    random,
                );
                match &mut steel {
                    None => steel = Some(part),
                    Some(sings) => sings.then(part, from),
                }
            }
            pushes.extend(breath(from, ends, if silent > 0 { 0.66 } else { 0.82 }));
            from = ends + random.range(0.9, 1.5);
        }
        Take {
            begins: at - LEAD as f64,
            lasting: steel.as_ref().map_or(from + 1., |part| part.lasting),
            kind,
            reed: Some(reed::Part {
                keys,
                pushes,
                tires: 0. ..0.,
                chokes: f32::INFINITY,
                lasting: from + 0.6,
                seed: random.count(1, 1 << 20) as u32,
            }),
            steel,
        }
    };

    // The low note and its fifth, breathed anew every few seconds.
    let under = |at: f64, line: &str, random: &mut Random| {
        let mut take = pluck(at, line, 0.95, Kind::Under, random);
        let low = if home < 60. { home } else { home - 12. };
        let (mut keys, mut pushes, mut from) = (vec![], vec![], LEAD - 0.1);
        while from < take.lasting - 7. {
            let until = (from + random.range(5.5, 8.)).min(take.lasting - 2.5);
            for (note, open) in [(low, 0.6), (low + 7., 0.5)] {
                keys.push(Key {
                    at: from + random.range(0., 0.12),
                    until: until + 0.3,
                    note,
                    open,
                });
            }
            pushes.extend(breath(from, until, 0.6));
            from = until + random.range(0.8, 1.3);
        }
        take.reed = Some(reed::Part {
            keys,
            pushes,
            tires: 0. ..0.,
            chokes: f32::INFINITY,
            lasting: take.lasting,
            seed: random.count(1, 1 << 20) as u32,
        });
        take
    };

    // Before that one nothing is played for a while.
    let last = passage.carried - 36.;
    let mut turns = vec![];
    let mut at = begins + random.range(8., 14.) as f64;
    for turn in ORDERS[random.count(0, ORDERS.len() - 1)] {
        // Whatever there is no longer time for is left out, but not the last.
        let keeps = if matches!(turn, Turn::Breaks) {
            0.
        } else {
            26.
        };
        let (room, first) = (last - keeps - at, takes.len());
        match turn {
            Turn::Tries { answered } if room > 24. => {
                // It does not give up by itself: what it has is taken from it.
                let (fails, struggles) = if random.share() < 0.55 {
                    (Fails::Twice, random.range(2.1, 3.))
                } else {
                    (Fails::AtOnce, random.range(0.8, 1.7))
                };
                let how = Climbs {
                    way,
                    struggles,
                    loud: random.range(0.70, 1.02),
                    keeps: random.share() < 0.5,
                    fails,
                    // Where it means to go has to have been heard before it does not get there.
                    short: takes.len() > 2 && random.share() < 0.2,
                };
                let (take, out) = climb(at, Kind::Climb, how, &mut random);
                way += 1;
                let out = take.begins + out as f64;
                takes.push(take);
                at = out + 2.;
                if answered {
                    // Too late, and by a different while each time.
                    let late = if random.share() < 0.6 {
                        random.range(1.9, 3.4)
                    } else {
                        random.range(4.5, 8.)
                    };
                    let take = answer(out + late as f64, &mut random);
                    at = take.begins + take.lasting as f64;
                    takes.push(take);
                }
            }
            Turn::Verse if room > 48. => {
                let take = verse(at, Kind::Verse, &mut random);
                at = take.begins + take.lasting as f64;
                takes.push(take);
                let take = answer(at + random.range(2.6, 6.) as f64, &mut random);
                at = take.begins + take.lasting as f64;
                takes.push(take);
            }
            Turn::Waits if room > 34. => {
                let take = verse(at, Kind::Waits, &mut random);
                at = take.begins + take.lasting as f64;
                takes.push(take);
            }
            Turn::Alone if room > 14. => {
                let take = answer(at, &mut random);
                at = take.begins + take.lasting as f64;
                takes.push(take);
            }
            Turn::Muse if room > 46. => {
                let line = tune.muses[muse % tune.muses.len()];
                muse += 1;
                let take = pluck(at, line, random.range(0.9, 1.05), Kind::Muse, &mut random);
                at = take.begins + take.lasting as f64;
                takes.push(take);
            }
            Turn::Breaks => {
                let how = Climbs {
                    way,
                    struggles: random.range(3., 3.5),
                    loud: 1.,
                    keeps: false,
                    fails: Fails::Rising,
                    short: false,
                };
                way += 1;
                let (take, _) = climb(at, Kind::Breaks, how, &mut random);
                at = take.begins + take.lasting as f64;
                takes.push(take);
            }
            _ => continue,
        }
        turns.push(first..takes.len());
        at += random.range(11., 25.) as f64;
    }
    // What is left over goes into the rests, and they grow longer.
    let over = takes
        .last()
        .map_or(0., |take| last - take.begins - take.lasting as f64)
        .max(0.);
    for (i, turn) in turns.iter().enumerate() {
        let along = i as f64 / (turns.len() - 1).max(1) as f64;
        for take in &mut takes[turn.clone()] {
            take.begins += over * along * (0.6 + 0.4 * along);
        }
    }

    // The one that is carried.
    let (mut take, out) = climb(
        passage.carried,
        Kind::Carry,
        Climbs {
            way: 0,
            struggles: 2.7,
            loud: 1.,
            keeps: false,
            fails: Fails::Held,
            short: false,
        },
        &mut random,
    );
    take.begins = passage.carried - out as f64;
    let mut part = bends(
        tune.carries,
        (out - MEETS, home, 1.4),
        (tune, shift),
        None,
        &mut random,
    );
    // Its first note is plucked softly under the reed's, comes up from below into what is left
    // of the reed's, and is still there when that catches and breaks off.
    let note = part.starts;
    part.starts = note - 2.3;
    let begins_to = out - MEETS - 0.75;
    part.plucks[0].at = begins_to;
    part.plucks[0].keen = 1.1;
    part.moves.insert(
        0,
        Move {
            at: begins_to + 0.1,
            over: 0.65,
            to: note - 0.13,
        },
    );
    part.moves.insert(
        1,
        Move {
            at: out - MEETS + 0.25,
            over: 0.35,
            to: note,
        },
    );
    let fades = part.plucks[1].at;
    for pluck in &mut part.plucks[1..] {
        pluck.hard *= 0.45;
        pluck.keen *= 0.4;
    }
    for thumb in &mut part.thumbs {
        thumb.hard *= 0.6;
    }
    part.lets_up = vec![
        (begins_to - 0.02, 0.),
        (begins_to, 0.62),
        (begins_to + 0.25, 0.68),
        (begins_to + 0.7, 1.15),
        (out - 0.4, 1.),
        (out + 0.8, 1.8),
        (out + 2.4, 3.2),
        (fades - 0.5, 4.5),
        (fades - 0.03, 1.),
    ];
    take.lasting = part.lasting;
    take.steel = Some(part);
    let over = take.begins + take.lasting as f64;
    takes.push(take);

    // Afterwards the reed has its breath back, and somebody to play for.
    let mut at = over + random.range(11., 17.) as f64;
    for i in 0.. {
        let room = begins + PASSAGE - at;
        if i == 0 {
            takes.push(verse(at, Kind::Sung, &mut random));
        } else if i % 2 == 1 && room > 40. {
            let how = Climbs {
                way,
                struggles: random.range(1.5, 2.1),
                loud: 0.72,
                keeps: true,
                fails: Fails::Slowly,
                short: false,
            };
            way += 1;
            let (take, out) = climb(at, Kind::Goes, how, &mut random);
            let out = take.begins + out as f64;
            takes.push(take);
            takes.push(answer(out + random.range(0.2, 0.5) as f64, &mut random));
        } else if i % 2 == 0 && room > 38. {
            let line = tune.muses[muse % tune.muses.len()];
            muse += 1;
            takes.push(under(at, line, &mut random));
        } else {
            break;
        }
        let last = &takes[takes.len() - 1];
        at = last.begins + last.lasting as f64 + random.range(14., 26.) as f64;
    }
    takes
}

/// The first take to begin after a second of the epoch.
pub fn next(after: f64) -> Take {
    let mut passage = Passage::at(after);
    loop {
        if let Some(take) = takes(&passage).into_iter().find(|take| take.begins > after) {
            return take;
        }
        passage = Passage::of(passage.number + 1);
    }
}

/// The reed stands close and to the left, the steel farther off and to the right.
const REED: (f32, f32) = (0.145, -0.34);
const STEEL: (f32, f32) = (0.745, 0.34);
const CEILING: f32 = 0.6;

impl Take {
    pub async fn frames(&self, rate: f32) -> Vec<[f32; 2]> {
        let mut frames = vec![[0.; 2]; (self.lasting * rate) as usize];
        if let Some(part) = &self.reed {
            let mono = reed::play(part, rate).await;
            let mut room = Room::new(0.24, 1.2, rate);
            let [left, right] = ears(REED.1);
            for (i, frame) in frames.iter_mut().enumerate() {
                if i % 4096 == 0 {
                    crate::rest::rest().await;
                }
                let x = REED.0 * mono.get(i).copied().unwrap_or(0.);
                let back = room.back(x);
                frame[0] += x * left + back[0];
                frame[1] += x * right + back[1];
            }
        }
        if let Some(part) = &self.steel {
            for (frame, far) in frames
                .iter_mut()
                .zip(steel::play(part, STEEL.1, rate).await)
            {
                frame[0] += STEEL.0 * far[0];
                frame[1] += STEEL.0 * far[1];
            }
        }
        let (count, end) = (frames.len(), 0.3 * rate);
        for (i, frame) in frames.iter_mut().enumerate() {
            if i % 4096 == 0 {
                crate::rest::rest().await;
            }
            let quiet = ((count - 1 - i) as f32 / end).min(1.);
            *frame = frame.map(|x| quiet * rounded(x, CEILING));
        }
        frames
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rest::at_once;

    const RATE: f32 = 24000.;

    #[test]
    fn every_line_can_be_read() {
        let mut random = Random::new(1);
        for tune in &TUNES {
            let (mut tops, mut keys) = (vec![], vec![]);
            for line in tune.climbs.iter().chain(tune.verse.iter().flatten()) {
                press(&mut keys, line, (0., 60., 1.), &[1.], &mut random);
            }
            for line in tune.climbs {
                tops.extend(notes(line).last());
                assert!(line.split(' ').count() > 3, "{line}");
            }
            tops.dedup();
            assert_eq!(tops.len(), 1, "the climbs do not meet: {:?}", tune.climbs);
            let sung = tune.verse.map(|voices| sung(voices[0]));
            let lines = tune.answers.iter().chain(tune.muses).copied();
            for line in lines
                .chain([tune.carries])
                .chain(sung.iter().map(String::as_str))
            {
                let part = bends(line, (0., 60., 1.), (tune, 0.), None, &mut random);
                assert!(part
                    .thumbs
                    .iter()
                    .all(|thumb| thumb.string < tune.tuning.len()));
                assert!(!part.plucks.is_empty(), "{line}");
            }
            for voices in tune.verse {
                let all = voices.map(lasts);
                assert!(
                    all.iter().all(|one| (one - all[0]).abs() < 0.01),
                    "{voices:?} {all:?}"
                );
            }
        }
    }

    #[test]
    fn a_passage_goes_from_climbs_to_the_one_that_is_carried_and_on() {
        for number in 3_000_000..3_000_060 {
            let passage = Passage::of(number);
            let takes = takes(&passage);
            let of = |kind| takes.iter().filter(|take| take.kind == kind).count();
            assert_eq!([Kind::Breaks, Kind::Carry].map(of), [1, 1], "{number}");
            assert!(
                of(Kind::Climb) == 2,
                "{} climbs in {number}",
                of(Kind::Climb)
            );
            assert!(of(Kind::Muse) >= 1 && of(Kind::Verse) == 1, "{number}");
            assert_eq!(of(Kind::Sung), 1);
            assert!(takes[0].begins > passage.begins());
            assert!(takes.last().unwrap().begins + 30. < passage.begins() + PASSAGE + 20.);
            for pair in takes.windows(2) {
                assert!(pair[0].begins < pair[1].begins, "{number}");
                let rests = pair[1].begins - pair[0].begins - pair[0].lasting as f64;
                assert!(rests < 80., "{rests:.0} s of nothing in {number}");
            }
            let players: [fn(&Take) -> bool; 2] =
                [|take| take.reed.is_some(), |take| take.steel.is_some()];
            for plays in players {
                let own: Vec<_> = takes.iter().filter(|take| plays(take)).collect();
                for pair in own.windows(2) {
                    let ends = pair[0].begins + pair[0].lasting as f64;
                    assert!(
                        ends <= pair[1].begins,
                        "{:?} and {:?} in {number}",
                        pair[0].kind,
                        pair[1].kind
                    );
                }
            }
            let carry = takes.iter().find(|take| take.kind == Kind::Carry).unwrap();
            assert!((5. ..14.).contains(&(passage.carried - carry.begins)));
        }
    }

    #[test]
    fn nothing_comes_round_again_the_same() {
        let own = |number| {
            takes(&Passage::of(number))
                .iter()
                .map(|take| (take.lasting * 1e4) as i64)
                .collect::<Vec<_>>()
        };
        let all: Vec<_> = (0..40).map(|i| own(3_000_000 + i * 6)).collect();
        for i in 0..all.len() {
            assert!(!all[..i].contains(&all[i]));
        }
    }

    #[test]
    fn takes_begin_and_end_in_silence_and_never_clip() {
        for (number, kind) in [
            (3_000_000, Kind::Carry),
            (3_000_001, Kind::Muse),
            (3_000_002, Kind::Verse),
            (3_000_001, Kind::Waits),
        ] {
            let take = takes(&Passage::of(number))
                .into_iter()
                .find(|take| take.kind == kind)
                .unwrap();
            let frames = at_once(take.frames(RATE));
            let peak = frames
                .iter()
                .flatten()
                .fold(0_f32, |peak, x| peak.max(x.abs()));
            assert!((0.05..0.75).contains(&peak), "{kind:?} peaks at {peak}");
            for frame in [frames[0], frames[frames.len() - 1]] {
                assert!(frame[0].abs().max(frame[1].abs()) < 1e-3, "{kind:?}");
            }
        }
    }

    #[test]
    fn the_steel_is_there_before_the_reed_has_gone() {
        let passage = Passage::of(3_000_000);
        let mut takes = takes(&passage).into_iter();
        let take = takes.find(|take| take.kind == Kind::Carry).unwrap();
        let out = (passage.carried - take.begins) as f32;
        let (steel, reed) = (take.steel.as_ref().unwrap(), take.reed.as_ref().unwrap());
        assert!(steel.plucks[0].at < out - 0.5, "{}", steel.plucks[0].at);
        let note = reed
            .keys
            .iter()
            .max_by(|a, b| a.until.total_cmp(&b.until))
            .unwrap()
            .note;
        assert!((steel::glass(steel, out - 0.1) - note).abs() < 0.05);
        let frames = at_once(take.frames(RATE));
        let level = |from: f32| {
            let all = &frames[(from * RATE) as usize..((from + 0.25) * RATE) as usize];
            (all.iter()
                .map(|frame| frame[0] * frame[0] + frame[1] * frame[1])
                .sum::<f32>()
                / all.len() as f32)
                .sqrt()
        };
        let before = level(out - 1.5);
        for i in 0..8 {
            let now = level(out - 0.5 + i as f32 * 0.25);
            assert!(now > 0.12 * before, "{now} of {before} at {i}");
        }
    }
}
