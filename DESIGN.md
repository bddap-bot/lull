# Collection design

The Rust library holds UTC-hour selection and audio synthesis. The executable
owns the window, input, selection state, and sound lifecycle. A piece module
constructs its static geometry once, uploads immutable GPU buffers, and draws
time-dependent details each frame.
Macroquad supplies OpenGL/WebGL, native audio, and Web Audio from one codebase.

The forest uses triangulated rolling snowbanks and branch-level conifer sprays,
with snowy upper surfaces, distance haze, animated water, stars, snowfall and a
subtle auroral veil. The elk crosses for 24 seconds in a nine-minute cycle, first
appearing after 90 seconds. It is a distant silhouette, not a detailed animal
model. A very slow, bounded camera drift preserves the composition without navigation.
Snow lighting includes baked directional tree shadows; water highlights advect
through procedural eddies. Needle density decreases with distance.

The audio loop combines filtered seeded noise for wind and water with decaying
bubble oscillators. A two-second overlap smooths the loop seam. It is synthesized
at startup, never fetched. Output has a conservative gain and an explicit mute.

## Selection and scheduling

Manual mode pins a catalog entry. Shuffle mode hashes `floor(UTC seconds / 3600)`
with fixed 64-bit operations. Selection is recomputed every frame, so a resumed
browser catches up immediately. Clock synchronization is the operating system's
responsibility. There is one catalog entry in the first release. Future pieces
need lifecycle dispatch, crossfades, and distinct audio as they are registered.

## Native screensaver integration

The native `--screensaver` mode is a launchable fullscreen preview with sound and
input-to-exit behavior. An eventual desktop adapter should:

1. Use the desktop's idle-inhibit and lock APIs, never compete with active media.
2. Launch the native executable on idle with the selected output and modest gain.
3. Select the same UTC-hour catalog as the browser, including on wake/resume.
4. Stop on input, lock, suspend, or loss of the display; restore prior audio state.
5. Provide enable/disable, mute, display choice, and a manual preview.

Desktop packaging, idle integration, and machine-specific installation are
separate epic items. This repository does not install a background service.

## Validation boundaries

A release should record native and browser captures, frame timing, memory use,
audio peak/RMS and a listening review. A successful workstation run does not
establish ordinary-laptop performance. Realistic botanical structure is an art
goal. Current limits include angular snow on branches, simplified tree tiers,
clean stream banks and imperfect boulder contact. The procedural geometry
remains an approximation rather than scanned photorealism.
