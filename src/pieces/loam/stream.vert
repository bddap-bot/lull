#version 100
attribute vec3 position;
attribute vec3 normal;
attribute vec3 on;
uniform vec4 Lens;
uniform vec3 Eye;
uniform vec3 Right;
uniform vec3 Up;
uniform vec3 Ahead;
varying highp vec3 At;
varying highp vec3 Faces;
varying highp vec3 On;
void main() {
 At=position; Faces=normal; On=on;
 vec3 p=position-Eye;
 gl_Position=vec4(dot(p,Right)/Lens.x,dot(p,Up)/Lens.y,0.0,dot(p,Ahead));
}
