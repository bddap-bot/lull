#version 100
attribute vec3 position;
attribute vec4 color0;
varying lowp vec4 Tint;
void main() { gl_Position = vec4(position, 1.0); Tint = color0; }
