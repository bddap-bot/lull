#version 100
attribute vec3 position;
attribute vec4 color;
uniform mat4 mvp;
varying lowp vec4 tint;
varying vec3 world;
void main(){gl_Position=mvp*vec4(position,1.0);tint=color;world=position;}
