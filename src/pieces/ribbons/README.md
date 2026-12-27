# Ribbons

Sixteen bodies circle a center, some one way and some the other. Translucent ribbons join each
to the next, and every ribbon shows where its two ends have been for the last 3.3 seconds, so
the figure folds, twists and opens without ever repeating.

This is a port of trynannou, a public sketch for the nannou framework licensed MIT or Apache-2.0,
used and changed here under Apache-2.0. The orbits, the pull that is equally strong at any
distance, the number of bodies, the trails, the colors with their fine grain, and the older part
of a ribbon lying over the newer are the sketch's. These differ:

- The sketch pulled once per drawn frame, so its motion depended on the frame rate. Here it takes
  60 steps a second, the rate of the usual display, and glides between them on any other.
- The orbits are a third nearer to round and the view a quarter wider, so that no ribbon is cut
  off by the edge of the screen.
- The ribbons span at most three tenths of the circle of hues, not four, and muddy one another less.
- The sketch drew new hues at each start. Here the ribbons' hues come round in 48 minutes and the
  background's in 36, too slowly to see, so one long run passes through the sketch's many moods.
- Six to nine of the fifteen neighboring pairs always circle opposite ways. A draw where
  nearly all go one way would hardly fold.
- Where a ribbon twists, each step's strip is cut at the point it turns about. The sketch cut it
  corner to corner, which covered folds more than once: they glowed, but with moiré. Here they
  glow because a ribbon grows denser toward the twist.
- The disc of the average orbit, a shade off the background, is gone.
- The trails are full from the first frame.
- Overlapping colors mix as the screen encodes them, a little darker than the sketch's mix of
  light.

The first state is drawn from the UTC hour in which the gallery opens.

## Sound

The motion plays the piece; there is no recording and no loop. When two joined bodies pass each
other as seen from the center, their ribbon turns over, and a soft hammered string sounds. Each
pair keeps to one step of a scale, which climbs with the hues along the ribbons and falls back a
little at the end. The nearer they pass, the louder the note, and it comes from the side of the
screen where they meet. No two orbits last equally long, so the pattern keeps shifting. When the first body turns back at its farthest, a
deep string marks it.

The notes come from a five-note scale. The background's hue chooses among three such scales, each
one note apart from the next. The strings are synthesized when the piece is first shown, seven stiff partials
on two slightly mistuned strings in a small room; `orbits.rs` reports each fold and turn, and
`audio.rs` chooses the string.

Native: `cargo run --release -- --ribbons`. Browser: `?piece=ribbons`. The gallery's 3 key and
Ribbons button select the same entry.
