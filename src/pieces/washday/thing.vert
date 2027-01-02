// The lines, the pegs on them and the post.
attribute vec3 position;
attribute vec3 normal;
attribute vec3 tint;
attribute vec3 place;
varying vec3 P;
varying vec3 N;
varying vec3 Tint;
varying vec3 Place;
void main() { P=position;N=normal;Tint=tint;Place=place;gl_Position=View*vec4(position,1.0); }
