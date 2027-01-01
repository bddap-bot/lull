//! What there is to play: how the guitar is tuned through the year, the grips each tuning offers,
//! the ways through them, the phrase that now and then comes back, and the turns of a melody.
use Way::{Drawn, Grace, Pick, Slur};

/// Where the left hand holds the strings, from the lowest; one it leaves out is below zero.
pub struct Grip {
    pub frets: [i8; 6],
    /// The strings the thumb takes, first the root.
    pub bass: [usize; 2],
}
const fn grip(frets: [i8; 6], root: usize, other: usize) -> Grip {
    Grip {
        frets,
        bass: [root, other],
    }
}

/// How a note of a phrase is come by.
#[derive(Clone, Copy)]
pub enum Way {
    Pick,
    /// From the last note on its string, without a new stroke.
    Slur,
    /// Slid to from another fret.
    Drawn(f32),
    /// From another fret at once.
    Grace(f32),
}

/// Two bars of four as the fingers know them: beat, string, fret, and how it is come by.
pub struct Phrase {
    pub notes: &'static [(f32, usize, i8, Way)],
    /// The grip under each bar.
    pub over: [usize; 2],
}
impl Phrase {
    pub fn pitches<'a>(&'a self, open: &'a [i8; 6]) -> impl Iterator<Item = i8> + 'a {
        self.notes.iter().map(|note| open[note.1] + note.2)
    }
}
const fn phrase(over: [usize; 2], notes: &'static [(f32, usize, i8, Way)]) -> Phrase {
    Phrase { notes, over }
}

/// A tuning and what lies well in it.
pub struct Tuning {
    pub open: [i8; 6],
    /// The phrase to be remembered: two steps up to a home that is held, a leap over it, and a fall.
    /// It asks, then stays there.
    pub theme: [Phrase; 2],
    /// The same on the thick strings.
    pub low: [Phrase; 2],
    /// What else the fingers know there.
    pub asides: &'static [Phrase],
    /// The notes a melody passes through, up from the lowest string's octave.
    pub scale: &'static [i8],
    /// Whether a glass on the strings suits it.
    pub glass: bool,
    pub grips: &'static [Grip],
    /// Four bars that set out, and that go elsewhere.
    pub begins: &'static [[usize; 4]],
    pub leaves: &'static [[usize; 4]],
    /// The grip it rests on.
    pub home: usize,
    pub capo: (usize, usize),
    /// How well it suits each eighth of the year, from the thaw on.
    pub when: [f32; 8],
}

#[rustfmt::skip] // so that a phrase can be read at a glance
pub const TUNINGS: [Tuning; 5] = [
    // Neither major nor minor until a finger decides.
    Tuning {
        open: [38, 45, 50, 55, 57, 62],
        theme: [
            phrase([0, 1], &[(0., 4, 0, Pick), (0.5, 4, 2, Slur), (1., 5, 0, Pick), (3., 5, 4, Grace(2.)), (3.5, 5, 2, Slur), (4., 4, 2, Pick), (6., 4, 0, Slur)]),
            phrase([1, 0], &[(0., 4, 0, Pick), (0.5, 4, 2, Slur), (1., 5, 0, Pick), (3., 5, 4, Grace(2.)), (3.5, 5, 2, Slur), (4., 5, 0, Pick)]),
        ],
        low: [
            phrase([0, 1], &[(0., 1, 0, Pick), (0.5, 1, 2, Slur), (1., 2, 0, Pick), (3., 2, 4, Grace(2.)), (3.5, 2, 2, Slur), (4., 1, 2, Pick), (6., 1, 0, Slur)]),
            phrase([1, 0], &[(0., 1, 0, Pick), (0.5, 1, 2, Slur), (1., 2, 0, Pick), (3., 2, 4, Grace(2.)), (3.5, 2, 2, Slur), (4., 2, 0, Pick)]),
        ],
        asides: &[
            phrase([0, 6], &[(0., 3, 2, Pick), (0.5, 4, 2, Pick), (1., 5, 0, Pick), (2., 5, 2, Slur), (3., 5, 4, Drawn(2.)), (4.5, 5, 2, Slur), (5., 5, 0, Slur), (6., 4, 0, Pick)]),
            phrase([5, 3], &[(0., 5, 4, Pick), (0., 3, 2, Pick), (1.5, 5, 2, Pick), (1.5, 3, 0, Pick), (2.5, 5, 0, Pick), (2.5, 2, 4, Pick), (4., 5, 2, Pick), (4., 3, 0, Pick), (6., 4, 2, Pick), (6.5, 4, 0, Slur)]),
            phrase([1, 0], &[(0., 3, 0, Pick), (0.5, 3, 2, Slur), (1., 5, 0, Pick), (2., 3, 0, Pick), (2.5, 3, 2, Slur), (3., 5, 2, Pick), (4., 5, 4, Drawn(2.)), (6., 5, 0, Pick)]),
        ],
        scale: &[2, 4, 6, 7, 9, 11],
        glass: false,
        grips: &[
            grip([0, 0, 0, 2, 0, 0], 0, 2),
            grip([5, 5, 0, 0, 0, 0], 0, 2),
            grip([-1, 2, 0, 2, 0, 0], 1, 2),
            grip([-1, 0, 2, 0, 0, 0], 1, 2),
            grip([2, 2, 0, 0, 0, 0], 0, 1),
            grip([4, 0, 0, 2, 0, 0], 0, 2),
            grip([-1, 3, 0, 0, 0, 0], 1, 2),
        ],
        begins: &[
            [0, 6, 1, 0],
            [0, 2, 1, 3],
            [5, 1, 0, 3],
            [2, 1, 0, 0],
            [0, 4, 1, 0],
        ],
        leaves: &[[1, 0, 4, 3], [2, 5, 1, 3], [4, 2, 1, 6], [6, 1, 2, 4]],
        home: 0,
        capo: (0, 2),
        when: [1., 1., 0.15, 0., 0., 0., 0., 0.25],
    },
    // An open major chord, which is what a glass wants.
    Tuning {
        open: [38, 43, 50, 55, 59, 62],
        theme: [
            phrase([0, 1], &[(0., 2, 0, Pick), (0.5, 2, 2, Slur), (1., 3, 0, Pick), (3., 3, 4, Grace(3.)), (3.5, 3, 2, Slur), (4., 2, 2, Pick), (6., 2, 0, Slur)]),
            phrase([2, 0], &[(0., 2, 0, Pick), (0.5, 2, 2, Slur), (1., 3, 0, Pick), (3., 3, 4, Grace(3.)), (3.5, 3, 2, Slur), (4., 3, 0, Pick)]),
        ],
        low: [
            phrase([0, 1], &[(0., 0, 0, Pick), (0.5, 0, 2, Slur), (1., 1, 0, Pick), (3., 1, 4, Grace(3.)), (3.5, 1, 2, Slur), (4., 0, 2, Pick), (6., 0, 0, Slur)]),
            phrase([2, 0], &[(0., 0, 0, Pick), (0.5, 0, 2, Slur), (1., 1, 0, Pick), (3., 1, 4, Grace(3.)), (3.5, 1, 2, Slur), (4., 1, 0, Pick)]),
        ],
        asides: &[
            phrase([0, 0], &[(0., 3, 4, Grace(3.)), (0.5, 4, 0, Pick), (1., 5, 0, Pick), (2.5, 5, 3, Pick), (3., 5, 0, Slur), (4., 4, 0, Pick), (5., 3, 2, Pick), (5.5, 3, 0, Slur), (6., 2, 2, Pick)]),
            phrase([0, 1], &[(0., 5, 9, Pick), (0., 3, 7, Pick), (1.5, 5, 7, Pick), (1.5, 3, 5, Pick), (2., 5, 5, Pick), (2., 3, 4, Pick), (4., 5, 2, Pick), (4., 3, 0, Pick), (6., 5, 0, Pick)]),
            phrase([1, 0], &[(0., 5, 5, Drawn(3.)), (1.5, 5, 0, Pick), (2., 4, 1, Pick), (3., 4, 0, Slur), (4., 4, 3, Drawn(1.)), (6., 4, 0, Pick)]),
        ],
        scale: &[7, 9, 11, 0, 2, 4],
        glass: true,
        grips: &[
            grip([0, 0, 0, 0, 0, 0], 1, 2),
            grip([-1, 0, 2, 0, 1, 2], 1, 2),
            grip([0, 2, 0, 2, 1, 0], 0, 1),
            grip([2, -1, 0, 0, 0, 2], 0, 2),
            grip([-1, 2, 2, 0, 1, 0], 1, 2),
            grip([3, -1, 3, 2, 1, 0], 0, 2),
        ],
        begins: &[[0, 0, 1, 0], [0, 3, 1, 0], [0, 1, 0, 2], [3, 1, 0, 0]],
        leaves: &[[1, 1, 0, 0], [4, 1, 0, 2], [3, 5, 1, 0], [5, 1, 3, 2]],
        home: 0,
        capo: (0, 2),
        when: [0., 0.2, 1., 1., 0.15, 0., 0., 0.],
    },
    // As most guitars are, in A minor but with D major.
    Tuning {
        open: [40, 45, 50, 55, 59, 64],
        theme: [
            phrase([0, 5], &[(0., 2, 2, Pick), (0.5, 3, 0, Pick), (1., 3, 2, Slur), (3., 4, 3, Pick), (3.5, 4, 1, Slur), (4., 3, 0, Pick), (6., 2, 2, Pick)]),
            phrase([5, 0], &[(0., 2, 2, Pick), (0.5, 3, 0, Pick), (1., 3, 2, Slur), (3., 4, 3, Pick), (3.5, 4, 1, Slur), (4., 3, 2, Pick)]),
        ],
        low: [
            phrase([0, 5], &[(0., 0, 0, Pick), (0.5, 0, 3, Slur), (1., 1, 0, Pick), (3., 2, 0, Pick), (3.5, 1, 3, Pick), (4., 0, 3, Pick), (6., 0, 0, Slur)]),
            phrase([5, 0], &[(0., 0, 0, Pick), (0.5, 0, 3, Slur), (1., 1, 0, Pick), (3., 2, 0, Pick), (3.5, 1, 3, Pick), (4., 1, 0, Pick)]),
        ],
        asides: &[
            phrase([0, 0], &[(0., 2, 0, Pick), (0.5, 2, 2, Slur), (1., 3, 0, Pick), (2., 3, 2, Slur), (3., 4, 1, Pick), (4., 3, 2, Pick), (5., 3, 0, Slur), (6., 2, 2, Pick)]),
            phrase([4, 5], &[(0., 5, 5, Pick), (0., 3, 5, Pick), (1.5, 5, 3, Pick), (1.5, 3, 4, Pick), (2.5, 5, 0, Pick), (2.5, 3, 0, Pick), (4., 4, 1, Pick), (4., 2, 2, Pick), (6., 3, 0, Pick)]),
            phrase([5, 0], &[(0., 5, 0, Pick), (1., 5, 3, Pick), (1.5, 5, 0, Slur), (2., 4, 3, Pick), (3., 4, 1, Slur), (4., 3, 2, Pick), (5.5, 3, 0, Slur), (6., 3, 2, Slur)]),
        ],
        scale: &[9, 11, 0, 2, 4, 7],
        glass: false,
        grips: &[
            grip([-1, 0, 2, 2, 1, 0], 1, 2),
            grip([3, -1, 2, 2, 1, 0], 0, 2),
            grip([2, 0, 0, 2, 1, 0], 0, 2),
            grip([1, -1, 3, 2, 1, 0], 0, 2),
            grip([-1, 3, 2, 0, 1, 0], 1, 2),
            grip([3, 2, 0, 0, 0, 0], 0, 2),
            grip([0, 2, 2, 0, 0, 0], 0, 2),
            grip([-1, -1, 0, 2, 1, 0], 2, 3),
            grip([-1, 0, 0, 2, 3, 2], 2, 1),
            grip([-1, 2, 0, 0, 1, 0], 1, 2),
        ],
        begins: &[
            [0, 1, 2, 3],
            [0, 3, 4, 5],
            [0, 5, 3, 6],
            [7, 0, 3, 6],
            [0, 9, 4, 3],
        ],
        leaves: &[
            [4, 5, 0, 6],
            [3, 4, 7, 0],
            [3, 5, 0, 1],
            [8, 5, 4, 3],
            [4, 9, 0, 8],
        ],
        home: 0,
        capo: (0, 2),
        when: [0., 0., 0., 0.3, 1., 0.7, 0.1, 0.],
    },
    // Open D minor.
    Tuning {
        open: [38, 45, 50, 53, 57, 62],
        theme: [
            phrase([0, 2], &[(0., 4, 0, Pick), (0.5, 4, 3, Slur), (1., 5, 0, Pick), (3., 5, 5, Pick), (3.5, 5, 3, Slur), (4., 4, 3, Pick), (6., 4, 0, Slur)]),
            phrase([3, 0], &[(0., 4, 0, Pick), (0.5, 4, 3, Slur), (1., 5, 0, Pick), (3., 5, 5, Pick), (3.5, 5, 3, Slur), (4., 5, 0, Pick)]),
        ],
        low: [
            phrase([0, 2], &[(0., 1, 0, Pick), (0.5, 1, 3, Slur), (1., 2, 0, Pick), (3., 3, 2, Pick), (3.5, 3, 0, Slur), (4., 1, 3, Pick), (6., 1, 0, Slur)]),
            phrase([3, 0], &[(0., 1, 0, Pick), (0.5, 1, 3, Slur), (1., 2, 0, Pick), (3., 3, 2, Pick), (3.5, 3, 0, Slur), (4., 2, 0, Pick)]),
        ],
        asides: &[
            phrase([0, 0], &[(0., 5, 0, Pick), (1., 4, 3, Pick), (1.5, 4, 0, Slur), (2., 3, 2, Pick), (3., 3, 0, Slur), (4., 2, 0, Pick), (6., 1, 3, Pick), (6.5, 2, 0, Pick)]),
            phrase([3, 0], &[(0., 5, 3, Drawn(2.)), (1.5, 5, 0, Slur), (2., 4, 3, Pick), (4., 4, 0, Pick), (5., 3, 2, Pick), (5.5, 3, 0, Slur), (6., 2, 0, Pick)]),
            phrase([0, 1], &[(0., 3, 0, Pick), (0.5, 3, 1, Slur), (1., 4, 0, Pick), (2., 5, 0, Pick), (3., 4, 3, Pick), (4., 4, 0, Pick), (6., 3, 0, Pick), (6.5, 2, 0, Pick)]),
        ],
        scale: &[2, 4, 5, 7, 9, 0],
        glass: false,
        grips: &[
            grip([0, 0, 0, 0, 0, 0], 0, 1),
            grip([-1, 1, 0, 0, 0, 0], 1, 2),
            grip([-1, 3, 2, 2, 0, 0], 1, 2),
            grip([3, -1, 3, 0, 0, 3], 0, 2),
            grip([5, -1, 5, 5, 5, 5], 0, 2),
        ],
        begins: &[[0, 1, 3, 0], [0, 2, 1, 0], [1, 2, 0, 0], [0, 4, 0, 1]],
        leaves: &[[3, 2, 1, 0], [1, 3, 2, 0], [4, 1, 3, 2]],
        home: 0,
        capo: (0, 2),
        when: [0., 0., 0., 0., 0.35, 1., 0.35, 0.],
    },
    // Slackened a fourth, for the dark.
    Tuning {
        open: [35, 40, 45, 50, 54, 59],
        theme: [
            phrase([1, 5], &[(0., 4, 0, Pick), (0.5, 4, 3, Slur), (1., 5, 0, Pick), (3., 5, 5, Pick), (3.5, 5, 3, Slur), (4., 4, 3, Pick), (6., 4, 0, Slur)]),
            phrase([2, 1], &[(0., 4, 0, Pick), (0.5, 4, 3, Slur), (1., 5, 0, Pick), (3., 5, 5, Pick), (3.5, 5, 3, Slur), (4., 5, 0, Pick)]),
        ],
        low: [
            phrase([1, 5], &[(0., 1, 2, Pick), (0.5, 2, 0, Pick), (1., 2, 2, Slur), (3., 3, 2, Pick), (3.5, 3, 0, Slur), (4., 2, 0, Pick), (6., 1, 2, Pick)]),
            phrase([2, 1], &[(0., 1, 2, Pick), (0.5, 2, 0, Pick), (1., 2, 2, Slur), (3., 3, 2, Pick), (3.5, 3, 0, Slur), (4., 2, 2, Pick)]),
        ],
        asides: &[
            phrase([4, 3], &[(0., 4, 0, Pick), (1., 4, 3, Pick), (2., 5, 0, Pick), (4., 4, 3, Pick), (5., 4, 0, Slur), (6., 3, 2, Pick)]),
            phrase([4, 1], &[(0., 3, 0, Pick), (0.5, 3, 2, Slur), (1., 4, 0, Pick), (3., 3, 2, Pick), (3.5, 3, 0, Slur), (4., 2, 2, Pick)]),
            phrase([4, 5], &[(0., 5, 3, Pick), (0., 3, 4, Pick), (2., 5, 2, Pick), (2., 3, 2, Pick), (4., 5, 0, Pick), (4., 3, 0, Pick), (6., 2, 4, Pick), (6.5, 2, 2, Slur)]),
        ],
        scale: &[11, 1, 2, 4, 6, 9],
        glass: false,
        grips: &[
            grip([0, 2, 0, 0, 0, 2], 0, 1),
            grip([0, 2, 2, 0, 0, 0], 0, 1),
            grip([-1, 3, 2, 0, 0, 0], 1, 2),
            grip([-1, 0, 2, 0, 1, 0], 1, 2),
            grip([3, -1, 0, 0, 0, 0], 0, 2),
            grip([2, 0, 0, 2, 3, -1], 0, 2),
            grip([-1, 2, -1, 2, 0, 0], 1, 3),
        ],
        begins: &[[1, 2, 1, 0], [0, 2, 4, 5], [1, 3, 2, 1], [1, 4, 3, 2]],
        leaves: &[[2, 4, 5, 1], [3, 1, 2, 6], [4, 5, 1, 2]],
        home: 1,
        capo: (0, 2),
        when: [0.35, 0., 0., 0., 0., 0.2, 1., 1.],
    },
];

/// A note of a melody: the beat within two bars, and steps up the scale from where it began.
pub type Turn = (f32, i32);

/// Turns over two bars of four.
pub const FOURS: [&[Turn]; 12] = [
    &[(0., 0), (1.5, 1), (2., 2), (4., 1), (5.5, 0), (6., -1)],
    &[(0., 4), (1., 3), (1.5, 2), (3., 0), (4., 1)],
    &[(0.5, 0), (1., 2), (2., 4), (3.5, 3), (4., 2)],
    &[(0., 0), (2., -1), (3., 0), (3.5, 1), (4., 2), (6., 1)],
    &[(0., 2), (0.5, 3), (1., 2), (2.5, 0), (4., 0)],
    &[(1., 0), (1.5, 1), (2., 3), (4., 2), (5., 0)],
    &[(0., 0), (3., 1), (3.5, 2), (4., 4), (7., 3)],
    &[(0., 5), (1.5, 4), (2., 2), (3.5, 1), (4., 0)],
    &[(0., 1), (1., 0), (2.5, -1), (3., -2), (4., 0)],
    &[(0., 3), (2., 3), (2.5, 4), (3., 3), (4., 1), (6., 2)],
    &[
        (0.5, 0),
        (1., 1),
        (1.5, 2),
        (2., 0),
        (4.5, 1),
        (5., 2),
        (6., 4),
    ],
    &[(0., 0), (4., -1), (5.5, 1), (6., 0)],
];
/// And over two bars of three.
pub const THREES: [&[Turn]; 9] = [
    &[(0., 2), (2., 1), (3., 0), (5., -1)],
    &[(0., 0), (1., 1), (2., 2), (3., 4)],
    &[(0., 4), (1.5, 3), (2., 2), (3., 1), (5., 0)],
    &[(0., 0), (2., 1), (2.5, 2), (3., 1)],
    &[(0., 3), (2., 4), (3., 2), (4.5, 1), (5., 0)],
    &[(1., 0), (2., 2), (3., 3), (5., 2)],
    &[(0., 0), (3., 2), (4., 1), (5., 0)],
    &[(0., 5), (2., 4), (3., 2)],
    &[(0., 1), (0.5, 2), (1., 1), (3., -1), (5., 0)],
];

/// When the notes of one bar of four come, and of one of three.
pub const RHYTHMS_IN_FOUR: [&[f32]; 7] = [
    &[0., 1.5],
    &[0., 0.5, 1.],
    &[0., 1., 1.5],
    &[0.5, 1., 2.],
    &[0., 3.],
    &[1., 1.5, 2.],
    &[0., 2., 2.5],
];
pub const RHYTHMS_IN_THREE: [&[f32]; 5] = [
    &[0., 2.],
    &[0., 0.5, 1.],
    &[0., 1., 2.],
    &[1., 2.],
    &[0., 1.5, 2.],
];

/// The same beat where a bar has three.
pub fn waltzed(beat: f32) -> f32 {
    const BAR: [f32; 8] = [0., 0.5, 1., 1., 2., 2.5, 2.5, 2.5];
    3. * (beat / 4.).floor() + BAR[(2. * (beat % 4.)) as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_phrase_is_the_same_tune_in_every_tuning_and_an_octave_down() {
        for tuning in &TUNINGS {
            let pitches = |phrase: &Phrase| phrase.pitches(&tuning.open).collect::<Vec<_>>();
            for (high, low) in tuning.theme.iter().zip(&tuning.low) {
                let (high, low) = (pitches(high), pitches(low));
                let home = high[2];
                assert_eq!(high[0], home - 5);
                assert!([home - 3, home - 2].contains(&high[1]));
                assert!(high[3] > home && high[4] < high[3]);
                let down: Vec<i8> = high.iter().map(|pitch| pitch - 12).collect();
                assert_eq!(low, down);
            }
            assert_eq!(pitches(&tuning.theme[1])[5], pitches(&tuning.theme[1])[2]);
        }
    }
}
