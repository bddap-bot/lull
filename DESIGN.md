# Collection design

The Rust library holds UTC-hour selection and audio synthesis. The executable
owns the window, input, selection state, and sound lifecycle. A piece module
constructs its static geometry once, uploads immutable GPU buffers, and draws
time-dependent details each frame.
Macroquad supplies OpenGL/WebGL, native audio, and Web Audio from one codebase.

The forest has rolling snowbanks, distance haze, animated water, stars, snowfall and a
subtle auroral veil.

The eye wanders by up to half a metre along three slow swings and never turns, so near trees
slide past far ones while the moon keeps its place.

`forest_audio.rs` sums a few slow beats into gusts and lulls, and everything the wind
moves follows them. Noise in the sound grows and brightens with a gust; `forest/wind.rs`
gives the shaders the same beats, read from the sound's own clock, and hurries or holds
back until they agree when sound starts late. A gust crosses the forest at 4 m/s, so
trees upwind bow before those downwind. A trunk bends more the higher up, with
the square of the wind, and swings at a rate of its own, slower the taller it is; each
bough adds its own slower or quicker nod, least where it rests on the snow. The green of
the shadow map holds how far whatever casts a shadow sways, which lets the shadows of
crowns shift on the snow while those of trunks stay at their feet.

`forest/air.rs` hangs snow and haze in the air. Flakes are small cards in three nested
spaces of 13, 20 and 54 m that repeat around the eye, so near ones pass large and soft
and far ones are specks hidden by the trees in front of them. Mist stands in upright
sheets that follow the ground, thickest over low ground. Both are lit through the shadow
map and carried by the wind as it blows at the eye. High, thin cloud crosses the moon and
veils its halo, and the stream throws wandering light onto the snow that overhangs it.
The shaders' clock starts over every hour, so whatever they repeat turns a whole number
of times in one.

`forest/snow.rs` shapes the ground in rows across the view, denser near the camera and
along the stream. The wind that leans the trees also piles wind forms, scours a hollow
at each trunk, and leaves drifts in the lee of trunks and boulders. Snow banks up the
sides of boulders, whichever way the ground falls, except where the water keeps it off,
and up the foot of the nearer bare trunks. Finer relief is one tiling texture of slopes
painted at startup: ripples and grain in two channels, pits from snow and needles shed
by the boughs in the other two. The shader lays it on at two sizes turned against each
other, fades ripples and brings up pits beneath the crowns, takes the relief of steep
faces from the side, and lights the result from the moon and a blue sky. Tree shadows
come from drawing the conifers once, at startup, along the moonlight into a texture of
how much light passes; the ground is always beneath the crowns, so one lookup finds its
shade. Boulders are stones cut along random planes, sunk and capped with snow. A hare's
trail runs from the water to the nearest tree.

`forest/stream.rs` lays the stream. Each row of the ground folds at the water: over the
lip of the snow, back beneath it to a dark hollow, and down to the bed. Outer bends
are cut deeper, some stretches have slumped, and icicles hang in clusters. Below the bend
the stream heads for the moon, which is what puts the moon's path on the water. The
cobbles of the bed are drawn by the ground's shader as solid stones that the bed cuts
through, so that they do not stretch where it is steep.

The water is one transparent sheet. Its ripples, foam and drifting ice move at about
half a metre a second along coordinates that follow the course and part
around each rock, as an ideal flow parts around a cylinder. A rock's true outline at the
waterline shapes the ripples against it and its wake. The bed shows through, losing light
with depth and swaying a little as the ripples bend the sight of it. Mirrored trees and banks come from one picture, drawn once at
startup from the eye's mirror image below the water with everything under the surface cut
away, so a camera that strays far from its place would need it redrawn. The moon's path is
made of single flashes: on the line to the moon nearly every crest is steep enough to
catch it, and fewer do to either side, which leaves clear water there.

`forest/elk.rs` walks an elk across the stream, about thirty metres off, for some 35
seconds of every nine minutes, first after ninety. It comes out from behind the left trees,
drinks with its forelegs in the water, lifts its head toward whoever watches, and goes on
behind the great spruce; the next time it comes back the other way. A hoof stays where it
fell until it is lifted again, hind before fore on either side, and the legs bend, or let the
trunk down, to reach the snow. Its shadow is worked out over a grid of the snow beside it,
and falls only where no tree already shades the snow. Its way keeps between two sheets of
mist, which would otherwise cut it in half.

Conifers are grown bough by bough. At startup `forest/atlas.rs` paints needle sprays,
hanging twigs, snow and bark into one texture. `forest/conifer.rs` bends cards of it
along each bough: a drooping spray on top, curtains hanging beneath, tufts facing
outward along it, and rounded mounds of snow, lit by their own shape, along it and its
side twigs. Every tree draws its form, taper, pitch, lean and fuller side from its
seed; the shortest are bushy saplings and the weather-damaged have gaps. A few old ones
are placed by hand, bare low down so that their trunks show in the drifts. Moonlight
reaching each bough through the crowns is worked out once and stored in the vertices.
Foliage alpha becomes multisample coverage, so nothing needs sorting, and sprays gain
coverage with distance to stay dense as the texture shrinks.

The audio loop combines filtered seeded noise for wind, louder and brighter in a gust, and for water with decaying
bubble oscillators. A two-second overlap smooths the loop seam. It is synthesized
at startup, never fetched. Output has a conservative gain and an explicit mute.

Ribbons has no loop: its motion strikes single strings, loaded when the piece is first shown,
and stays silent while a browser holds the sound's clock.

## Selection and scheduling

Manual mode pins a catalog entry. Shuffle mode hashes `floor(UTC seconds / 3600)`
with fixed 64-bit operations. Selection is recomputed every frame, so a resumed
browser catches up immediately. Clock synchronization is the operating system's
responsibility. The catalog contains the forest, Dice, Ribbons and Nacre. Manual selection uses keys or the
on-screen buttons. On the web those are HTML laid over the canvas (`web/controls.js`), since a
browser goes full screen only from its own click event; every button but full screen sends the canvas the
matching key press, and Rust reports back what is chosen and heard. A selection change stops the previous sound before starting
the selected piece's sound; mute persists through hourly changes. Visual and audio
crossfades remain future work. Dice owns its simulation, shader, and synthesis
under `src/pieces/dice/`.

## Screensaver integration

Steam Big Picture runs the web build as a local screensaver page. Steam owns the
idle timer, input dismissal, running-game check and sleep; the page owns only its
picture and sound. `data-screensaver` on the page starts sound as soon as the browser
allows it, caps the frame rate and never creates the controls. The hourly selection is the
gallery's.

The native `--screensaver` mode is a fullscreen launch with sound that exits on
input. A desktop without such a host needs an adapter that:

1. Uses the desktop's idle-inhibit and lock APIs and never competes with active media.
2. Launches the native executable on idle with the selected output and modest gain.
3. Stops it on input, lock, suspend, or loss of the display.

This repository does not install a background service.

## Validation boundaries

A release should record native and browser captures, frame timing, memory use,
audio peak/RMS and a listening review. A successful workstation run does not
establish ordinary-laptop performance. Realistic botanical structure is an art
goal. Current limits include reflections of trees that do not sway, an elk with no reflection, and water that does not lift at a rock. The procedural geometry remains an approximation rather
than scanned photorealism.
