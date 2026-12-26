# Collection design

The Rust library holds UTC-hour selection and audio synthesis. The executable
owns the window, input, selection state, and sound lifecycle. A piece module
constructs its static geometry once, uploads immutable GPU buffers, and draws
time-dependent details each frame.
Macroquad supplies OpenGL/WebGL, native audio, and Web Audio from one codebase.

The forest uses triangulated rolling snowbanks, with distance haze, animated water,
stars, snowfall and a subtle auroral veil. The elk crosses for 24 seconds in a
nine-minute cycle, first appearing after 90 seconds. It is a distant silhouette, not a
detailed animal model. A very slow, bounded camera drift preserves the composition
without navigation. Snow lighting includes baked directional tree shadows; water
highlights advect through procedural eddies.

Conifers are grown bough by bough. At startup `forest/atlas.rs` paints needle sprays,
hanging twigs, snow and bark into one texture. `forest/conifer.rs` bends cards of it
along each bough: a drooping spray on top, curtains hanging beneath, tufts facing
outward along it, and rounded mounds of snow, lit by their own shape, along it and its
side twigs. Every tree draws its form, taper, pitch, lean and fuller side from its
seed; the shortest are bushy saplings and the weather-damaged have gaps. Moonlight
reaching each bough through the crowns is worked out once and stored in the vertices.
Foliage alpha becomes multisample coverage, so nothing needs sorting, and sprays gain
coverage with distance to stay dense as the texture shrinks.

The audio loop combines filtered seeded noise for wind and water with decaying
bubble oscillators. A two-second overlap smooths the loop seam. It is synthesized
at startup, never fetched. Output has a conservative gain and an explicit mute.

## Selection and scheduling

Manual mode pins a catalog entry. Shuffle mode hashes `floor(UTC seconds / 3600)`
with fixed 64-bit operations. Selection is recomputed every frame, so a resumed
browser catches up immediately. Clock synchronization is the operating system's
responsibility. The catalog contains the forest and Dice. Manual selection uses keys or the
on-screen buttons. A selection change stops the previous sound before starting
the selected piece's sound; mute persists through hourly changes. Visual and audio
crossfades remain future work. Dice owns its simulation, shader, and synthesis
under `src/pieces/dice/`.

## Screensaver integration

Steam Big Picture runs the web build as a local screensaver page. Steam owns the
idle timer, input dismissal, running-game check and sleep; the page owns only its
picture and sound. `data-screensaver` on the page starts sound as soon as the browser
allows it, caps the frame rate and hides the overlay. The hourly selection is the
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
goal. Current limits include motionless boughs, clean stream banks and imperfect
boulder contact. The procedural geometry
remains an approximation rather than scanned photorealism.
