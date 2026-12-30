# Vale · Open ring

Late afternoon over a lake in wooded hills, on the inner side of a ring world. The ground
ahead does not end at a horizon. It goes on into the haze, comes out above the clouds with
seas, weather and dry country on it, and climbs overhead between two walls.

## The ring

- The ring's radius is 1000 km. It turns once in 33.4 minutes, which presses with 9.81 m/s² on
  its floor.
- The floor is 500 km wide. No roof holds the air in: the walls are 100 km high, twelve times the
  height over which air thins by e.
- The floor seen at an angle above the horizontal lies twice that angle round the ring. At 30°
  you look 1000 km off, at land that stands tilted 60° to your own.
- The ring's axis does not point at the sun. Light comes in over a wall from mirrors that keep off
  the axis, 30° high, and turn with the world, so shadows keep still. The wall on that side shades
  the first 159 km of the floor, where the ring overhead still sheds a tenth as much.

Artistic license: it stays that hour. The piers are kilometres wide.

## The walls

Before there was air they set 152 feet round each rim, a little over 41 km apart.
On each foot a climbing foundry grew a hollow pier, and between piers the foundries
hung four slabs at a time. They went all the way round before climbing another 10 km.
Ten rounds closed the wall. The projecting lips of the moulds stayed on as ties.
The piers take the thrust of the air. Their twin rails still carry the inspection lifts
to the bright sheds at the crown. Below the snow line rain has washed dark fans down
from the joints. Above the weather you can still tell one pour from the next.

## The land

Water made it. A map 25 km wide that meets itself at its edges starts as noise. The ground rises,
every cell drains down its steepest side, and rivers cut it in proportion to the root of the
ground they drain, with slopes no steeper than the rock stands. Whole steps are solved at once
from the river mouths upward, first on 128 cells a side and then on 256, 512 and 1024, and the
soil creeps. Ravines, spurs, lakes and beaches come of that. That takes some
ten seconds, a little of each frame, while mist lies on the lake.

## The picture

The eye stands still, and so does the light. That is what pays for the picture: the scene is
*developed* like a plate, a square at a time, by a shader far too slow to run
each frame.

- Rays march over the land. Within a few kilometres every tree is there, spruce or broad-leaved,
  by its own height and width, and shades its neighbors and the ground.
- The air scatters blue by molecules and white by dust, both thinner with height, along 40 steps
  of every ray, whether it ends on a hill or on a sea 1400 km off.
- Two plates are kept, what the sun lights and what the sky lights, with how far each point is. So
  the clouds' shadows can cross the first and leave the second.

Each frame lays over them what moves:

- **Clouds** with flat bases and lumpy tops, marched through in full, a 120th of a picture at a
  time. Every five seconds a new picture is ready; the one before is carried along the wind until the
  next has faded in. They shade the hills and stand in the lake.
- **Gusts** cross the slopes, and the treetops lean. Ripples bend what the lake mirrors.
- **Mist** lies over the water in slow banks. While the land is still being made, it hides it.

A film's response gives the light its shoulder and the shade its toe.

## Sound

All of it is synthesized. The gust that moves the treetops is the one heard in them. Thrushes sing
less the harder it blows, a cuckoo calls from the far shore, and the hills give each call back. A
slow open chord comes every quarter minute or so.

## Limits

Trees on the slopes across the lake are a texture of trees. Clouds drift and do not grow. In a wide
window the far parts of the map repeat, though they are bent and warped apart.
Small changes in a browser window crop or reveal the edges while the picture keeps developing.
A turn or a larger change starts a new view. The hills come into focus in stages and the clouds
return as the sky fills in. How long this takes depends on the renderer.
