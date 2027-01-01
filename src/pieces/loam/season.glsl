// What the time of the year does to light and stuff.
uniform vec3 Sun;      // Toward it.
uniform vec3 Sunlight; // Its color, black under cloud.
uniform vec3 Above;    // The light of the crowns overhead.
uniform vec4 Weather;  // Leaves in the crowns, snow, wetness, frost.
uniform float Gold;    // How far the crowns have turned,
uniform float Moss;    // and how lush the moss is.

float fifth(float x) { x=clamp(x,0.0,1.0); return x*x*x*x*x; }
float hash(vec2 p) { vec3 q=fract(p.xyx*vec3(0.1031,0.1030,0.0973)); q+=dot(q,q.yzx+33.33); return fract((q.x+q.y)*q.z); }
vec4 grain(vec2 p) {
 vec2 i=floor(p),f=p-i; f=f*f*(3.0-2.0*f);
 return texture2D(Grain,(i+f+0.5)/256.0);
}
// Two fields of noise at once: the grain's second and fourth channels are its first and third a
// layer further up.
vec2 noise3(vec3 p) {
 vec3 i=floor(p),f=p-i; f=f*f*(3.0-2.0*f);
 vec4 g=texture2D(Grain,(i.xy+vec2(37,17)*i.z+f.xy+0.5)/256.0);
 return mix(g.xz,g.yw,f.z);
}
vec2 fractal3(vec3 p) { return (noise3(p)*8.0+noise3(p*2.03+7.1)*4.0+noise3(p*4.1+3.7)*2.0+noise3(p*8.3)*1.0)/15.0; }
// Distance to the nearest of a scatter of points, and which.
vec2 cells(vec2 p) {
 vec2 i=floor(p),f=p-i,best=vec2(9);
 for(int y=-1;y<=1;y++) for(int x=-1;x<=1;x++) {
  vec2 o=vec2(x,y); vec4 g=texture2D(Grain,(i+o+0.5)/256.0);
  vec2 r=o+g.xz-f; float d=dot(r,r);
  if(d<best.x) best=vec2(d,g.y);
 }
 return vec2(sqrt(best.x),best.y);
}

// What color a leaf comes down in: brown to gold, some red and a few still green.
vec3 just_fallen(float hue,float blot) {
 vec3 c=mix(vec3(0.24,0.125,0.056),vec3(0.36,0.225,0.105),smoothstep(0.05,0.50,hue));
 c=mix(c,vec3(0.47,0.315,0.095),smoothstep(0.58,0.78,hue));
 c=mix(c,vec3(0.30,0.085,0.042),smoothstep(0.91,0.98,hue));
 return mix(vec3(0.22,0.24,0.060),c,smoothstep(0.0,0.10,hue+0.15*(blot-0.5)));
}

// Its rib and veins, and the noise it is blotched with.
struct Blade { vec2 blot,speck; float rib,vein; };
Blade blade(vec2 on,float own) {
 float mid=abs(on.x-0.5)*2.0,line=abs(fract(on.y*11.0-mid*3.2+0.35*(noise3(vec3(on*vec2(7,9),own*23.0)).x-0.5))-0.5)*2.0;
 return Blade(fractal3(vec3(on*vec2(3,5),own*31.0)),noise3(vec3(on*vec2(9,14),own*17.0)),1.0-smoothstep(0.0,0.05,mid),smoothstep(0.80,0.98,line)*(1.0-0.5*mid));
}
// What this side of it throws back and what it lets through, of which there is less the older it is.
void veined(Blade b,bool behind,float thin,inout vec3 color,out vec3 through) {
 color=mix(color,color*1.45+0.02,b.rib*0.8+b.vein*0.45);
 if(behind) color=mix(color,vec3(dot(color,vec3(0.4)))*vec3(1.15,1.0,0.8),0.45);
 through=color*thin*vec3(1.15,0.95,0.6)*(1.0-0.5*b.rib-0.35*b.vein); color*=0.8;
}

// What is seen past everything that stands: trunks behind trunks, and the crowns.
vec3 beyond(vec3 d,float fine) {
 float up=d.y,leafy=Weather.x;
 vec3 zenith=Above*(0.55+1.1*smoothstep(0.15,0.9,up));
 float turn=atan(d.x,-d.z);
 float glow=0.42*exp(-2.2*dot(vec2(turn+0.5,up-0.25),vec2(turn+0.5,up-0.25)));
 vec3 wood=Above*mix(vec3(0.10,0.11,0.08),vec3(0.16,0.17,0.17),1.0-leafy)*(1.0+4.0*glow);
 if(fine>0.5) {
  if(up>0.0) {
   vec2 p=d.xz/(up+0.12)*3.0;
   vec4 g=grain(p*1.3+9.0),h=grain(p*4.7),k=grain(p*13.0);
   float gap=g.x*0.45+h.y*0.33+k.z*0.22;
   float open=smoothstep(mix(0.42,0.62,leafy),mix(0.56,0.74,leafy),gap);
   vec3 leaf=mix(vec3(0.30,0.28,0.26),mix(vec3(0.35,0.55,0.12),vec3(0.60,0.40,0.10),Gold),leafy)*(0.35+0.9*h.z);
   zenith*=mix(leaf,vec3(3.4,3.7,4.0),open)/mix(0.95,1.5,1.0-leafy);
  }
  // Trunks in ranks, each paler than the one before it.
  float lit=0.0,left=1.0;
  for(int k=0;k<4;k++) {
   float rank=float(k),wide=9.0+7.0*rank;
   float at=turn*wide+rank*3.7; float i=floor(at);
   vec4 g=texture2D(Grain,vec2(i+0.5+64.0,rank*7.0+11.5)/256.0);
   float half_=(0.10+0.20*g.y)*(g.z>0.35?1.0:0.0);
   float in_=1.0-smoothstep(half_*0.85,half_,abs(at-i-0.3-0.4*g.x-0.05*up*(g.w-0.5)));
   lit+=left*in_*(0.10+0.16*rank); left*=1.0-in_;
  }
  float brush=grain(vec2(turn*30.0,up*22.0)).x*0.5+grain(vec2(turn*90.0,up*70.0)).y*0.5;
  wood*=(lit+left*(0.75+1.5*smoothstep(0.35,0.8,brush)));
 }
 return mix(wood,zenith,smoothstep(0.02,0.42,up));
}

// How much of the sun comes through the crowns, by where its light would reach the level ground.
float dappled(vec3 p,vec4 sway,float soft) {
 vec2 q=p.xz-Sun.xz/Sun.y*p.y;
 vec4 a=texture2D(Dapples,(q+sway.xy)/DAPPLED);
 float b=texture2D(Dapples,(q*0.61+sway.zw)/DAPPLED+0.37).y,lit=mix(a.x,a.z,soft);
 // Bare crowns let through more of it, and draw their boughs and twigs over that.
 float bare=0.8*(1.0-smoothstep(0.05,0.45,Weather.x));
 if(bare>0.0) {
  // Each set of them runs its own way, nearly straight.
  vec2 r=q+sway.xy,w=q+sway.zw;
  float bough=abs(grain(vec2(dot(r,vec2(0.80,0.60))*0.045,dot(r,vec2(-0.60,0.80))*0.42)+3.0).x-0.5),arm=abs(grain(vec2(dot(r,vec2(0.94,-0.34))*0.07,dot(r,vec2(0.34,0.94))*0.60)+21.0).z-0.5);
  float twig=min(abs(grain(vec2(dot(w,vec2(0.50,0.87))*0.16,dot(w,vec2(-0.87,0.50))*1.5)+9.0).z-0.5),abs(grain(vec2(dot(w,vec2(0.99,0.10))*0.22,dot(w,vec2(-0.10,0.99))*1.9)+33.0).x-0.5)*1.3);
  lit=mix(lit,0.85*mix(smoothstep(0.0,0.10,bough)*(0.35+0.65*smoothstep(0.0,0.09,arm))*(0.55+0.45*smoothstep(0.0,0.12,twig)),0.60,0.6*soft),bare);
 }
 return lit*smoothstep(0.25,0.75,b);
}
float dapple(vec3 p,vec4 sway) { return dappled(p,sway,0.0); }

