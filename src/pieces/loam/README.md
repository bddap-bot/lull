# Loam

A forest floor under heavy cover, with a creek a hand wide, which goes through the year.

- picture: finished
- sound: finished

## The year

`state.rs` (`lull::loam_state`) is what the picture and the sound share. All of it is worked out
from the seconds of the epoch (`crate::wall_time()`) and nothing else, so everyone is in the same
week of the same year.

`Year::at(epoch)` gives

- `phase`, in 0..1: 0 the first thaw, 0.25 high summer, 0.5 leaf fall, 0.75 deep winter. It holds
  between jumps and moves only at one. The year stops at twelve places, `STAY` = 200 seconds at
  each, so a year is forty minutes.
- `since` and `until`: seconds since the last jump and until the next. The picture passes from one
  stop to the next in the first `PASSAGE` = 60 seconds after a jump.
- `passing()`, the phase for what is heard all the time: it goes over with the picture.
- `stop`, which counts the jumps since the epoch, and `number()`, the year. Two years differ in
  whatever is drawn from these.

From the phase follow `flow` (how full the creek runs), `snow` and `leaf_fall`; from the epoch,
`gust` (how hard the wind blows in the crowns). Each lies in 0..1.

`events(from, to)` lists what happens in a stretch of time, the same however the time is cut: a drop
from the crowns into the creek, a leaf landing on the ground or the water, a mushroom coming up in
the passage after a jump. Each has its second and its place: `across` from -1 on the left to 1 on
the right, `away` from 0 at the viewer's feet to 1 at the far end of the floor.

## The picture

Nearly all of it holds still for more than two minutes, so it has the time to be light carried
through a real scene. What moves is drawn anew each frame inside it.

**The scene** is triangles: `ground.rs` has the land, trunks and rocks, `grow.rs` leaves, moss, ferns
and twigs, `fungi.rs` twenty kinds of mushroom at three ages, each with its months, whether it
grows on earth or wood, and years in which it stays away. `scene.rs` lays them out for a stop. Old
litter comes in heaps in which every leaf has settled on those under it (`mat`), with single leaves
over them. A leaf falls in one autumn, stays where it fell and rots there for most of a year;
mushrooms stand for a few stops, with a few leaves at their feet that come and go with them; the snow
is a sheet that smooths over what is small, laid lower as it thaws. Leaves, mushrooms and plants that
come from one shape are each stretched and leaned in their own way (`unlike`). That makes no ray
slower, for a ray is carried into the shape's own space anyway. Whatever is random is drawn from the
stop or the year, so no two years are the same.

**Developing** (`plate.rs`). `tree.rs` boxes the triangles of each shape, and then all that stands,
for rays to find their way through. A fragment shader follows them (`walk.glsl`, `stuff.glsl`,
`develop.frag`), a tile of the picture at a time, for up to five legs, and adds each turn to a sum. A
picture is five layers, kept apart so that they can still be lit and moved:

1. what the crowns overhead light, and how much of each pixel is water,
2. what the sun alone does, with no crowns in its way, and how far off it is,
3. and 4. the same two of the creek's bed, as it is seen through still water,
5. all that a creek could mirror, whichever way a ripple faces.

A sixth sum has only what things are painted and how much they shine. The light divided by it is smooth, so
`finish.frag` can take the last grain out of the light and leave every vein of a leaf alone. It
lets light spread only between spots of like paint, facing and distance, and no farther than chance
explains the difference. Its last pass smooths what the lens has blurred as far as it has blurred it.
How far off a blurred edge is gets decided there too: the sun's shadows are looked up at that distance
later, so it is that of one side or of the other, never the empty air between.

**Showing** (`show.frag`) adds the sun back through the shadows of the crowns as they sway this
moment (`sunned.frag`), spread as the lens has spread the colors it falls on (`lens.frag`), and through the mist. The creek (`stream.rs`) runs on the graphics card: where the water goes
and how fast is worked out once a stop from its bed and stones, then waves, foam, falling drops
and floating leaves ride on that. Its skin bends the bed's layers, mirrors the fifth, and gathers the
sun, so it has the light of the picture round it without a border. Nothing that grows sways: a
still picture bent to and fro shows that it is one, and the sun through moving crowns is enough. Leaves on their way down, motes (`air.rs`) and the butterfly that comes by
now and then while it is warm (`flutter.rs`) are drawn under the same sun, lens and depth.

**The year.** The next picture develops out of sight in what time a frame has to spare, and is put
together a band at a time in the last seconds of a stop. Before it, the same ground is developed for
fewer turns without the mushrooms that are new there, if there is time. At the jump the sun runs
over the floor and it grows dark, with fireflies about in summer. From dusk until dawn the old picture
gives way to that ground, each leaf in its own moment, and the creek turns into its new
run. The mushrooms and plants that stood there go, and those that stay turn a stop older, all at once
in the darkest moment, for one seen through another would give the change away. New ones come up in the
dawn: each is cut out of the finished picture and drawn taller every frame until it stands where it
was developed (`rise.rs`), where the finished picture then takes over (`order.frag` has where and
when).

**The first look** is mist among the trees with the sun moving in it. After a few seconds a thin line
tells how far the picture is. The mist lifts once it has forty turns and six seconds, or 160
turns. A card that cannot give it forty in eight seconds shows what it has by then, and a finer
picture comes out over that once it is made.
A screen that changes its shape keeps the picture it has, cut to fit, until one of the new shape
can take its place.

**Slower cards.** A phone may be a thousand times slower at this than a big card. The first long frames
tell how fast one is (`Pace`), and pictures are made no larger than it can develop in the time there
is. Where even three turns of one of the size of the screen would take too long, the first is smaller.
On the slowest, light is followed for two legs only, with a guess for the rest, tiles are smaller so
that none holds up a frame, and more of each frame goes into the next picture.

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

**The hands** (`player.rs`) are heard as much as the strings. Under most melodies the thumb keeps
time, though less in winter, brushes the thin strings after the beat, and walks up to the next
chord. Where little is played there it goes on, barely touching the strings. It mostly stops the
bass string it leaves. Thumb and fingers each strike the strings at a place and an angle that wander
through a line; a soft stroke is dark and a hard one rings. Skin drags over the string, the flesh
lets go, and the nail a moment after. The left hand hammers on, pulls off, slides, shakes, and
squeaks along the wound strings when it changes grip. A finger often settles early on a string that
still rings, and is heard to. The pace wanders, leans into the middle of a line and holds back at
its end; a far grip comes late; about one line in six has a note that goes wrong.

**The tune** goes by in lines of four bars, some of which say only the second half, never the same
twice. One answers another in the same breath or lets it ring for a good while, and the last chord
of the last line rings over the jump.

Most lines wander. One phrase belongs to the whole year: two steps up to a home note that is held, a
leap over it, and a fall. It is played plainly but seldom, at one stop of each season, where it
comes early and is what the stop closes on. The other stops close on a few notes that come down to
the home chord. No other line plays the three notes the phrase begins with (`avoid` in `player.rs`).
After the phrase, something answers it or sets out from it; otherwise no two lines running are of one
kind. The kinds (`Part`), and how much there is of each round the year (`STRAYS`):

| | what it is | mostly in |
|---|---|---|
| `Astray` | sets out with a few notes of the phrase and goes elsewhere | all year |
| `Answer` | comes down where the phrase would go up | fall |
| `High` | two strings a third or a sixth apart, far up the neck, over an open one | summer, early fall |
| `Idle` | the fingers go round on three strings, later each time, until they stop | thaw, summer, winter |
| `Alone` | a few long notes by themselves | late fall, winter, summer |
| `Roll` | the fingers roll over a chord in threes and twos | thaw, spring |
| `Away` | a melody made up of turns | spring, fall |
| `Aside` | another phrase that lies well in the tuning, and loses its way | all year, less in winter |
| `Low` | the melody on the thick strings, chords after it | fall, winter |
| `Bare` | chords alone | all year, more in winter |
| `Chimes` | harmonics, then a chord | winter, thaw |

Each stop leans to some of these more than others. Many of the melodies grow out of one short bar,
which is played again some steps of the scale higher or lower, with a bar left empty or cut short.

What the player knows is in `tunes.rs`: the tunings, their chords, and the phrases, written as
tablature: beat, string from the lowest, fret, and how the note is come by. `waltzed` fits them to
bars of three. Tuning, capo, meter and the order of things come from the season and the stop's own
number.

| | tuning | how it is played |
|---|---|---|
| thaw, spring | DADGAD | open, rising, quickest in spring, the thumb keeping time |
| summer | open G | slow, some of it with a glass on the strings |
| leaf fall | standard | unhurried, A minor with a D major in it |
| late fall | open D minor | the pace falls away |
| winter | a fourth low | few notes, harmonics, the melody often on the thick strings, a slightly longer room |

It begins, as a page's sound does, with a touch. Whoever comes in the middle of a line hears it from
there.
