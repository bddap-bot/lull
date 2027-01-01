varying vec3 At;
varying vec3 Faces;
varying vec3 On; // Across, along, and half as wide as the cells reach.
uniform vec4 Lens;
uniform vec3 Eye;
uniform vec3 Right;
uniform vec3 Up;
uniform vec3 Ahead;
uniform sampler2D State;
uniform sampler2D Flow;
uniform sampler2D BedSky;
uniform sampler2D BedLit;
uniform sampler2D Mirror;
uniform vec4 Sway;
uniform float Time;
uniform float Ice;

vec2 seen(vec3 p) { p-=Eye; return vec2(dot(p,Right)/Lens.x,dot(p,Up)/Lens.y)/dot(p,Ahead)*0.5+0.5; }
// Smooth between cells in its slope too, or the bed would be bent in steps.
float raised(vec2 on) {
 vec2 p=on*CELLS-0.5,i=floor(p),f=p-i,g=1.0-f;
 vec2 a=g*g*g/6.0,b=2.0/3.0-f*f*(1.0-0.5*f),d=f*f*f/6.0,c=1.0-a-b-d;
 vec2 m=a+b,n=c+d,lo=(i+b/m-0.5)/CELLS,hi=(i+d/n+1.5)/CELLS;
 vec4 q=vec4(texture2D(State,lo).x,texture2D(State,vec2(hi.x,lo.y)).x,texture2D(State,vec2(lo.x,hi.y)).x,texture2D(State,hi).x);
 vec4 v=texture2D(Flow,on);
 // Where it hurries it stands lower.
 return m.y*(m.x*q.x+n.x*q.y)+n.y*(m.x*q.z+n.x*q.w)-min(dot(v.xy,v.xy),20.0)/(2.0*GRAVITY)*0.55;
}
// Small ripples that go with the water: two sets, each fading out before it is stretched too far.
vec2 fine(vec2 q,vec2 v) {
 vec2 g=vec2(0);
 for(int k=0;k<2;k++) {
  float t=fract(Time*1.1+0.5*float(k)),w=1.0-abs(2.0*t-1.0);
  vec2 p=q-v*(t-0.5)/1.1+float(k)*7.3+floor(Time*1.1+0.5*float(k))*1.7;
  // Drawn out along the stream.
  float e=0.35;
  p*=9.0;
  float a=grain(p).x+0.5*grain(p*2.1).z;
  g+=w*vec2(grain(p+vec2(e,0)).x+0.5*grain((p+vec2(e,0))*2.1).z-a,grain(p+vec2(0,e)).x+0.5*grain((p+vec2(0,e))*2.1).z-a)/e;
 }
 return g;
}
vec3 mirrored(vec3 d) {
 // Nearer the level than this are only the banks, seen edge on.
 d.y=max(d.y,0.10);
 d/=abs(d.x)+abs(d.y)+abs(d.z);
 vec4 c=texture2D(Mirror,d.xz*0.5+0.5);
 return c.rgb/max(c.a,1e-3);
}

void main() {
 vec2 on=On.xy,e=2.0/CELLS;
 vec2 size=vec2(2.0*On.z,LONG);
 vec4 flow=texture2D(Flow,on);
 float deep=max(flow.z,0.0),speed=length(flow.xy);
 float h=raised(on);
 float l=raised(on-vec2(e.x,0)),r=raised(on+vec2(e.x,0)),n=raised(on-vec2(0,e.y)),f=raised(on+vec2(0,e.y));
 vec2 grad=vec2(r-l,f-n)/(2.0*e*size);
 float curl=(l+r-2.0*h)/(e.x*e.x*size.x*size.x)+(n+f-2.0*h)/(e.y*e.y*size.y*size.y);
 vec3 base=normalize(Faces);
 float steep=1.0-base.y;
 vec2 v=vec2(flow.x,-flow.y);
 float far=dot(At-Eye,Ahead);
 // Ice grows from the banks and wherever the water idles.
 float ice=smoothstep(0.0,0.07,Ice*1.55-0.42*speed*smoothstep(0.0,0.12,deep)-0.75*grain(At.xz*1.3).x-0.25*grain(At.xz*5.0).z-0.05)*smoothstep(0.02,0.09,deep);
 vec2 small=fine(vec2(At.x,-At.z-3.0*steep),v)*(0.010+0.034*smoothstep(0.4,3.5,speed)+0.10*smoothstep(0.05,0.4,steep))*mix(1.0,0.25,smoothstep(8.0,18.0,far));
 grad+=small;
 // It boils where the fall goes in.
 float boils=plunge(-At.z)*smoothstep(0.0,0.08,deep);
 grad+=boils*0.16*(vec2(grain(At.xz*6.0+Time*vec2(0.75,1.25)).x,grain(At.xz*6.0+Time*vec2(-1.0,1.5)+7.0).z)-0.5);
 // Where it ends there is no water to slope.
 grad*=smoothstep(0.0,0.07,deep);
 grad*=1.0-ice; grad+=ice*(grain(At.xz*4.0).xz-grain(At.xz*4.0+0.3).xz)*0.10;
 // No wave this small stands steeper.
 grad/=sqrt(1.0+dot(grad,grad)*35.0);
 vec3 normal=normalize(base-vec3(grad.x,0,-grad.y));
 vec3 d=normalize(At-Eye);
 // What the bed shows, moved as far as this slope bends the way to it.
 vec3 flat_=refract(d,base,0.75),bent=refract(d,normal,0.75);
 float reach=min(deep,0.6);
 // Less than it would be, for a bed bent as far as ripples can is drawn out into bands.
 vec3 aside=(bent/max(0.2,-bent.y)-flat_/max(0.2,-flat_.y))*reach*0.5;
 vec2 here=seen(At),there=here+(seen(At+aside)-here);
 vec4 sky=texture2D(BedSky,there),lit=texture2D(BedLit,there);
 if(sky.a<0.4) { sky=texture2D(BedSky,here); lit=texture2D(BedLit,here); }
 // Ripples too small to be drawn stir what is seen through them.
 for(int k=0;k<4;k++) {
  vec2 o=(k<2?vec2(1.0,0.35):vec2(-0.35,1.0))*(mod(float(k),2.0)<0.5?1.0:-1.0)*(0.0012+0.0022*smoothstep(0.2,2.5,speed))*9.0/far;
  sky+=texture2D(BedSky,there+o); lit+=texture2D(BedLit,there+o);
 }
 vec3 dim=sky.rgb/max(sky.a,1e-3),bright=lit.rgb/max(sky.a,1e-3);
 vec3 below=At+bent*reach;
 float sun=dapple(below,Sway);
 float bends=reach*0.20*curl,gather=1.0-0.45*bends/(1.0+abs(bends));
 vec3 color=(dim+bright*0.8*sun*gather)*0.80;
 // What it mirrors.
 float slant=max(0.10,-dot(d,normal));
 float share=0.03+0.97*pow(max(0.0,1.0-slant),3.2);
 vec3 back=reflect(d,normal);
 // Waves too small to be drawn blur it.
 vec3 image=vec3(0);
 for(int k=0;k<6;k++) {
  float turn=float(k)*2.4; vec2 swing=vec2(cos(turn),sin(turn))*0.24*sqrt((float(k)+0.5)/6.0);
  image+=min(mirrored(back+vec3(swing.x,0.0,swing.y)),Above*1.6)/6.0;
 }
 color=mix(color,image,share);
 // Farther off a pixel holds many facets.
 float facets=smoothstep(8.0,20.0,far),glint=pow(clamp(dot(back,Sun),0.0,1.0),mix(420.0,220.0,facets))*mix(80.0,34.0,facets)+pow(clamp(dot(back,Sun),0.0,1.0),90.0)*1.2;
 float open=smoothstep(0.0,0.05,dot(bright,vec3(1)));
 color+=Sunlight*glint*share*dapple(At,Sway)*open;
 vec3 white=Above*0.55+Sunlight*0.25*dapple(At,Sway)*open;
 // Where it falls it is a clear sheet, drawn into threads that whiten on their way down.
 float falls=smoothstep(0.08,0.35,steep);
 if(falls>0.0) {
  float down=1.0-fallen(-At.z);
  // Rates in quarters, for the noise to come round when the time does.
  // The threads hardly change their places; what breaks them up runs down them.
  float sideways=0.22*(grain(vec2(At.x*2.3,At.y*0.9)).x-0.5);
  vec2 q=vec2(At.x+sideways,At.y);
  float wide=grain(vec2(q.x*4.3,Time*0.25+q.y*0.3)).x,thin=grain(vec2(q.x*17.0+9.0,Time*0.5+q.y*0.7)).z;
  float drops=grain(vec2(q.x*26.0,Time*14.0+q.y*3.5)).x;
  float torn=grain(vec2(q.x*9.0+3.0,Time*5.5+q.y*2.3)).z;
  float threads=smoothstep(0.52,0.88,wide)*0.45+smoothstep(0.55,0.95,thin)*(0.20+0.60*wide)+0.55*(drops-0.5)*wide;
  threads*=mix(1.0,smoothstep(0.30,0.62,torn),0.75*smoothstep(0.25,0.9,down));
  color=mix(color,white,falls*clamp(threads,0.0,1.0)*smoothstep(0.05,0.8,down)*(0.16+0.52*down));
 }
 // Froth, in tatters that are carried off as they thin.
 if(boils>0.0) {
  for(int k=0;k<2;k++) {
   float age=fract(Time*1.25+0.5*float(k)),born=floor(Time*1.25+0.5*float(k)); vec2 p=At.xz-vec2(0.0,0.45)*age+born*vec2(3.1,1.7)+float(k)*9.0;
   float rough=0.55*grain(p*3.3).x+0.45*grain(p*9.0).z;
   color=mix(color,white,smoothstep(0.40,0.85,rough)*boils*(1.0-abs(2.0*age-1.0))*0.28);
  }
 }
 // Foam, whose bubbles are too small to be told apart.
 color=mix(color,white,0.38*max(0.0,texture2D(State,on).z*(1.0-falls)-0.27));
 vec3 frozen=Above*vec3(0.50,0.55,0.58)*(0.75+0.5*grain(At.xz*3.0).x)+Sunlight*0.10*sun;
 color=mix(color,mix(frozen,image,share),ice*0.80);
 gl_FragColor=vec4(color,1);
}
