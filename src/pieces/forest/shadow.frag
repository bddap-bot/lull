#version 100
precision highp float;
uniform sampler2D Atlas;
varying vec2 uv;
varying vec4 lit;
void main(){gl_FragColor=vec4(vec3(1.0-texture2D(Atlas,uv).a),1.0);}
