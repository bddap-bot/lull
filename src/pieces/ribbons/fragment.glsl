#version 100
varying lowp vec4 Tint;
void main() { gl_FragColor = vec4(Tint.rgb * Tint.a, Tint.a); }
