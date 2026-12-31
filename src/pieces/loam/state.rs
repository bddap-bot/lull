//! What time of the year it is on the forest floor, and what happens there by itself. All of it
//! follows from the shared clock, so that everyone everywhere is in the same week of the same year.
use crate::noise::{mix, smooth, smoothstep};

/// Seconds the scene stays in one part of the year.
pub const STAY: f64 = 200.;
/// Parts of the year it stops in.
pub const STOPS: u64 = 12;
/// Seconds after a jump in which the picture passes from one stop to the next.
pub const PASSAGE: f64 = 60.;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Year {
    /// Stops since the epoch, which no two share.
    pub stop: u64,
    /// 0 the first thaw, 0.25 high summer, 0.5 leaf fall, 0.75 deep winter.
    pub phase: f32,
    /// Seconds since the last jump and until the next.
    pub since: f64,
    pub until: f64,
}

impl Year {
    pub fn at(epoch: f64) -> Self {
        let stop = (epoch / STAY) as u64;
        let since = epoch - stop as f64 * STAY;
        Self {
            since,
            until: STAY - since,
            ..Self::of(stop)
        }
    }
    /// A stop at the moment the scene comes to it.
    pub fn of(stop: u64) -> Self {
        Self {
            stop,
            phase: (stop % STOPS) as f32 / STOPS as f32,
            since: 0.,
            until: STAY,
        }
    }
    /// The phase as it goes over from that of the stop before while the picture does, for what is
    /// heard all the time.
    pub fn passing(&self) -> f32 {
        let left = smoothstep(0.5, 0.1, (self.since / PASSAGE) as f32);
        (self.phase - left / STOPS as f32).rem_euclid(1.)
    }
    pub fn number(&self) -> u64 {
        self.stop / STOPS
    }
}

/// Between values given for the twelve stops of the year.
fn through(year: [f32; STOPS as usize], phase: f32) -> f32 {
    let at = phase.rem_euclid(1.) * STOPS as f32;
    let stop = at as usize % STOPS as usize;
    let next = (stop + 1) % STOPS as usize;
    mix(year[stop], year[next], at.fract())
}

/// How full the creek runs, in 0..1: the thaw fills it, summer all but dries it.
pub fn flow(phase: f32) -> f32 {
    through(
        [
            1.0, 0.85, 0.65, 0.42, 0.30, 0.38, 0.55, 0.72, 0.62, 0.45, 0.40, 0.70,
        ],
        phase,
    )
}

/// How deep the snow lies, in 0..1.
pub fn snow(phase: f32) -> f32 {
    through(
        [0.3, 0., 0., 0., 0., 0., 0., 0., 0.12, 0.8, 1., 0.75],
        phase,
    )
}

/// How thickly leaves fall, in 0..1.
pub fn leaf_fall(phase: f32) -> f32 {
    through(
        [0., 0., 0., 0.02, 0.06, 0.35, 1., 0.55, 0.08, 0., 0., 0.],
        phase,
    )
}

/// How hard the wind blows in the crowns, in 0..1: mostly hardly, with a gust now and then.
pub fn gust(epoch: f64) -> f32 {
    // Turned back to a small number before it loses its fraction.
    let t = epoch.rem_euclid(86400.);
    let wave = |period: f64, lag: f64| ((t / period + lag) * std::f64::consts::TAU).sin() as f32;
    let sum = wave(86400. / 1361., 0.) + 0.7 * wave(86400. / 2207., 0.3) + 0.5 * wave(27., 0.6);
    0.08 + 0.92 * smoothstep(0.3, 2.0, sum)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Happening {
    /// A drop from the crowns falls into the creek.
    Drip,
    /// A leaf comes down, on the water if so.
    LeafLands { afloat: bool },
    /// A mushroom comes up, which only a passage sees.
    Opens,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Event {
    pub what: Happening,
    /// Seconds of the epoch.
    pub at: f64,
    /// -1 at the left of the picture, 1 at the right.
    pub across: f32,
    /// 0 at the viewer's feet, 1 as far as the floor is seen.
    pub away: f32,
}

/// One of a run of numbers in 0..1 that belong to `slot`.
pub fn chance(slot: u64, which: u64) -> f32 {
    let mut x = slot
        .wrapping_mul(0x9e3779b97f4a7c15)
        .wrapping_add(which.wrapping_mul(0xd1342543de82ef95));
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    ((x ^ (x >> 31)) >> 40) as f32 / (1u64 << 24) as f32
}

const DRIP_EVERY: f64 = 3.;
const LEAF_EVERY: f64 = 2.5;

/// Mushrooms that come up in the passage into a stop.
fn openings(stop: u64) -> impl Iterator<Item = Event> {
    let year = Year::of(stop);
    let count = through([1., 3., 3., 2., 4., 6., 7., 5., 2., 0., 0., 1.], year.phase) as u64;
    (0..count).map(move |i| {
        let chance = |which| chance(stop * 16 + i, which);
        Event {
            what: Happening::Opens,
            at: stop as f64 * STAY + PASSAGE * (0.46 + 0.20 * chance(30) as f64),
            across: chance(31) * 1.6 - 0.8,
            away: chance(32),
        }
    })
}

/// All that happens from `from` up to but not at `to`, in no order.
pub fn events(from: f64, to: f64) -> Vec<Event> {
    let mut found = Vec::new();
    // A happening may come late in its slot, never early.
    let mut slots = |every: f64, make: &dyn Fn(u64) -> Option<Event>| {
        let first = (from / every) as u64;
        found.extend((first..=(to / every) as u64).filter_map(make));
    };
    slots(DRIP_EVERY, &|slot| {
        let at = (slot as f64 + chance(slot, 1) as f64) * DRIP_EVERY;
        let phase = Year::at(at).phase;
        let often = mix(0.75, 0.2, smooth(snow(phase)));
        (chance(slot, 0) < often).then(|| Event {
            what: Happening::Drip,
            at,
            across: chance(slot, 2) * 1.2 - 0.4,
            away: chance(slot, 3),
        })
    });
    slots(LEAF_EVERY, &|slot| {
        let at = (slot as f64 + chance(slot, 11) as f64) * LEAF_EVERY;
        (chance(slot, 10) < leaf_fall(Year::at(at).phase)).then(|| Event {
            what: Happening::LeafLands {
                afloat: chance(slot, 14) < 0.5,
            },
            at,
            across: chance(slot, 12) * 1.8 - 0.9,
            away: chance(slot, 13),
        })
    });
    let stops = (from / STAY) as u64..=(to / STAY) as u64;
    found.extend(stops.flat_map(openings));
    found.retain(|event| (from..to).contains(&event.at));
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: f64 = 1_800_000_000.;

    #[test]
    fn the_year_holds_and_then_jumps() {
        let year = Year::at(NOW);
        assert_eq!((year.phase, year.since, year.until), (0., 0., STAY));
        for stop in 0..STOPS * 3 {
            let began = NOW + stop as f64 * STAY;
            let (first, last) = (Year::at(began), Year::at(began + STAY - 0.01));
            assert_eq!(first.phase, last.phase);
            assert_eq!(first.stop, last.stop);
            assert_eq!(first.phase, (stop % STOPS) as f32 / STOPS as f32);
            assert_eq!(Year::at(began + STAY).stop, first.stop + 1);
        }
        let after = |since: f64| Year::at(NOW + since).passing();
        assert_eq!(after(0.), 11. / 12.);
        assert!((0.93..0.99).contains(&after(PASSAGE * 0.3)));
        assert_eq!(after(PASSAGE * 0.5), 0.);
        for (stop, phase) in [(3, 0.25), (6, 0.5), (9, 0.75)] {
            assert_eq!(Year::at(NOW + stop as f64 * STAY).phase, phase);
        }
    }

    #[test]
    fn what_happens_does_not_depend_on_who_asks_when() {
        let sorted = |mut all: Vec<Event>| {
            all.sort_by(|a, b| a.at.total_cmp(&b.at));
            all
        };
        let whole = sorted(events(NOW, NOW + 1800.));
        let parts = (0..18000).flat_map(|i| {
            let from = NOW + i as f64 / 10.;
            events(from, NOW + (i + 1) as f64 / 10.)
        });
        assert_eq!(whole, sorted(parts.collect()));
        let count = |what: fn(&Happening) -> bool| whole.iter().filter(|e| what(&e.what)).count();
        assert!(count(|w| matches!(w, Happening::Drip)) > 200);
        assert!(count(|w| matches!(w, Happening::LeafLands { .. })) > 60);
        assert!(count(|w| matches!(w, Happening::Opens)) > 20);
        for event in whole {
            assert!((-1. ..=1.).contains(&event.across) && (0. ..=1.).contains(&event.away));
        }
    }

    #[test]
    fn gusts_are_seldom() {
        let all: Vec<_> = (0..86400).map(|s| gust(NOW + s as f64)).collect();
        assert!(all.iter().all(|g| (0. ..=1.).contains(g)));
        assert!(all.iter().any(|g| *g > 0.9));
        assert!(all.iter().filter(|g| **g < 0.4).count() > all.len() / 2);
        assert!(all.windows(2).all(|two| (two[0] - two[1]).abs() < 0.3));
    }
}
