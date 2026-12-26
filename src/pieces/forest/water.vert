attribute vec3 position;
// Across and down the current, depth, and how far inside the ice.
attribute vec4 current;
// The way it runs, the moonlight the banks let through, and how far beneath the lip.
attribute vec4 way;
// Downstream of and beside the nearest rock, one at its waterline, and how much of its wake is felt.
attribute vec3 rock;
uniform mat4 mvp;
varying vec3 world;
varying vec4 run;
varying vec4 heading;
varying vec3 wake;
varying vec2 moonward;
void main(){
 gl_Position=mvp*vec4(position,1.0);
 world=position;
 run=current;
 heading=way;
 wake=rock;
 moonward=(FROM_MOON*vec4(position,1.0)).xy*0.5+0.5;
}
