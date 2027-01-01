varying vec3 Ray;
uniform sampler2D Grain;
// How far evening has come, and how far the high cloud has gone.
uniform vec4 Hour;
// In hundreds of kilometres, how far off the other wall is.
const float LEEWARD=1.8;
// Across the way the ring turns.
const vec3 ACROSS=vec3(-TURN.z,0.0,TURN.x);
// A hundred kilometres' worth of clear air at the ground, and how high it reaches.
const vec3 AIR=vec3(0.40,0.94,2.10);
const float AIR_HIGH=0.085;
const float DUST=1.15;
const float DUST_HIGH=0.016;

vec4 grain(vec2 p) { return texture2D(Grain,p/256.0); }
float fractal(vec2 p) {
 return grain(p).x*0.5+grain(p*2.03+7.0).y*0.25+grain(p*4.1+3.0).z*0.15+grain(p*8.3).w*0.1;
}
float heightOf(vec2 p) { float r=length(vec2(p.x,R-p.y)); return (2.0*R*p.y-dot(p,p))/(R+r); }

void main() {
 vec3 rd=normalize(Ray);
 float dusk=Hour.x;
 vec3 way=vec3(dot(rd,TURN),rd.y,dot(rd,ACROSS));
 float facing=dot(rd,Sun);

 if(rd.y<0.0015) {
  // The yard's own ground, and the field as far as the trees.
  float t=-Eye.y/min(rd.y,-0.0015);
  vec3 p=Eye+rd*t;
  float far=smoothstep(7.0,90.0,t);
  float tuft=fractal(p.xz*mix(vec2(46.0,46.0),vec2(3.0,0.9),far));
  float swath=fractal(p.xz*vec2(0.55,0.16)+11.0);
  vec3 green=mix(vec3(0.080,0.105,0.034),vec3(0.105,0.135,0.038),far);
  green*=0.55+0.9*tuft;
  green=mix(green,vec3(0.17,0.155,0.058),0.55*far*smoothstep(0.42,0.62,swath));
  vec3 lit=Gold*(0.16+0.55*far)*(1.0-0.8*shaded(p))+Blue*(0.45+0.4*far)+Arch*1.9;
  vec3 c=film(hazed(green*lit,rd,min(t,120.0)));
  gl_FragColor=vec4(c+(grain(gl_FragCoord.xy+0.5).x-0.5)*0.010,1.0);
  return;
 }

 // Where the line of sight ends: on the floor where it has come up, on a wall, or nowhere.
 vec2 turn=way.xy;
 float a=dot(turn,turn);
 float floor_=2.0*R*way.y/a;
 float side=way.z>0.0?LIGHTWARD/max(way.z,1e-4):LEEWARD/max(-way.z,1e-4);
 float far=min(floor_,side);
 vec3 end=way*far;
 float high=heightOf(end.xy);
 float round_=R*atan(end.x,R-end.y);
 vec3 land=vec3(0);
 // Out of focus by so much.
 float soft=0.010;
 // The shadow of the wall goes over the land there as it did here, later the farther round.
 float noon=mix(1.0,0.72,dusk);
 if(floor_<side) {
  vec2 q=vec2(round_,end.z);
  vec2 bent=q+(grain(q*2.2+4.0).xy-0.5)*0.55;
  float sea=smoothstep(0.42,0.60,fractal(bent*0.95+vec2(3.0,8.0)));
  vec3 dry=mix(vec3(0.085,0.110,0.050),vec3(0.25,0.20,0.115),smoothstep(0.40,0.62,fractal(q*0.62+20.0)));
  land=mix(vec3(0.030,0.060,0.095),dry*(0.85+0.3*fractal(q*3.0)),sea);
  vec2 drifts=vec2(q.x*0.9-Hour.y,q.y*2.0)+40.0;
  drifts+=(grain(drifts*0.7).zw-0.5)*0.8;
  float cloud=smoothstep(0.42,0.80,grain(drifts).x*0.6+grain(drifts*2.1+7.0).y*0.28+grain(drifts*4.3+3.0).z*0.12);
  land=mix(land,vec3(0.46),cloud*0.72);
  float shadow=mix(-9.0,0.9,dusk)+0.05*q.x;
  land*=1.0-0.88*smoothstep(shadow-0.35,shadow+0.35,q.y-LIGHTWARD+2.6);
  land*=vec3(1.0,0.90,0.74)*6.4*noon;
 } else {
  float lid=WALL*(1.0+0.004);
  float stands=1.0-smoothstep(lid-soft*far*0.7,lid+soft*far*0.7,high);
  float bay=round_/0.4134;
  float pier=abs(fract(bay)-0.5)*2.0;
  float blur=clamp(soft*far/0.4134/max(abs(way.z)/length(way.xz),0.1),0.05,0.7);
  float rib=smoothstep(0.72-blur,0.72+blur,pier);
  float course=(1.0-smoothstep(0.0,0.30,abs(fract(high*10.0)-0.5)-0.2));
  vec3 stone=vec3(0.085,0.084,0.083)*(0.40+1.25*rib)*(0.86+0.24*course);
  // The wall toward the light is seen from its shaded side, and its rim catches it.
  float sunward=step(0.0,way.z);
  vec3 falls=mix(vec3(1.0,0.90,0.74)*4.2*noon,vec3(0.42,0.60,0.95)*(1.0-0.75*dusk),sunward);
  land=stone*falls;
  // The land overhead lights one cheek of every pier, and there are lamps along the galleries.
  float cheek=smoothstep(0.50,0.62,fract(bay))*(1.0-smoothstep(0.74,0.86,fract(bay)));
  land+=vec3(1.0,0.70,0.44)*sunward*cheek*(0.08+0.17*dusk)*(0.70+0.30*course);
  vec2 rooms=vec2(bay*9.0,high*18.0),room=floor(rooms);
  float lives=step(0.84,texture2D(Grain,(room+0.5)/256.0).w)*step(high,0.50);
  land+=vec3(1.0,0.66,0.34)*sunward*lives*1.1*dusk*exp(-60.0*dot(fract(rooms)-0.5,fract(rooms)-0.5));
  land+=vec3(1.0,0.80,0.50)*sunward*0.9*(1.0-0.6*dusk)*smoothstep(0.975-soft*far,0.995,high);
  land*=stands;
  if(stands<0.01) far=min(far,14.0);
 }

 // The air between, thick near the ground at either end.
 float glow=0.0597*(1.0+facing*facing);
 float g=0.76,haze=0.0796*(1.0-g*g)/pow(1.0+g*g-2.0*g*facing,1.5);
 vec3 adds=vec3(0),lets=vec3(1);
 float before=0.0;
 // Evening takes the light from the low air first.
 for(int i=1;i<=18;i++) {
  float k=float(i)/18.0;
  float s=k<0.5?0.5*pow(2.0*k,3.0):1.0-0.5*pow(2.0-2.0*k,3.0);
  float t=s*far,wide=t-before;
  vec2 p=way.xy*(before+wide*0.5);
  before=t;
  float h=max(heightOf(p),0.0);
  vec3 blue=AIR*exp(-h/AIR_HIGH);
  float dust=DUST*exp(-h/DUST_HIGH);
  vec3 gone=(blue+dust*1.1)*wide;
  float there=smoothstep(0.0,2.5,t);
  float lit=mix(mix(1.0,smoothstep(0.02,0.16,h)*0.30+0.045,dusk),noon,there);
  vec3 reach=exp(-(AIR*0.10+0.12*dust)*mix(1.0,2.6,Hour.z*(1.0-there)));
  vec3 bright=reach*lit*(blue*glow+dust*haze*vec3(1.0,0.93,0.82))+(blue+dust*0.7)*0.026*vec3(0.62,0.80,1.10)*mix(1.0,0.34,dusk);
  adds+=lets*bright*(1.0-exp(-gone))/max(blue+dust*1.1,vec3(1e-5));
  lets*=exp(-gone);
 }
 vec3 c=land*lets*0.55+adds*15.0;

 // High thin cloud, drawn out by a wind nobody feels.
 if(rd.y>0.02) {
  vec2 q=rd.xz/(rd.y+0.10);
  vec2 drift=q*vec2(1.3,2.6)+vec2(Hour.y*1.7,Hour.y*0.4);
  drift+=(grain(drift*0.9+30.0).xy-0.5)*0.6;
  float veil=fractal(drift*0.9+60.0)+0.35*(fractal(drift*vec2(3.0,8.0))-0.5);
  veil=smoothstep(0.50,0.78,veil)*smoothstep(0.02,0.16,rd.y)*0.55;
  vec3 lit=Gold*(0.085+0.16*pow(max(facing,0.0),5.0))+Blue*0.55+vec3(0.42,0.25,0.20)*dusk*0.28;
  c=mix(c,lit*1.15+c*0.35,veil);
 }
 // The mirrors: a row of them over the rim, all but too bright to look at.
 vec3 level=normalize(vec3(Sun.z,0.0,-Sun.x));
 vec2 off=vec2(dot(rd,level),rd.y-Sun.y);
 if(facing>0.9) {
  float row=clamp(floor(off.x/0.017+0.5),-4.0,4.0);
  vec2 d=vec2(off.x-row*0.017,off.y+0.0006*row*row)/vec2(0.0062,0.0105);
  c+=Gold*9.0*(1.0-smoothstep(0.55,1.35,length(d)))*(1.0-0.07*row*row*0.8);
  c+=Gold*0.55*exp(-length(off*vec2(0.6,1.0))*17.0);
 }
 // A wood at the end of the field, and more behind it.
 float turnd=atan(rd.x,rd.z);
 for(int i=0;i<2;i++) {
  float k=float(i);
  float along=turnd*mix(75.0,42.0,k)+k*50.0;
  float crown=0.0;
  for(int j=-1;j<=1;j++) {
   float tree=floor(along)+float(j);
   vec4 kind=grain(vec2(tree*7.0+0.5,30.5+k*40.0));
   float across=(along-tree-0.5-0.5*(kind.y-0.5))/(0.62+0.5*kind.z);
   crown=max(crown,(0.45+0.9*kind.x)*sqrt(max(1.0-across*across,0.0)));
  }
  crown+=0.16*(fractal(vec2(along*6.0,3.5))-0.5);
  crown=0.006+mix(0.013,0.024,k)*crown*(0.45+0.85*smoothstep(0.30,0.62,grain(vec2(turnd*mix(9.0,6.0,k)+20.0-20.0*k,20.5)).y));
  float wood=1.0-smoothstep(crown-0.006,crown+0.006,rd.y);
  vec3 leaf=vec3(0.030,0.044,0.020)*(Blue*0.9+Gold*0.20+Arch*0.3);
  c=mix(c,mix(leaf,c,mix(0.62,0.30,k)),wood);
 }
 // One lamp goes up the wall by a pier for most of the hour, and is not seen to arrive.
 {
  float lift=Hour.w;
  vec3 pier=vec3(R*sin(0.4134*11.5/R),0.0,LIGHTWARD-0.02);
  float in_=R-lift*WALL;
  vec3 lamp=vec3(in_*sin(0.4134*11.5/R),R-in_*cos(0.4134*11.5/R),pier.z);
  float near=length(way/way.x*lamp.x-lamp)/length(lamp);
  float seen=step(0.0,way.x);
  c+=seen*vec3(1.0,0.72,0.40)*(0.10+1.5*dusk)*exp(-near*near/(0.0022*0.0022))*smoothstep(0.0,0.03,lift)*(1.0-smoothstep(0.97,1.0,lift));
  c+=seen*vec3(1.0,0.72,0.40)*(0.02+0.14*dusk)*exp(-near/0.006)*smoothstep(0.0,0.03,lift)*(1.0-smoothstep(0.97,1.0,lift));
 }
 c=film(c*vec3(0.80,0.77,0.74));
 gl_FragColor=vec4(c+(grain(gl_FragCoord.xy+0.5).x-0.5)*0.010,1.0);
}
