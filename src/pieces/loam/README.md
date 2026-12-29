# Loam

A forest floor under heavy cover, with a creek a hand wide, which goes through the year.

- picture: in progress
- sound: in progress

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

`sound.rs` is called once a frame with the epoch, whether or not anything is heard yet.
