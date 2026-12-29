pub mod noise;
mod rest;
mod synth;
mod wav;
pub use wav::wav;

#[path = "pieces/forest_audio.rs"]
pub mod forest_audio;

#[path = "pieces/dice/audio.rs"]
pub mod dice_audio;
#[path = "pieces/dice/physics.rs"]
pub mod dice_physics;

#[path = "pieces/ribbons/audio.rs"]
pub mod ribbons_audio;
#[path = "pieces/ribbons/orbits.rs"]
pub mod ribbons_orbits;

#[path = "pieces/nacre/state.rs"]
pub mod nacre_state;

#[path = "pieces/ember/audio.rs"]
pub mod ember_audio;
#[path = "pieces/ember/state.rs"]
pub mod ember_state;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Piece {
    Forest,
    Dice,
    Ribbons,
    Nacre,
    Ember,
}
impl Piece {
    pub fn name(self) -> &'static str {
        match self {
            Self::Forest => "Forest",
            Self::Dice => "Dice",
            Self::Ribbons => "Ribbons",
            Self::Nacre => "Nacre",
            Self::Ember => "Ember",
        }
    }
}
pub const PIECES: &[Piece] = &[
    Piece::Forest,
    Piece::Dice,
    Piece::Ribbons,
    Piece::Nacre,
    Piece::Ember,
];

/// Every so many hours as there are pieces, each comes once, in an order of that round's own.
pub fn hourly_piece(epoch_seconds: u64, count: usize) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let hour = epoch_seconds / 3600;
    let (round, turn) = (hour / count as u64, (hour % count as u64) as usize);
    if count == 2 {
        return Some(turn);
    }
    let mut order = deal(round, count);
    // The last card is untouched by this correction, so only one previous deal is needed.
    if count > 2 && round > 0 && turn < 2 && order[0] == deal(round - 1, count)[count - 1] {
        order[..2].reverse();
    }
    Some(order[turn])
}

fn deal(round: u64, count: usize) -> Vec<usize> {
    let mut order: Vec<usize> = (0..count).collect();
    let mut state = round;
    for i in (1..count).rev() {
        state = state.wrapping_add(0x9e3779b97f4a7c15);
        let mut x = state;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
        order.swap(i, ((x ^ (x >> 31)) % (i as u64 + 1)) as usize);
    }
    order
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn schedule_is_utc_hour_bounded_and_total() {
        assert_eq!(hourly_piece(0, 0), None);
        for hour in 0..2000 {
            let start = hourly_piece(hour * 3600, 7).unwrap();
            assert!(start < 7);
            assert_eq!(Some(start), hourly_piece(hour * 3600 + 3599, 7));
        }
        for round in 0..300 {
            let mut all: Vec<_> = (0..7)
                .map(|h| hourly_piece((round * 7 + h) * 3600, 7).unwrap())
                .collect();
            all.sort();
            assert_eq!(all, (0..7).collect::<Vec<_>>());
        }
        assert_eq!(
            (0..8)
                .map(|h| hourly_piece(h * 3600, 7).unwrap())
                .collect::<Vec<_>>(),
            vec![6, 3, 1, 5, 4, 0, 2, 5]
        );
        assert_eq!(hourly_piece(u64::MAX, 1), Some(0));
    }
    #[test]
    fn adjacent_rounds_never_repeat_a_place() {
        for count in 2..=9 {
            for hour in 1..1000 {
                let at = hour * 3600;
                assert_ne!(hourly_piece(at - 1, count), hourly_piece(at, count));
            }
        }
    }

    #[test]
    fn every_day_shows_every_piece() {
        for day in 0..365 {
            let hours = (day * 24..(day + 1) * 24).map(|h| h * 3600);
            let shown: Vec<_> = hours
                .map(|start| hourly_piece(start, PIECES.len()).unwrap())
                .collect();
            assert!((0..PIECES.len()).all(|piece| shown.contains(&piece)));
        }
    }
}
