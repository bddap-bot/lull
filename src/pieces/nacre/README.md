# Nacre · Cylinder garden

An estuary seen from among tall fan canopies, inside a sealed rotating cylinder.
Coral earth, celadon water and ivory foliage are drawn as an engraved mineral
landscape. The banks rise into the sky; transverse ribs and the endcap make the
built world visible.

The surface is a cylindrical equipotential, not a flat plane with an arc pasted
behind it. Procedural relief and channels use angular and axial coordinates; the near
vegetation is rooted on that curved terrain. A bounded terrain trace resolves
near relief and ribs, backed by an analytic cylinder intersection for distant or
grazing rays. A grid traversal intersects stems and scallop-clipped paraboloid
canopies analytically, avoiding a per-leaf distance-marching budget. Contour engraving follows elevation; crosshatching follows
the surface and its light. Each fan uses one scalloped outline for its silhouette and its fine gold rim.
The veins fold about the centre of each lobe. Four short fans on the submerged
bank cup upwards, opposite to the droop of the trees.

At the end of the cylinder two sets of arcs interlace on a rose window.
The spokes, beads and lobes share a twelvefold division. The water picks up the
colour of that light in broken bands where the ripple normals turn towards it.
This is a directional highlight, without a second trace of the window or trees.

Motion combines crossed water ripples, slowly swaying foliage and slow camera drift.
Wave phases use the deep-water relation ω²=g|k|, with wave vectors expressed in
metres; the finer crossed component has four times the wave number and twice
the angular frequency. Their amplitude follows the same swell as the sound.
Independent phases are reduced in double precision before reaching the shader,
so they retain precision over long runs. No scene reset occurs at an hour boundary.
The sound consists of seeded, filtered water noise and short, falling-frequency
bubbles. Ten-second washes overlap at irregular intervals, with strength taken
from the same slow swell that moves the foliage. Every wash has silent ends;
eight reusable washes form an irregular schedule rather than a single whole-scene loop.

## Scale and physics

One scene unit represents 100 metres. The cylinder has an 8 km inner radius;
the visible endcap is 19.8 km ahead of the eye. At 9.81 m/s² on the inner surface,
its angular speed is √(g/R): one rotation in about 179 seconds, or 0.33 rpm.
Water rests on a cylinder of constant radius because the centrifugal potential
is −ω²r²/2. Gravity falls linearly to zero at the axis.

For isothermal air at 288 K and a dry-air gas constant of 287 J/(kg·K), the pressure at radius r relative to surface pressure
is exp[−ω²(R²−r²)/(2 R_air T)]. At the axis this is approximately 0.622. This is a
sealed pressure vessel; spin alone does not retain its atmosphere. Rotating
settlement geometry and pressure loading are discussed in
[NASA's settlement design study](https://settlement.nss.org/75SummerStudy/Chapt4.html).
The scale checks calculate the acceleration, rotation period and pressure ratio.
The camera and landscape share a co-rotating frame; no atmospheric circulation
or free-falling body is simulated.

Artistic licence: the fan vegetation is fantastically large (roughly 20–150 m),
the palette is a printmaking interpretation, and haze is an artistic extinction
law, not a spectral atmosphere simulation. Rib spacing is 2.4 km; the ribs are
architectural cues, not a structural stress solution. The etched ripples are
surface normals and pigment, not a fluid simulation. The sealed endcap is depicted as luminous, with stylized fixed lighting.
No exterior mirror orbit or day/night system is simulated.
