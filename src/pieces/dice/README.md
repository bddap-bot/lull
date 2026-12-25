# Dice · Inner light

Five Platonic solids turn in a dark blue field. Their outer edge frames carry
procedural scrollwork and bead engravings; their inner edges emit uneven light.
The faces admit an exterior viewing ray, then reflect that ray seven times inside
the convex solid. Each bounce intersects the actual face planes, samples the edge
emission there, and reflects the direction. There are no environment maps or
pre-rendered reflections.

The amber, ice-blue, violet and sea-glass palette, engraved metallic frames,
negative space, and slowly breathing glass-like tones form the piece's visual
and sonic interpretation. All geometry, shading and audio are generated locally.

Motion uses analytic collision times for conservative enclosing spheres, with
unequal masses and unit restitution. These envelopes prevent interpenetration;
they are not face-to-face rigid-polyhedron contacts. Their impulses pass through
the centers, so angular velocities remain constant. The energy test includes
translation and rotation and runs six simulated hours without renormalization.

The stereo soundscape combines five softly modulated oscillator voices. Every
carrier, modulation and pan frequency completes an integer number of cycles in
the 96-second buffer, making the signal and its derivatives periodic at the seam.
There are no samples, random starts, sharp attacks or downloaded assets.

Native: `cargo run --release -- --dice`. Browser: `?piece=dice`.
The gallery's 2 key and Dice button select the same entry.
