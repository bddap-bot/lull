#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
uniform mat4 Model;
uniform mat4 Projection;
varying vec3 world;
void main(){world=position;gl_Position=Projection*Model*vec4(position,1.0);}
