#version 100
precision highp float;
uniform float Time;
varying vec3 world;
void main(){
 float warp=sin(world.x*2.3+world.z*0.71)+0.4*sin(world.x*7.1-world.z*1.3);
 float wave=sin(world.z*19.0+warp*2.0+Time*1.6);
 float detail=sin(world.z*31.7-world.x*4.3+Time*2.2);
 float shine=pow(max(0.0,wave*0.7+detail*0.3),9.0);
 float band=exp(-pow((world.x-1.2-0.6*sin(world.z*0.2))/1.6,2.0));
 vec3 col=vec3(0.028,0.060,0.084)+vec3(0.22,0.31,0.39)*shine*(0.1+0.9*band);
 col+=vec3(0.018,0.029,0.038)*(0.5+0.5*sin(world.z*0.6+warp+Time*0.25));
 float fog=1.0-exp(-pow(abs(world.z-12.0)/64.0,2.0));
 gl_FragColor=vec4(mix(col,vec3(0.078,0.125,0.19),fog),1.0);
}
