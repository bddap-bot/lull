precision highp float;
varying vec2 At;
uniform sampler2D From;
void main() { gl_FragColor=texture2D(From,At); }
