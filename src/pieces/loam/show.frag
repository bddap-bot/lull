// The picture as it is seen now: what is developed, lit again by the sun as it comes through the
// crowns this moment, with the creek and the air put in.
varying vec2 At;
uniform vec4 Lens;
uniform vec2 Size;
uniform vec3 Eye;
uniform vec3 Right;
uniform vec3 Up;
uniform vec3 Ahead;
uniform vec4 Sway;
uniform float Time;
uniform vec4 Crop; // How much of each plate shows on this screen.
uniform vec2 Made; // How much of the first picture is, and how plainly that is told.
uniform vec4 Air;  // Mist, exposure, the light of the day, how far the mist before the first picture has lifted.
uniform sampler2D Sky;
uniform highp sampler2D Lit;
uniform sampler2D Stream; // The light of the creek, and how much sun there is on everything.
uniform sampler2D Flying; // Leaves and motes in the air, and how much of a pixel they cover.
#ifdef PASSING
uniform vec3 SunA;
uniform vec3 SunlightA;
uniform vec3 AboveA;
uniform vec2 AirA;
uniform vec3 Passed; // How far; how much of the picture before is gone; and how it goes: 0 all at once,
 // 1 each thing of the next in its own moment and what stands in the darkest, 2 each mushroom that comes up in its own time.
uniform sampler2D SkyA;
uniform highp sampler2D LitA;
uniform sampler2D StreamA;
uniform highp sampler2D Order;
#endif

// How far off things are is not to be mixed over an edge, for in between is nothing.
float far(sampler2D from,vec2 at) { return unkept(texture2D(from,(floor(at*Size)+0.5)/Size).a); }
// How wide the lens blurs what is seen here, be it something nearer that is spread over this from beside it.
float spread(sampler2D from,vec2 at) {
 float wide=blur(far(from,at),Lens,Size.y),unit=Size.y/1080.0;
 for(int k=0;k<8;k++) {
  float turn=float(k)*0.7853982,off=(mod(float(k),2.0)<0.5?2.5:6.0)*unit;
  float there=blur(far(from,at+vec2(cos(turn),sin(turn))*off/Size),Lens,Size.y);
  wide=max(wide,there*smoothstep(0.6*off,1.2*off,there));
 }
 return max(wide,1.4);
}
// What the sun does, and how far off. The lens has mixed the colors, so it mixes the sun on them too,
// and with how far off they are the mist before them.
vec4 sunned(sampler2D from,sampler2D sun,vec2 at) {
 vec4 here=texture2D(from,at); float wide=spread(from,at),sum=texture2D(sun,at).a,mixed=here.a;
 for(int k=0;k<8;k++) {
  float turn=float(k)*2.4; vec2 off=vec2(cos(turn),sin(turn))*wide*sqrt((float(k)+1.0)/9.0);
  sum+=texture2D(sun,at+off/Size).a;
  if(k<4) mixed+=texture2D(from,at+off*1.4/Size).a;
 }
 return vec4(here.rgb*sum/9.0,unkept(mixed/5.0));
}

// The creek is drawn with one look through each pixel, so a glint thinner than that is a broken line.
// The lens blurs it too.
vec3 creek(sampler2D from,vec2 at,float far) {
 vec3 here=texture2D(from,at).rgb,round_=vec3(0); float wide=blur(far,Lens,Size.y),off=max(clamp(Size.y/2160.0,0.5,0.75)*1.4,0.7*wide);
 for(int k=0;k<8;k++) { float turn=float(k)*2.4; round_+=0.125*texture2D(from,at+vec2(cos(turn),sin(turn))*off*(k<4?0.55:1.0)/Size).rgb; }
 return mix(min(here,round_*1.5+0.01),round_,0.75+0.15*smoothstep(1.0,4.0,wide));
}

vec3 light(vec4 sky,vec4 lit,vec3 stream,vec3 d,vec3 toward,vec3 sunlight,vec3 above,float mist,float grainy,vec4 flying) {
 float far=lit.a;
 vec3 p=Eye+d*far;
 vec3 c=sky.rgb+lit.rgb+sky.a*stream;
 c=c*(1.0-min(flying.a,1.0))+flying.rgb/max(flying.a,1.0);
 // Mist, brighter where the sun comes down through it.
 float thick=mist*0.020;
 float veil=1.0-exp(-thick*max(far-6.0,0.0)-mist*0.06*exp(-max(p.y,0.0)*0.6)*smoothstep(8.0,40.0,far)*(0.5+grain(vec2(p.x*0.2+Time*0.03,p.z*0.2)).x));
 float shafts=0.0,step_=min(far,60.0)/10.0;
 for(int k=0;k<10;k++) {
  vec3 q=Eye+d*step_*(float(k)+grainy);
  shafts+=dapple(q,Sway)*exp(-thick*step_*float(k))*(0.55+0.9*grain(vec2(q.x*0.35+Time*0.06,q.y*0.5+q.z*0.3-Time*0.03)).z);
 }
 float along=dot(d,toward),glow=0.05+0.10*pow(max(0.0,along*0.5+0.5),4.0);
 c=mix(c,above*0.42,veil);
 c+=sunlight*shafts*step_*thick*glow*0.55;
 return c;
}

// The mist before there is a picture, with what sun comes down through it.
vec3 mist(vec3 d,float grainy) {
 float up=smoothstep(-0.65,0.05,d.y),shafts=0.0;
 for(int k=0;k<12;k++) {
  vec3 q=Eye+d*(4.0+3.4*(float(k)+grainy));
  shafts+=dapple(q,Sway)*(0.35+1.3*grain(vec2(q.x*0.22+Time*0.05,q.y*0.4+q.z*0.2-Time*0.02)).z);
 }
 float drift=grain(d.xy*7.0/(1.2+d.z)+vec2(Time*0.02,0)).x*0.6+grain(d.xy*17.0+vec2(Time*0.03,3)).z*0.4;
 return Above*mix(0.05,0.26,up)*(0.65+0.7*drift)+Sunlight*shafts/12.0*mix(0.02,0.10,up);
}

void main() {
 vec2 at=0.5+(At-0.5)*Crop.xy;
 vec2 on=(at*2.0-1.0)*Lens.xy;
 vec3 d=normalize(Ahead+Right*on.x+Up*on.y);
 float speck=hash(gl_FragCoord.xy+fract(Time*7.13)*vec2(191.0,83.0));
 vec4 flying=texture2D(Flying,at);
 vec3 c=light(texture2D(Sky,at),sunned(Lit,Stream,at),creek(Stream,at,far(Lit,at)),d,Sun,Sunlight,Above,Air.x,speck,flying)*Air.y;
#ifdef PASSING
 float gone=Passed.y;
 if(Passed.z>1.5) {
  float when=texture2D(Order,(floor(at*Size)+0.5)/Size).r;
  if(when>0.0) gone=smoothstep(when-SOFT,when+SOFT,Passed.x);
 } else if(Passed.z>0.5) {
  gone=0.0;
  for(int k=0;k<5;k++) {
   vec2 by=k<4?vec2(mod(float(k),2.0)<0.5?-0.5:0.5,k<2?-0.5:0.5):vec2(0);
   float when=texture2D(Order,(floor(at*Size+by)+0.5)/Size).b*(1.0-TURNING);
   gone+=0.2*(when>1.0-TURNING?smoothstep(DARKEST.x,DARKEST.y,Passed.y):smoothstep(when,when+TURNING,Passed.y));
  }
 }
 if(gone<1.0) {
  vec2 was=0.5+(At-0.5)*Crop.zw;
  vec3 a=light(texture2D(SkyA,was),sunned(LitA,StreamA,was),creek(StreamA,was,far(LitA,was)),d,SunA,SunlightA,AboveA,AirA.x,speck,flying);
  c=mix(a*AirA.y,c,gone);
 }
#endif
 if(Air.w<1.0) {
  // It lifts from what is near first.
  float left=1.0-smoothstep(0.0,1.0,Air.w*1.6-0.6*smoothstep(-0.6,0.0,d.y));
  c=mix(c,mist(d,speck)*Air.y,left);
 }
 // By the moon there is little color, and that blue.
 float night=1.0-smoothstep(0.05,0.6,Air.z);
 c=Air.z*mix(c,mix(vec3(dot(c,vec3(0.2,0.6,0.2))),c,0.55)*vec3(0.66,0.95,1.35),night);
 // A lens darkens toward its corners.
 vec2 far=At*2.0-1.0; float off=dot(far,far)*0.5;
 c*=1.0-0.30*off;
 // Film: a long shoulder, colors that pale as they burn.
 float bright=dot(c,vec3(0.25,0.60,0.15));
 c=mix(c,vec3(bright),0.10+0.24*smoothstep(1.0,7.0,bright));
 c=max(c-0.004,0.0);
 c=c*(2.51*c+0.03)/(c*(2.43*c+0.59)+0.14);
 c=pow(clamp(c,0.0,1.0),vec3(1.0/2.2));
 c=mix(c,c*c*(3.0-2.0*c),0.25);
 float fleck=hash(gl_FragCoord.xy*0.73+fract(Time*3.77)*vec2(57.0,229.0))+speck-1.0;
 c+=fleck*0.020*(1.0-0.6*c);
 if(Made.y>0.0) { // A line that fills.
  vec2 on=(At-vec2(0.5,0.38))*Size,half_=vec2(min(0.16*Size.x,150.0),1.0);
  vec2 off=smoothstep(half_+0.5,half_-0.5,abs(on));
  c=mix(c,vec3(0.86,0.88,0.80),off.x*off.y*Made.y*(on.x<(Made.x*2.0-1.0)*half_.x?0.75:0.16));
 }
 gl_FragColor=vec4(c,1);
}
