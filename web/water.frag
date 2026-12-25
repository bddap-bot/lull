#version 100
precision highp float;
uniform float Time;
varying vec3 world;
float hash(vec2 p) { return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453); }
float noise(vec2 p) {
 vec2 cell=floor(p), f=fract(p); f=f*f*(3.0-2.0*f);
 return mix(mix(hash(cell),hash(cell+vec2(1,0)),f.x),mix(hash(cell+vec2(0,1)),hash(cell+vec2(1,1)),f.x),f.y);
}
void main(){
 vec2 flow=vec2(world.x*1.3,world.z*1.8-Time*0.48);
 float eddy=noise(flow)+0.4*noise(flow*2.3+vec2(3.7,Time*0.17));
 float wave=sin(world.z*12.0+world.x*3.7+eddy*9.0-Time*2.4);
 float detail=sin(world.z*23.7-world.x*9.3+eddy*5.0-Time*3.5);
 float shine=pow(max(0.0,wave*0.65+detail*0.35),6.0)*smoothstep(0.35,0.9,eddy);
 float band=exp(-pow((world.x-0.19*(14.0-world.z))/2.8,2.0));
 vec3 col=vec3(0.035,0.070,0.105)+vec3(0.38,0.49,0.59)*shine*(0.10+0.90*band);
 col+=vec3(0.024,0.039,0.054)*eddy+vec3(0.025,0.038,0.05)*band;
 float fog=1.0-exp(-pow(abs(world.z-12.0)/64.0,2.0));
 gl_FragColor=vec4(mix(col,vec3(0.078,0.125,0.19),fog),1.0);
}
