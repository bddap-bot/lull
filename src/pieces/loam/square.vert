#version 100
attribute vec2 position;
varying highp vec2 At;
void main() { At=position*0.5+0.5; gl_Position=vec4(position,0,1); }
