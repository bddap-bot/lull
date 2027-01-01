// The line, the pegs on it and the post: round or square things, lit by how they face.
attribute vec3 position;
attribute vec3 normal;
attribute vec3 tint;
varying vec3 P;
varying vec3 N;
varying vec3 Tint;
void main() { P=position;N=normal;Tint=tint;gl_Position=View*vec4(position,1.0); }
