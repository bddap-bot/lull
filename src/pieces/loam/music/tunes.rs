//! What there is to play: how the guitar is tuned through the year, the grips each tuning offers,
//! the ways through them, and the turns of a melody.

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

/// A tuning and what lies well in it.
pub struct Tuning {
    pub open: [i8; 6],
    /// The notes a melody passes through, up from the lowest string's octave.
    pub scale: &'static [i8],
    /// Whether a glass on the strings suits it.
    pub glass: bool,
    pub grips: &'static [Grip],
    /// Four bars that set out, that go elsewhere, and that come to rest.
    pub begins: &'static [[usize; 4]],
    pub leaves: &'static [[usize; 4]],
    pub closes: &'static [[usize; 4]],
    pub capo: (usize, usize),
    /// How well it suits each eighth of the year, from the thaw on.
    pub when: [f32; 8],
}

pub const TUNINGS: [Tuning; 5] = [
    // Neither major nor minor until a finger decides.
    Tuning {
        open: [38, 45, 50, 55, 57, 62],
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
        closes: &[[1, 3, 0, 0], [4, 1, 0, 0], [6, 1, 0, 0]],
        capo: (0, 3),
        when: [1., 1., 0.15, 0., 0., 0., 0., 0.25],
    },
    // An open major chord, which is what a glass wants.
    Tuning {
        open: [38, 43, 50, 55, 59, 62],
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
        closes: &[[1, 2, 0, 0], [5, 1, 0, 0], [4, 2, 0, 0]],
        capo: (0, 2),
        when: [0., 0.2, 1., 1., 0.15, 0., 0., 0.],
    },
    // As most guitars are, in A minor, with a bass that walks down.
    Tuning {
        open: [40, 45, 50, 55, 59, 64],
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
            grip([0, 2, 0, 1, 0, 0], 0, 2),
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
            [7, 5, 4, 3],
            [4, 9, 0, 1],
        ],
        closes: &[[7, 8, 0, 0], [3, 6, 0, 0], [2, 3, 0, 0]],
        capo: (0, 4),
        when: [0., 0., 0., 0.3, 1., 0.7, 0.1, 0.],
    },
    // Open D minor.
    Tuning {
        open: [38, 45, 50, 53, 57, 62],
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
        closes: &[[2, 1, 0, 0], [4, 2, 0, 0]],
        capo: (0, 2),
        when: [0., 0., 0., 0., 0.35, 1., 0.35, 0.],
    },
    // Slackened a fourth, for the dark.
    Tuning {
        open: [35, 40, 45, 50, 54, 59],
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
        closes: &[[3, 6, 1, 1], [2, 5, 1, 1]],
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
