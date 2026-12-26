#version 100
precision highp float;
uniform float Time;
uniform vec2 Resolution;
varying vec2 uv;
float hash(vec2 p){return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453);}
// Whole numbers all the way, since neighbouring cells must agree exactly.
float whole(vec2 cell){
 cell=mod(cell,289.0);
 float x=mod((cell.x*34.0+1.0)*cell.x,289.0)+cell.y;
 return mod((x*34.0+1.0)*x,289.0)/289.0;
}
float drifted(vec2 p){
 vec2 cell=floor(p),f=fract(p);
 f=f*f*(3.0-2.0*f);
 return mix(mix(whole(cell),whole(cell+vec2(1.0,0.0)),f.x),mix(whole(cell+vec2(0.0,1.0)),whole(cell+1.0),f.x),f.y);
}
void main(){
 vec2 p=gl_FragCoord.xy/Resolution;
 vec3 col=mix(vec3(0.085,0.139,0.211),vec3(0.008,0.021,0.048),smoothstep(0.3,1.0,p.y));
 vec2 m=(p-vec2(0.66,0.77))*vec2(Resolution.x/Resolution.y,1.0);
 float d=length(m);
 // High, thin cloud drifts across, lit where it nears the moon.
 vec2 aloft=vec2(p.x*Resolution.x/Resolution.y-Time*0.0035,p.y*2.6+0.12*sin(p.x*5.0+Time*0.01))*3.2;
 float veil=0.55*drifted(aloft)+0.30*drifted(aloft*2.3+7.0-vec2(Time*0.004,0.0))+0.15*drifted(aloft*5.1+3.0);
 veil=smoothstep(0.44,0.80,veil)*smoothstep(0.36,0.62,p.y);
 col+=vec3(0.24,0.34,0.44)*exp(-d*10.0)*(0.48+0.35*veil)+veil*(vec3(0.013,0.021,0.032)+vec3(0.10,0.14,0.18)*exp(-d*4.5));
 float moon=1.0-smoothstep(0.022,0.0235,d);
 float crater=0.91-0.12*exp(-length(m-vec2(-0.008,0.004))*110.0)+0.025*sin(m.x*170.0+sin(m.y*220.0)*2.0);
 col=mix(col,vec3(0.85,0.91,0.94)*crater*(1.0-0.14*veil),moon);
 vec2 cell=floor(p*vec2(420.0,240.0));
 float star=step(0.996,hash(cell))*pow(max(0.0,1.0-length(fract(p*vec2(420.0,240.0))-0.5)*2.0),8.0);
 col+=star*(1.0-0.8*veil)*smoothstep(0.46,0.8,p.y)*(0.4+0.2*sin(Time*0.25+hash(cell)*60.0));
 float curtain=0.78+0.045*sin(p.x*6.0+Time*0.022)+0.016*sin(p.x*19.0-Time*0.041)+0.006*sin(Time*0.047);
 float aurora=exp(-abs(p.y-curtain)*65.0)*smoothstep(0.0,0.5,p.x)*(1.0-smoothstep(0.75,1.0,p.x));
 col+=vec3(0.017,0.054,0.048)*aurora*(1.0+0.35*sin(Time*0.055+p.x*4.0));
 float ridge=0.405+0.018*sin(p.x*24.0)+0.012*sin(p.x*47.0+1.0);
 col=mix(col,vec3(0.07,0.109,0.164),1.0-smoothstep(ridge,ridge+0.004,p.y));
 gl_FragColor=vec4(col,1.0);
}
