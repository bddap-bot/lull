#version 100
precision highp float;
uniform float Time;
uniform vec2 Resolution;
varying vec2 uv;
float hash(vec2 p){return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453);}
void main(){
 vec2 p=gl_FragCoord.xy/Resolution;
 vec3 col=mix(vec3(0.085,0.139,0.211),vec3(0.008,0.021,0.048),smoothstep(0.3,1.0,p.y));
 vec2 m=(p-vec2(0.66,0.77))*vec2(Resolution.x/Resolution.y,1.0);
 float d=length(m);
 col+=vec3(0.24,0.34,0.44)*exp(-d*10.0)*0.48;
 float moon=1.0-smoothstep(0.022,0.0235,d);
 float crater=0.91-0.12*exp(-length(m-vec2(-0.008,0.004))*110.0)+0.025*sin(m.x*170.0+sin(m.y*220.0)*2.0);
 col=mix(col,vec3(0.85,0.91,0.94)*crater,moon);
 vec2 cell=floor(p*vec2(420.0,240.0));
 float star=step(0.996,hash(cell))*pow(max(0.0,1.0-length(fract(p*vec2(420.0,240.0))-0.5)*2.0),8.0);
 col+=star*smoothstep(0.46,0.8,p.y)*(0.4+0.2*sin(Time*0.25+hash(cell)*60.0));
 float curtain=0.78+0.045*sin(p.x*6.0+Time*0.008)+0.016*sin(p.x*19.0-Time*0.015);
 float aurora=exp(-abs(p.y-curtain)*65.0)*smoothstep(0.0,0.5,p.x)*(1.0-smoothstep(0.75,1.0,p.x));
 col+=vec3(0.017,0.054,0.048)*aurora;
 float cloud=sin(p.x*13.0+p.y*29.0+Time*0.004)+0.45*sin(p.x*37.0-p.y*18.0-Time*0.006);
 col+=vec3(0.028,0.039,0.052)*smoothstep(0.5,1.3,cloud)*exp(-abs(p.y-0.65)*6.0);
 float ridge=0.405+0.018*sin(p.x*24.0)+0.012*sin(p.x*47.0+1.0);
 col=mix(col,vec3(0.07,0.109,0.164),1.0-smoothstep(ridge,ridge+0.004,p.y));
 gl_FragColor=vec4(col,1.0);
}
