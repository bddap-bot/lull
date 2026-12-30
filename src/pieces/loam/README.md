# Loam

A forest floor under heavy cover, with a creek a hand wide, which goes through the year.

- picture: in progress
- sound: finished

Until both read `finished`, only the direct address opens the piece: `?piece=loam`, or `--loam`
natively. Then its `listed` in the catalog goes true and its name into `web/pieces`.

## The year

`state.rs` (`lull::loam_state`) is what the picture and the sound share. All of it is worked out
from the seconds of the epoch (`crate::wall_time()`) and nothing else, so everyone is in the same
week of the same year.

`Year::at(epoch)` gives

- `phase`, in 0..1: 0 the first thaw, 0.25 high summer, 0.5 leaf fall, 0.75 deep winter. It holds
  between jumps and moves only at one. The year stops at twelve places, `STAY` = 150 seconds at
  each, so a year is half an hour.
- `since` and `until`: seconds since the last jump and until the next. The picture passes from one
  stop to the next in the first `PASSAGE` = 9 seconds after a jump.
- `stop`, which counts the jumps since the epoch, and `number()`, the year. Two years differ in
  whatever is drawn from these.

From the phase follow `flow` (how full the creek runs), `snow` and `leaf_fall`; from the epoch,
`gust` (how hard the wind blows in the crowns). Each lies in 0..1.

`events(from, to)` lists what happens in a stretch of time, the same however the time is cut: a drop
from the crowns into the creek, a leaf landing on the ground or the water, a mushroom coming up in
the passage after a jump. Each has its second and its place: `across` from -1 on the left to 1 on
the right, `away` from 0 at the viewer's feet to 1 at the far end of the floor.

## Sound

A guitar, alone, with the forest floor far beneath it (`floor.rs`): the creek, the air in the crowns
and what drips and falls. A bird calls some way off in spring, crickets sing in summer, dry leaves
stir in the gusts of fall, and in winter there is little but water under the ice. All of it is
worked out from the year clock in `music/` (`lull::loam_music`) and made while the piece runs.
`sound.rs` plays it: it is called once a frame with the epoch, whether or not anything is heard yet.

**The instrument** (`guitar.rs`) is steel strings on a wooden box. Each string is a wave that goes
round and round, in two planes that die away at their own rates. It loses its highs within a second
or two and rings on for several more, and is stiff, so its upper partials run sharp. Where the
bridge gives way, which it does by a different amount at each pitch of the box, a string gives part
of its swing to the box and the other strings, so that no two partials die away alike. Some seventy
modes of the box answer the pull on the bridge, each its own way in each ear, and a small wooden
room (`room.rs`) answers them.

**The hands** (`player.rs`) are heard as much as the strings. The thumb keeps time under the tune
through nearly every line, though through fewer in winter, brushes the thin strings after the beat,
and walks up to the next chord. Where little is played it goes on under the tune, barely touching
the strings. It mostly stops the bass string it leaves. Thumb and fingers each strike the strings at
a place and an angle that wander through a line; a soft stroke is dark and a hard one rings. Skin
drags over the string, the flesh lets go, and the nail a moment after. The left hand hammers on,
pulls off, slides, shakes, and squeaks along the wound strings when it changes grip. A finger often
settles early on a string that still rings, and is heard to. The pace wanders, leans into the middle
of a line and holds back at its end; a far grip comes late; about one line in six has a note that
goes wrong.

**The tune** (`tunes.rs`) comes back to one phrase all year: two steps up to a home note that is
held, a leap over it, and a fall. After each jump it returns slowly on the thick strings, and it
closes every stop. In between the player finds other phrases that lie well in the tuning, chords
alone, harmonics, or a melody made up from the season. The phrases are written as tablature: beat,
string from the lowest, fret, and how the note is come by; `waltzed` fits them to bars of three.
Tuning, capo, meter and the order of things come from the season and the stop's own number. It goes
by in lines of four bars, some of which say only the second half, never the same twice. One answers
another in the same breath or lets it ring for a good while, and the last chord of the last line
rings over the jump.

| | tuning | how it is played |
|---|---|---|
| thaw, spring | DADGAD | open, rising, quickest in spring, the thumb keeping time |
| summer | open G | slow, some of it with a glass on the strings |
| leaf fall | standard | unhurried, A minor with a D major in it |
| late fall | open D minor | the pace falls away |
| winter | a fourth low | few notes, harmonics, the melody often on the thick strings, a slightly longer room |

It begins, as a page's sound does, with a touch. Whoever comes in the middle of a line hears it from
there.
