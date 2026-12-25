#version 100
precision highp float;
varying lowp vec4 tint;
varying vec3 world;
void main(){
 float grain=fract(sin(dot(floor(world.xz*130.0),vec2(127.1,311.7)))*43758.5453);
 float snow=smoothstep(0.22,0.45,tint.r);
 vec3 col=tint.rgb*(1.0+snow*(grain-0.5)*0.07);
 col+=vec3(0.13,0.16,0.18)*step(0.997,grain)*snow;
 gl_FragColor=vec4(col,tint.a);
}
