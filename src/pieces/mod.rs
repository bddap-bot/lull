pub mod dice;
pub mod ember;
pub mod forest;
pub mod loam;
pub mod nacre;
pub mod ribbons;
mod soundscape;
pub mod vale;

use std::{future::Future, pin::Pin};

pub trait Place {
    async fn open() -> Self
    where
        Self: Sized;
    fn frame(&mut self, elapsed: f64, heard: bool);
    fn start(&self) {}
    fn hush(&mut self);
    fn audio_available(&self) -> bool {
        true
    }
}

type Opening = Pin<Box<dyn Future<Output = Box<dyn Place>>>>;

pub struct Entry {
    pub name: &'static str,
    pub title: &'static str,
    pub pale: bool,
    pub preload: bool,
    /// Whether it is in the chooser and the shuffle, or only its own address opens it.
    pub listed: bool,
    pub open: fn() -> Opening,
}

impl Entry {
    const fn new<P: Place + 'static>(name: &'static str, title: &'static str) -> Self {
        Self {
            name,
            title,
            pale: false,
            preload: true,
            listed: true,
            open: || Box::pin(async { Box::new(P::open().await) as Box<dyn Place> }),
        }
    }
}

pub const CATALOG: &[Entry] = &[
    Entry::new::<forest::Forest>("Forest", "MOONLIT FOREST"),
    Entry::new::<dice::Dice>("Dice", "DICE · INNER LIGHT"),
    Entry {
        pale: true,
        ..Entry::new::<ribbons::Ribbons>("Ribbons", "RIBBONS")
    },
    Entry {
        preload: false,
        ..Entry::new::<nacre::Nacre>("Nacre", "NACRE · CYLINDER GARDEN")
    },
    Entry {
        preload: false,
        ..Entry::new::<ember::Ember>("Ember", "EMBER · HOLLOW WORLD")
    },
    Entry {
        preload: false,
        ..Entry::new::<vale::Vale>("Vale", "VALE · OPEN RING")
    },
    Entry {
        preload: false,
        listed: false,
        ..Entry::new::<loam::Loam>("Loam", "LOAM · FOREST FLOOR")
    },
];

/// How many are listed, which come first.
pub fn listed() -> usize {
    CATALOG.iter().take_while(|entry| entry.listed).count()
}

#[cfg(test)]
mod tests {
    use super::{listed, CATALOG};
    use crate::transition::selection;

    #[test]
    fn published_names_are_the_catalog() {
        let names = CATALOG[..listed()]
            .iter()
            .map(|entry| entry.name.to_lowercase());
        assert!(include_str!("../../web/pieces").lines().eq(names));
    }

    #[test]
    fn unique_direct_choices() {
        assert!(!CATALOG.is_empty());
        for (i, entry) in CATALOG.iter().enumerate() {
            assert!(!entry.name.is_empty() && !entry.title.is_empty());
            assert!(!matches!(
                entry.name.to_lowercase().as_str(),
                "clean" | "measure" | "mute" | "screensaver" | "elk-preview"
            ));
            assert!(!CATALOG[..i]
                .iter()
                .any(|other| other.name.to_lowercase() == entry.name.to_lowercase()));
        }
    }
    #[test]
    fn unlisted_pieces_come_last() {
        assert!(!CATALOG[listed()..].iter().any(|entry| entry.listed));
    }
    #[test]
    fn every_day_shows_every_piece() {
        for day in 0..365 {
            let hours = (day * 24..(day + 1) * 24).map(|h| h * 3600);
            let shown: Vec<_> = hours.map(|start| selection(start as f64, None).0).collect();
            assert!((0..CATALOG.len()).all(|piece| shown.contains(&piece) == (piece < listed())));
        }
    }
}
