#version 100
attribute vec2 position;
attribute vec4 seed;
uniform vec4 Lens;
uniform vec2 Size;
uniform vec3 Eye;
uniform vec3 Right;
uniform vec3 Up;
uniform vec3 Ahead;
uniform vec4 Sway;
uniform vec4 Kind;
uniform vec4 Times; // The time, how long the shutter is open, how brightly it glows, and how much of it is there.
varying highp vec3 Place;
varying highp vec2 On;
varying highp float Cover;
varying highp float Glow;
void main() {
 On=position;
 // A box before the eye that what drifts out of one side of comes back into at the other.
 float t=Times.x; vec3 box=vec3(26,11,30);
 float fall=Kind.y*(0.7+0.6*seed.w);
 vec3 p=seed.xyz*box;
 p.y-=t*fall; p.x+=t*0.35*(0.4+seed.y)*step(0.05,fall);
 float a=t*(0.5+seed.w)*(0.6+0.5*Kind.z)+seed.x*40.0;
 vec3 wander=vec3(sin(a)+0.5*sin(a*2.3+1.0),0.6*sin(a*1.7+2.0),cos(a*0.8)+0.4*sin(a*3.1));
 p=mod(p,box); 
 p+=wander*Kind.z*0.6+vec3(-13.0,-0.5,-33.0);
 Place=p;
 // Each flashes in its own time and is dark between.
 float beat=fract(t*(0.25+0.15*seed.y)+seed.x*17.0);
 float flash=smoothstep(0.0,0.10,beat)*(1.0-smoothstep(0.12,0.42,beat));
 Glow=Times.z*flash;
 vec3 q=p-Eye; float far=dot(q,Ahead);
 float real=Kind.x*(0.6+0.8*seed.z)/far,blur=Lens.z*abs(far-Lens.w)/Lens.w/far,least=1.8*Lens.y*2.0/min(Size.y,1080.0);
 float wide=max(sqrt(real*real+blur*blur),least);
 Cover=min(1.0,real*real/(wide*wide))*(Kind.y>1.0?smoothstep(6.0,9.0,far):1.0);
 if(Times.z>0.0) wide*=7.0;
 // Drawn out by how far it falls while the shutter is open.
 float smear=fall*Times.y/far;
 vec2 at=vec2(dot(q,Right),dot(q,Up))/far+position*vec2(wide,wide+smear);
 Cover*=Times.w*wide/(wide+smear)*(Times.z>0.0?flash:1.0);
 float in_=step(seed.w,Kind.w)*step(2.5,far);
 gl_Position=in_>0.5?vec4(at/Lens.xy,0,1):vec4(2,2,2,1);
}
