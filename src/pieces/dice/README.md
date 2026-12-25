# Dice · Inner light

Five Platonic solids turn in a dark blue field. A tilted, off-axis perspective camera lets nearby
solids grow large enough to look into. Their bronze frames carry repeating leaf
and vine incisions between polished rails. Uneven inner-edge light reflects
through eight face-plane intersections, losing brightness and sharpness with
each bounce. Warm reflected frames and a faint colored haze give the interior
rooms depth. All geometry, shading and audio are procedural.

The renderer and collision detector share the same convex geometry. Separating
axes include face normals and edge cross products. Support features determine
the contact point; frictionless impulses with unit restitution exchange linear
and angular motion. The uniform regular solids have isotropic inertia computed
from their volume, so free rotation needs no torque integration. The fixed
120 Hz simulation interpolates positions and orientations for smooth display
frames and resolves contacts at the end of each step; small substep
penetrations are possible. There is no energy normalization, velocity damping,
or positional correction. Tests cover six simulated hours of total kinetic
energy, off-center spin transfer and momentum, and separation despite overlapping
bounding spheres.

The softly audible stereo bed combines five slowly modulated oscillator voices. Every
carrier, modulation and pan frequency completes an integer number of cycles in
the 96-second buffer, making the signal and its derivatives periodic at the seam.
The continuous bed leaves contact silent, preserving an unhurried visual rhythm.
There are no sampled or downloaded assets.

Native: `cargo run --release -- --dice`. Browser: `?piece=dice`.
The gallery's 2 key and Dice button select the same entry.
