# Dice · Inner light

Five Platonic solids turn in a dark blue field. A tilted, off-axis perspective camera lets nearby
solids grow large enough to look into. Their bronze frames carry repeating leaf
and vine incisions with finer secondary veins between polished rails. Uneven inner-edge light reflects
through twelve mirror intersections, losing brightness and sharpness with
each bounce. Warm reflected frames and a faint colored haze give the interior
rooms depth. All geometry, shading and audio are procedural.

The shader uses the tetrahedral A3, octahedral B3 and icosahedral H3 reflection
groups. The face hit chooses a coset chart; two in-face mirror folds and an
absolute coordinate select the face-center / edge-midpoint / vertex chamber.
This factors the full group into the face orbit and its dihedral stabilizer:
24 chambers for the tetrahedron, 48 for the cube and octahedron, and 120 for the
dodecahedron and icosahedron. Edge distance and ornament need only one edge in
that chamber, replacing a search through every face at every bounce. The
irregular light grain stays in the original coordinates, so the emitters retain
their variations. The carving now mirrors consistently across each edge midpoint.

The cube alone unfolds into a Euclidean lattice of these regular solids. Its
straight ray crosses successive lattice walls; a triangle wave folds the hits
back into the cube. The other four still trace physical face-plane reflections:
their finite central symmetry groups do not make an infinite tiling by reflected
solid faces. There is no claim of unlimited reflections. Dual pairs share a
reflection group, and the geometry retains the golden-ratio coordinates for the
icosahedral pair. Tests check whole-solid symmetry, folded coordinates against
an exhaustive edge search, and the cube lattice against repeated reflections.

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
