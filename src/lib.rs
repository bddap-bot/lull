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

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Piece {
    Forest,
    Dice,
    Ribbons,
    Nacre,
}
pub const PIECES: &[Piece] = &[Piece::Forest, Piece::Dice, Piece::Ribbons, Piece::Nacre];

pub fn hourly_piece(epoch_seconds: u64, count: usize) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let mut x = (epoch_seconds / 3600).wrapping_add(0x9e3779b97f4a7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    Some(((x ^ (x >> 31)) % count as u64) as usize)
}

pub fn elk_progress(seconds: f32) -> Option<f32> {
    let phase = seconds.rem_euclid(540.0);
    (90.0..114.0)
        .contains(&phase)
        .then_some((phase - 90.0) / 24.0)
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
        assert_eq!(
            (0..8)
                .map(|h| hourly_piece(h * 3600, 7).unwrap())
                .collect::<Vec<_>>(),
            vec![2, 2, 4, 2, 6, 3, 3, 2]
        );
        assert_eq!(hourly_piece(u64::MAX, 1), Some(0));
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
    #[test]
    fn elk_is_brief_and_infrequent() {
        assert_eq!(elk_progress(89.0), None);
        assert_eq!(elk_progress(90.0), Some(0.0));
        assert_eq!(elk_progress(102.0), Some(0.5));
        assert_eq!(elk_progress(114.0), None);
        assert_eq!(elk_progress(630.0), Some(0.0));
    }
}
