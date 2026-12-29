varying vec2 At;
uniform vec4 Tile;
uniform vec2 Size;
// 0: what the light falls on. 1: what the sky lights, and the air. The two are kept apart, so that
// the shadows of clouds can cross the first.
uniform float Which;
const int SAMPLES=4;

vec2 mapped(vec2 p) { return LIE*(p-vec2(0,Eye.z))+HOME; }

// Height, water gathered, hollowness.
vec3 country(vec2 p) {
 p/=REACH;
 vec2 at=p*SIDE-0.5,cell=floor(at),f=at-cell;
 f=f*f*(3.0-2.0*f);
 vec4 a=texture2D(Country,(cell+0.5)/SIDE),b=texture2D(Country,(cell+vec2(1.5,0.5))/SIDE);
 vec4 c=texture2D(Country,(cell+vec2(0.5,1.5))/SIDE),d=texture2D(Country,(cell+1.5)/SIDE);
 vec4 e=mix(mix(a,b,f.x),mix(c,d,f.x),f.y);
 return vec3((e.x*256.0+e.y)*255.0/65535.0*PEAK,e.zw);
}
// The lie of the land, with detail no finer than `fine`.
vec3 lie(vec2 p,float fine) {
 vec2 q=mapped(p);
 q+=(grain(q*9.0).xy-0.5)*0.055+(grain(q*31.0).zw-0.5)*0.018;
 vec3 here=country(q);
 // The map repeats, so wider rises and basins, the same map drawn larger, keep it from showing.
 float wide=country(q*0.137+vec2(3.1,9.7)).x;
 float lift=smoothstep(0.02,0.35,here.x);
 float far=smoothstep(7.0,30.0,length(p-vec2(0,Eye.z)));
 here.x*=1.0+far*(wide*0.9-0.5);
 float rough=0.0,size=0.055;
 for(int i=0;i<5;i++) {
  if(size<fine) break;
  // Broken edges as well as bumps.
  vec4 g=grain(q/size+float(i)*17.3);
  rough+=(0.4*g.x+0.6*(1.0-abs(2.0*g.y-1.0))-0.5)*size;
  size*=0.46;
 }
 here.x+=rough*0.75*lift;
 return here;
}
float wooded(vec2 p,vec3 here,float steep) {
 vec2 q=mapped(p);
 float patch_=fractal(q*2.3)*0.6+fractal(q*14.0)*0.4;
 patch_-=0.10*smoothstep(0.52,0.66,grain(q*31.0+80.0).y);
 float w=smoothstep(0.28,0.46,patch_+0.16*(here.z-0.5)+0.10*(here.y-0.3));
 w*=smoothstep(1.55,1.05,here.x+0.5*(patch_-0.5))*smoothstep(0.035,0.055,here.x);
 return w*smoothstep(1.45,1.0,steep);
}
// Trees as a surface: how high it stands over the ground, which tree, and how near its tip.
vec3 canopy(vec2 p,float wood) {
 const float GAP=0.0088;
 vec2 at=p/GAP,cell=floor(at);
 vec3 best=vec3(0);
 for(int j=-1;j<=1;j++) for(int i=-1;i<=1;i++) {
  vec2 c=cell+vec2(float(i),float(j));
  vec4 seed=grain(c+0.5);
  if(seed.z>wood*1.08) continue;
  vec2 d=(at-c-0.5-(seed.xy-0.5)*0.75)*GAP;
  float tall=0.007+0.023*seed.w*seed.w*(0.4+0.6*wood)+0.006*grain(c*0.09+40.0).z;
  float leaf=step(0.88,grain(c*0.043+9.0).x*0.35+seed.y*0.65);
  float wide=mix(0.20,0.24,leaf)*tall;
  float r=length(d);
  float a=atan(d.y,d.x);
  // Boughs reach out unevenly, whorl by whorl.
  float whorl=floor(r/wide*6.0);
  r*=1.0+0.20*sin(a*(5.0+floor(seed.x*3.0))+whorl*2.4+seed.x*40.0)+0.16*sin(a*13.0+whorl*4.1+seed.y*70.0);
  float t=r/wide;
  if(t>1.0) continue;
  float shape=mix(1.0-t-0.11*fract(t*6.0)+0.05,0.42+0.58*sqrt(1.0-t*t)-0.34*grain(d*700.0+c).x*(0.4+t),leaf);
  float up=shape*tall;
  if(up>best.x) best=vec3(up,seed.w+floor(leaf)*2.0,shape);
 }
 return best;
}
float ground(vec2 p,float fine) { return lie(p,fine).x; }

struct Seen { float far; float land; vec3 tree; };
Seen travel(vec3 from,vec3 along,float near,float limit,float grit) {
 Seen seen;
 seen.far=-1.0;seen.land=0.0;seen.tree=vec3(0);
 float t=near,before=near;
 for(int i=0;i<330;i++) {
  vec3 p=from+along*t;
  float up=above(p);
  if(t>limit||(up>TOP&&along.y>t/R)) break;
  vec2 q=around(p);
  float fine=max(t*grit,0.0012);
  vec3 here=lie(q,fine);
  float gap=up-max(here.x,WATER);
  vec3 tree=vec3(0);
  if(gap<0.032&&fine<0.007&&here.x>0.03) {
   float w=wooded(q,here,0.6);
   if(w>0.02) tree=canopy(q,w);
   gap-=tree.x*smoothstep(0.007,0.0035,fine);
  }
  if(gap<fine*0.35) {
   seen.far=t;seen.land=here.x;seen.tree=tree;
   break;
  }
  before=t;
  float stride=gap*(gap<0.034&&fine<0.007?0.30:0.55);
  t+=max(stride,fine*0.7);
 }
 return seen;
}
// How much light gets past the land.
float open(vec3 from,float fine) {
 float t=max(fine*1.5,0.004),least=1.0;
 for(int i=0;i<70;i++) {
  vec3 p=from+LIGHT*t;
  float up=above(p);
  if(up>TOP) break;
  vec2 q=around(p);
  vec3 here=lie(q,max(fine,t*0.02));
  float gap=up-here.x;
  if(gap<0.032&&fine<0.007) {
   float w=wooded(q,here,0.6);
   if(w>0.02) gap-=canopy(q,w).x*smoothstep(0.007,0.0035,fine);
  }
  least=min(least,0.5+0.5*gap/(0.012*t+0.0006));
  if(least<0.0) break;
  t+=clamp(gap*0.6,fine*0.8+0.0006,2.0);
 }
 least=clamp(least,0.0,1.0);
 return least*least*(3.0-2.0*least);
}

// Light that crosses the air to a place at this height.
vec3 reaching(float high) {
 return exp(-(AIR*AIR_HIGH*exp(-high/AIR_HIGH)+DUST*1.1*DUST_HIGH*exp(-high/DUST_HIGH))/LIGHT.y);
}
// Air between the eye and a distance: what it adds, and what it lets through.
void air(vec3 from,vec3 along,float far,out vec3 adds,out vec3 lets) {
 float cosine=dot(along,LIGHT);
 float ray=0.0597*(1.0+cosine*cosine);
 float g=0.72,mie=0.0796*(1.0-g*g)/pow(1.0+g*g-2.0*g*cosine,1.5);
 adds=vec3(0);lets=vec3(1);
 vec3 thick=vec3(0);
 // Close steps near either end, where the air is.
 float before=0.0;
 for(int i=1;i<=40;i++) {
  float k=float(i)/40.0;
  float s=k<0.5?0.5*pow(2.0*k,3.0):1.0-0.5*pow(2.0-2.0*k,3.0);
  float t=s*far,width=t-before;
  vec3 p=from+along*(before+width*0.5);
  before=t;
  float high=over(p);
  if(high>90.0) continue;
  vec3 a=AIR*exp(-high/AIR_HIGH);
  float d=DUST*exp(-high/DUST_HIGH);
  vec3 step_=(a+d*1.1)*width;
  vec3 lit=reaching(high);
  vec3 glow=lit*(a*ray+d*mie)+(a+d)*0.0796*vec3(0.20,0.27,0.36)*(0.25+0.75*lit);
  adds+=lets*glow*(1.0-exp(-step_))/max(a+d*1.1,vec3(1e-6));
  lets*=exp(-step_);
 }
}
const float SUN=20.0;

vec3 normalAt(vec2 q,float e) {
 float h=ground(q,e);
 return normalize(vec3(h-ground(q+vec2(e,0),e),e,h-ground(q+vec2(0,e),e)));
}
// The far country, seen as from orbit.
void distant(vec3 p,out vec3 lit,out vec3 dim) {
 vec2 q=around(p);
 vec2 w=q+(grain(q*0.010).xy-0.5)*46.0+(grain(q*0.045).zw-0.5)*14.0;
 // Seas lie along the middle and toward one wall; rivers run to them.
 float lie_=fractal(w*0.0085+vec2(41.0,7.0))+0.03*(fractal(q*0.09)-0.5);
 float land=smoothstep(0.497,0.503,lie_);
 vec3 near=country(q*0.20+11.0);
 vec3 broad=country(q*0.047+5.0);
 float e=0.5;
 float slope=(near.x-country((q+vec2(0,-e))*0.20+11.0).x)/e*0.7+(broad.x-country((q+vec2(0,-e*4.0))*0.047+5.0).x)/e*0.9;
 float high=near.x*0.45+broad.x*0.75;
 float dry=smoothstep(0.50,0.66,fractal(q*0.0075+19.0)+0.10*(broad.y-0.4));
 vec3 color=mix(vec3(0.026,0.062,0.018),vec3(0.230,0.165,0.085),dry);
 color=mix(color,vec3(0.055,0.082,0.025),0.6*smoothstep(0.45,0.60,fractal(q*0.05)));
 color=mix(color,vec3(0.17,0.145,0.12),smoothstep(0.7,1.5,high));
 color=mix(color,vec3(0.75),smoothstep(1.35,1.75,high));
 color=mix(color,vec3(0.02,0.045,0.05),smoothstep(0.52,0.62,broad.y)*0.8);
 color*=clamp(1.0-1.25*slope,0.35,1.7);
 float shelf=smoothstep(0.470,0.497,lie_);
 color=mix(mix(vec3(0.004,0.016,0.034),vec3(0.012,0.070,0.080),shelf*shelf),color,land);
 // Weather, drawn out along the turn and curled.
 vec2 c=q*vec2(0.0042,0.0062);
 vec2 curl=grain(c*1.1+3.0).xy-0.5;
 float system=smoothstep(0.50,0.72,fractal(c+curl*0.5+70.0));
 float cloud=fractal(q*0.035+curl*7.0)*0.6+fractal(q*0.17+curl*9.0)*0.4;
 cloud=smoothstep(0.56-0.22*system,0.80-0.10*system,cloud);
 color=mix(color,vec3(0.68,0.70,0.72),cloud*0.95);
 // The wall toward the light shades the ground at its foot.
 float shade=WALL*-LIGHT.z/LIGHT.y;
 float sun=smoothstep(shade-7.0,shade+7.0,q.y+WIDE+(cloud-0.5)*6.0);
 lit=color*SUN*0.318*LIGHT.y*1.9*sun;
 // What the lit ring overhead sheds is a tenth of the sun's light, and all that the shaded side has.
 dim=color*SUN*(vec3(0.010,0.015,0.024)*sun+vec3(0.029,0.031,0.034));
}
// The wall that keeps the air in: terraces and buttresses of dark stone, and snow and cloud on
// its lower courses.
vec3 wall(float s,float high) {
 float bent=(fractal(vec2(s*0.03,high*0.03))-0.5);
 float course=fract(high/17.0+bent*0.10),bay=s/41.0+0.04*bent,pier=abs(fract(bay)-0.5)*41.0;
 float worn=fractal(vec2(s*0.07,high*0.05))*0.55+fractal(vec2(s*0.012,high*0.12)+50.0)*0.45;
 vec3 stone=mix(vec3(0.030,0.034,0.040),vec3(0.105,0.100,0.092),worn);
 stone*=0.90+0.20*smoothstep(0.75,0.95,course);
 stone*=1.0-0.45*smoothstep(0.90,0.915,course)*smoothstep(0.985,0.97,course);
 stone=mix(stone,stone*1.55+0.006,smoothstep(2.35,2.15,pier));
 // Each pier's shadow falls away from the light.
 float off=(fract(bay)-0.5)*41.0;
 stone*=1.0-0.50*smoothstep(-7.4,-7.0,off)*step(off,-2.25);
 float bank=smoothstep(0.42,0.60,fractal(vec2(s*0.022,high*0.10)+9.0)+0.32*smoothstep(8.0,2.0,high)-0.2*smoothstep(8.0,14.0,high));
 return mix(stone,vec3(0.62),bank*smoothstep(17.0,9.0,high));
}
const vec3 SPACE=vec3(0.0004,0.0005,0.0008);

void seen(vec3 rd,out vec3 lit,out vec3 dim,out float far,out float kind) {
 vec3 from=vec3(0,Eye.y,Eye.z);
 vec3 along=rd,share=vec3(1);
 lit=vec3(0);dim=vec3(0);far=-1.0;kind=0.0;
 float grit=Pixel*0.55;
 for(int bounce=0;bounce<2;bounce++) {
  Seen hit=travel(from,along,bounce==0?0.06:0.02,130.0,bounce==0?grit:grit*3.0);
  vec3 a=vec3(0),b=vec3(0);
  float t=hit.far;
  if(t>0.0) {
   vec3 p=from+along*t;
   vec2 q=around(p);
   float fine=max(t*grit,0.0012);
   if(hit.land<=WATER&&bounce==0) {
    // The lake: what it mirrors, seen in a surface that only the wind roughens.
    vec2 r=(grain(q*vec2(210.0,90.0)).xy-0.5)*0.55+(grain(q*vec2(900.0,420.0)).zw-0.5)*0.45;
    float calm=smoothstep(0.36,0.62,fractal(q*1.7+5.0));
    vec3 n=normalize(vec3(r.x*0.003*(0.3+calm),1.0,r.y*0.003*(0.3+calm)));
    float facing=max(dot(-along,n),0.0);
    float f=0.02+0.98*pow(1.0-facing,5.0);
    vec3 adds,lets;
    air(from,along,t,adds,lets);
    dim+=adds*SUN+lets*(1.0-f)*vec3(0.006,0.020,0.024)*2.0;
    share=lets*f;
    far=t;kind=1.0;
    along=reflect(along,n);along.y=abs(along.y);
    from=p+vec3(0,0.002,0);
    continue;
   }
   float e=max(fine*1.4,0.004);
   vec3 n=normalAt(q,e);
   vec3 here=lie(q,e);
   float steep=length(n.xz)/n.y;
   float wood=wooded(q,here,steep);
   float mixed=fractal(mapped(q)*38.0),tiny=fractal(mapped(q)*310.0);
   vec3 rock=mix(vec3(0.060,0.056,0.052),vec3(0.145,0.134,0.120),mixed)*(0.45+1.1*tiny);
   rock*=0.86+0.28*smoothstep(0.3,0.7,grain(vec2(here.x*95.0+mixed*3.0,1.5)).x);
   vec3 grass=mix(vec3(0.058,0.076,0.026),vec3(0.115,0.108,0.050),smoothstep(0.35,0.65,fractal(mapped(q)*6.0)+0.2*(here.x-0.6)));
   grass*=0.7+0.6*tiny;
   float bare=smoothstep(0.72,1.02,steep+0.45*(mixed-0.5)+0.18*smoothstep(1.0,1.9,here.x));
   vec3 color=mix(grass,rock,bare);
   // Cracks and ledges finer than the ground was marched at.
   if(hit.tree.x<=0.0) {
    vec2 m=mapped(q);
    // Broken blocks, each with a face of its own.
    vec2 blocks=m*170.0+(grain(m*60.0).xy-0.5)*5.0+(grain(m*400.0).zw-0.5)*1.1;
    vec3 chip=(grain(floor(blocks)+0.5).xyz-0.5)*1.5+(grain(m*760.0).xyz-0.5)*0.9*smoothstep(0.004,0.0012,fine);
    float ledge=grain(vec2(here.x*420.0+mixed*5.0,2.5)).x-0.5;
    n=normalize(n+vec3(chip.x,ledge*0.8,chip.y)*bare*0.8);
    vec2 seam=abs(fract(blocks)-0.5);
    float crack=min(abs(grain(m*210.0+31.0).z-0.5)*1.3,(0.5-max(seam.x,seam.y))*0.6);
    color*=1.0-bare*0.62*smoothstep(0.07,0.01,crack)*smoothstep(0.004,0.0015,fine);
   }
   color=mix(color,vec3(0.150,0.138,0.112)*(0.7+0.6*tiny),smoothstep(0.036,0.026,here.x));
   float snow=smoothstep(1.55,1.95,here.x+0.45*(mixed-0.5)+0.25*(here.z-0.5))*smoothstep(1.25,0.7,steep);
   color=mix(color,vec3(0.80,0.83,0.87),snow);
   float shade=1.0,dark=0.35+0.65*smoothstep(0.95,0.25,here.z),through=0.0;
   float single=smoothstep(0.007,0.0035,fine);
   if(hit.tree.x>0.0) {
    float broad=step(2.0,hit.tree.y),age=fract(hit.tree.y);
    vec3 needle=mix(vec3(0.016,0.031,0.015),vec3(0.038,0.052,0.018),0.5*age+0.5*smoothstep(0.35,0.65,grain(mapped(q)*21.0).z));
    // Here and there a larch is in new leaf, or a trunk stands dead.
    needle=mix(needle,vec3(0.050,0.066,0.021),step(0.955,age));
    needle=mix(needle,vec3(0.080,0.074,0.066),step(age,0.025));
    vec3 leaves=mix(vec3(0.036,0.060,0.018),vec3(0.050,0.064,0.020),age);
    color=mix(needle,leaves,broad)*(0.35+1.3*grain(q*2600.0).x)*(0.75+0.5*age);
    float w=0.0012;
    vec3 c0=canopy(q,wood),cx=canopy(q+vec2(w,0),wood),cz=canopy(q+vec2(0,w),wood);
    vec3 m=normalize(vec3(c0.x-cx.x,w*1.1,c0.x-cz.x)+n*w*0.4);
    n=normalize(mix(n,m,single*0.85));
    // Deep between the trees little of the sky is left.
    dark*=mix(1.0,0.10+0.90*pow(clamp(hit.tree.z,0.0,1.0),1.3),single);
    through=0.25;
   } else {
    vec3 far_=mix(vec3(0.020,0.036,0.014),vec3(0.050,0.066,0.022),fractal(mapped(q)*55.0))*(0.55+0.9*tiny);
    color=mix(color,far_,wood*(1.0-single)*0.95);
    dark*=1.0-0.45*wood;
    // From afar a wood is rough and shades itself.
    shade*=1.0-0.35*wood*(1.0-single);
   }
   float sun=max(0.0,(dot(n,LIGHT)+through)/(1.0+through));
   vec3 lift=p+vec3(0,hit.tree.x*0.02,0)+n*fine*0.8;
   float clear=sun>0.0&&Which<0.5?open(lift,bounce==0?fine:fine*3.0):0.0;
   a=color*0.318*SUN*reaching(over(p))*sun*clear*shade;
   vec3 sky=mix(vec3(0.115,0.120,0.105),vec3(0.17,0.25,0.40),0.5+0.5*n.y)*SUN*0.17;
   b=color*0.80*sky*dark;
   if(kind<0.5&&bounce==0) kind=hit.tree.x>0.0?0.5:0.25;
   vec3 adds,lets;
   air(from,along,t,adds,lets);
   a*=lets;b=b*lets+adds*SUN;
   if(far<0.0) far=t;
  } else {
   // Past the hills: the ring's floor where it has climbed out of the haze, a wall, or the sky.
   vec2 o=vec2(from.x,from.y-R);
   float qa=dot(along.xy,along.xy),qb=dot(o,along.xy),qc=dot(o,o)-R*R;
   float floor_=(-qb+sqrt(max(0.0,qb*qb-qa*qc)))/qa;
   float side=(sign(along.z)*WIDE-from.z)/along.z;
   vec3 adds,lets;
   if(floor_<side) {
    t=floor_;
    distant(from+along*t,a,b);
    air(from,along,t,adds,lets);
   } else {
    vec3 p=from+along*side;
    float high=above(p);
    if(high<WALL) {
     t=side;
     float s=around(p).x;
     vec3 stone=wall(s,high);
     float faces=sign(along.z)*-LIGHT.z;
     a=stone*SUN*0.318*max(0.0,faces);
     b=stone*vec3(0.09,0.12,0.18)*SUN*0.12;
    } else {
     t=min(side,1200.0);
     b=SPACE;
    }
    air(from,along,t,adds,lets);
   }
   a*=lets;b=b*lets+adds*SUN;
   if(far<0.0) far=t;
  }
  lit+=share*a;dim+=share*b;
  break;
 }
}
void main() {
 vec3 sum=vec3(0);
 float far=0.0,kind=0.0;
 for(int i=0;i<SAMPLES;i++) {
  float k=float(i);
  vec2 jitter=vec2(fract(0.5+k*0.7549),fract(0.5+k*0.5698))-0.5;
  vec3 lit,dim;float t,what;
  seen(look(At+jitter/Size),lit,dim,t,what);
  vec3 c=Which<0.5?lit:dim;
  // Weighed so that one bright glint does not spoil an edge.
  sum+=c/(1.0+c);
  if(i==0) { far=t;kind=what; }
 }
 vec3 kept=sqrt(sum/float(SAMPLES));
 kept+=(grain(gl_FragCoord.xy+0.5+Which*37.0).xyz-0.5)/255.0;
 gl_FragColor=vec4(kept,Which<0.5?clamp(log2(far/0.05)/15.0+(grain(gl_FragCoord.xy+9.5).w-0.5)/255.0,0.0,1.0):kind);
}
