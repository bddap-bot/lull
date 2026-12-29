#version 100
#extension GL_OES_standard_derivatives : enable
precision highp float;
uniform vec2 Resolution;
uniform vec4 Phases;
uniform vec2 Drift;
uniform float Swell;
uniform float R;
uniform highp sampler2D Terrain;
uniform highp sampler2D Grain;
const vec3 ink = vec3(0.018, 0.105, 0.14);
const vec3 jade = vec3(0.12, 0.48, 0.46);
const vec3 paper = vec3(0.90, 0.83, 0.66);
const vec3 coral = vec3(0.77, 0.38, 0.28);
// Whole numbers small enough for a float to hold exactly, so that every GPU plants the same banks.
// A lookup in Grain would do the same but makes the march eight times as slow.
float stir(float n) {
 n=mod(n*(2.0*n+1.0),2048.0);
 return floor(n/32.0)+mod(n,32.0)*64.0;
}
float hash(vec2 cell) {
 cell=mod(cell,2048.0);
 return stir(stir(mod(stir(stir(cell.x))+cell.y,2048.0)))/2048.0;
}
float noise(vec2 p) {
 vec2 i=floor(p),f=fract(p); f=f*f*(3.0-2.0*f);
 return texture2D(Grain,(i+f+0.5)/256.0).r;
}
float fbm(vec2 p) {
 float v=0.0, a=0.5;
 for(int i=0;i<4;i++){v+=a*noise(p); p=mat2(1.6,1.2,-1.2,1.6)*p+3.1; a*=0.5;}
 return v;
}
vec2 groundUV(vec3 p) { return vec2(atan(p.x,R-p.y)*R,p.z); }
float relief(vec2 q) {
 vec2 h=texture2D(Terrain,vec2(q.x/(6.2831853*R)+0.5,(q.y+256.0)/512.0)).rg;
 return dot(h,vec2(256.0,1.0))*(2.0/257.0)-0.25;
}

vec2 world(vec3 p) {
 float radial=length(p.xy-vec2(0,R));
 vec2 q=groundUV(p);
 float h=relief(q);
 float d=R-radial-max(h,0.0);
 float id=h>0.0?1.0:2.0;
 float rib=length(vec2(radial-(R-1.6),mod(p.z+8.0,24.0)-12.0))-0.24;
 if(rib<d){d=rib;id=3.0;}
 return vec2(d,id);
}
vec3 normalAt(vec3 p,float t) {
 float e=max(0.28,t*0.0002);
 vec2 k=vec2(1,-1)*e;
 return normalize(k.xyy*world(p+k.xyy).x+k.yyx*world(p+k.yyx).x+k.yxy*world(p+k.yxy).x+k.xxx*world(p+k.xxx).x);
}
vec2 roots(float a,float b,float c) {
 float disc=b*b-4.0*a*c;
 if(disc<0.0) return vec2(10000.0);
 float d=sqrt(disc);
 return vec2(-b-d,-b+d)/(2.0*a);
}
vec2 plantCenter(vec2 cell) {
 float aside=hash(cell+31.0);
 return (cell+0.5)*0.65+0.035*(vec2(aside,stir(aside*2048.0)/2048.0)-0.5);
}
// The same outline clips the intersection and locates the gilt edge.
float fanRadius(float angle,float seed) {
 float scallop=0.5+0.5*cos(angle*(seed>0.8?13.0:9.0)+seed*10.0);
 return (0.51+0.44*sqrt(scallop)+0.035*sin(5.0*angle+seed*31.0)
         +0.015*cos(63.0*angle));
}
void vegetation(vec3 ro,vec3 rd,inout float closest,inout float id,inout vec3 normal,inout vec2 leafUV) {
 vec2 cell=floor(ro.xz/0.65);
 vec2 direction=mix(vec2(-1),vec2(1),step(vec2(0),rd.xz));
 vec2 delta=0.65/max(abs(rd.xz),vec2(0.000001));
 vec2 edge=((cell+step(vec2(0),rd.xz))*0.65-ro.xz)/(direction*max(abs(rd.xz),vec2(0.000001)));
 float entry=0.0;
 for(int i=0;i<80;i++) {
  if(entry>=closest || cell.y*0.65>15.0 || (rd.y>0.0 && ro.y+rd.y*entry>5.0)) break;
  vec2 center=plantCenter(cell);
  if(center.x*direction.x>12.0)break;
  if(abs(center.x)<12.0 && center.y<15.0) {
   float seed=hash(cell);
   float base=relief(vec2(asin(center.x/R)*R,center.y));
   // A few water fans emerge from the submerged margin at the bend.
   bool margin=center.y< -4.0 && base<0.0 && (cell==vec2(-7,-11) ||
        cell==vec2(-5,-12) || cell==vec2(-8,-10) || cell==vec2(-4,-11));
   if(margin || (base>0.035 && seed>0.14 && noise(center*0.47)>0.29)) {
    if(margin) seed=0.16+0.21*seed;
    float y=R-sqrt((R-base)*(R-base)-center.x*center.x);
    vec3 origin=ro+rd*entry-vec3(center.x,y,center.y),ray=rd;
    float sway=(sin(Phases.z+cell.y*0.9)+0.38*sin(Phases.x+center.x))*0.030*Swell;
    origin.x+=sway*origin.y; ray.x+=sway*ray.y;
    bool shrub=seed<0.38,tall=seed>0.8;
    float height=(shrub?0.20+seed*0.25:(tall?1.05+(seed-0.8)*2.0:0.34+seed*1.03))*(1.0-smoothstep(11.0,15.0,center.y));
    if(margin) {
     height=-base+0.09+0.23*seed+0.013*sin(Phases.x+center.y*5.0);
     if(cell.x==-7.0) height+=0.18;
    }
    float spread=shrub?0.27:(tall?0.145:0.23);
    if(margin && cell.x>=-5.0) spread=0.21;
    float horizontal=dot(ray.xz,ray.xz);
    float along=dot(origin.xz,ray.xz);
    // No part of the plant leaves this cylinder: its crowns tilt and droop less than the margin.
    vec2 span=roots(horizontal,2.0*along,dot(origin.xz,origin.xz)-(spread+0.07)*(spread+0.07));
    span=vec2(max(span.x,0.0),min(span.y,closest-entry));
    vec2 rise=origin.y+ray.y*span;
    if(span.x<span.y && min(rise.x,rise.y)<height+0.11 && max(rise.x,rise.y)>0.0) {
     vec2 stem=roots(horizontal,2.0*along,dot(origin.xz,origin.xz)-0.000169);
     for(int j=0;j<2;j++) {
      float dt=j==0?stem.x:stem.y;
      float t=entry+dt;
      vec3 at=origin+ray*dt;
      if(dt>=0.0 && t<closest && at.y>=0.0 && at.y<height) {
       closest=t;id=5.0+seed;normal=normalize(vec3(at.x,at.x*sway,at.z));leafUV=vec2(atan(at.z,at.x)*0.02,at.y*0.5);
      }
     }
     for(int crown=0;crown<3;crown++) {
      if(crown==2 && !tall)break;
      float curvature=margin?-1.05:(shrub?0.85:(tall?4.4:3.0));
      float top=height*(1.0-float(crown)*(tall?0.26:0.33));
      float tilt=(margin?0.22:0.45)*sin(seed*31.0+float(crown)*2.3);
      float azimuth=seed*6.2831853+float(crown)*1.7;
      vec3 side=vec3(cos(azimuth)*cos(tilt),-sin(tilt),sin(azimuth)*cos(tilt));
      vec3 vertical=vec3(cos(azimuth)*sin(tilt),cos(tilt),sin(azimuth)*sin(tilt));
      vec3 across=vec3(-sin(azimuth),0,cos(azimuth));
      vec3 stemOrigin=origin-vec3(0,top,0);
      vec3 leafOrigin=vec3(dot(stemOrigin,side),dot(stemOrigin,vertical),dot(stemOrigin,across));
      vec3 leafRay=vec3(dot(ray,side),dot(ray,vertical),dot(ray,across));
      vec2 hits=roots(curvature*dot(leafRay.xz,leafRay.xz),leafRay.y+2.0*curvature*dot(leafOrigin.xz,leafRay.xz),leafOrigin.y+curvature*dot(leafOrigin.xz,leafOrigin.xz));
      for(int j=0;j<2;j++) {
       float dt=j==0?hits.x:hits.y;
       float t=entry+dt;
       vec3 at=leafOrigin+leafRay*dt;
       float a=atan(at.z,at.x);
       float size=spread*(1.0-float(crown)*0.13);
       float petal=size*fanRadius(a,seed);
       if(dt>=0.0 && t<closest && length(at.xz)<petal && (origin+ray*dt).y>0.0) {
        closest=t; id=4.0+seed; leafUV=at.xz/size;
        normal=side*(2.0*curvature*at.x)+vertical+across*(2.0*curvature*at.z);
        normal.y+=normal.x*sway;
        normal=normalize(normal);
        if(dot(normal,rd)>0.0)normal=-normal;
       }
      }
     }
    }
   }
  }
  if(edge.x<edge.y){entry=edge.x;edge.x+=delta.x;cell.x+=direction.x;}
  else {entry=edge.y;edge.y+=delta.y;cell.y+=direction.y;}
 }
}

float line(float x,float width,float across) { float aa=min(0.5,across*0.65); return (1.0-smoothstep(width+aa,width*2.0+aa,abs(fract(x)-0.5)))*(1.0-smoothstep(0.3,0.8,aa)); }
float line(float x,float width) { return line(x,width,fwidth(x)); }
const vec3 gold=vec3(1.0,0.61,0.24);
const vec3 dusk=vec3(0.025,0.135,0.19);
const vec3 pearl=vec3(1.0,0.93,0.67);

// A rose window. Two families of intersecting arcs share the same divisions
// as the outer panes. Fade the lead into the light at the centre.
vec3 windowLight(vec2 disk) {
 float r=length(disk), a=atan(disk.y,disk.x);
 float sector=a*12.0/6.2831853;
 float lobe=cos(12.0*a);
 float arc=r+0.105*lobe;
 float other=r-0.105*lobe;
 float clouds=fbm(disk*5.0+vec2(sin(Phases.w),cos(Phases.w))*0.25);
 float filigree=line(arc*3.0,0.012)+line(other*3.0,0.012);
 float seam=line(sector*2.0,0.011)*smoothstep(0.56,0.86,r);
 float band=smoothstep(0.82,0.84,r);
 float trim=line(r*13.0,0.04)+line(sector*12.0,0.08);
 float bead=length(vec2(fract(sector*4.0)-0.5,(r-0.91)*8.0));
 vec3 glass=mix(gold,dusk,smoothstep(0.23,1.08,r+0.24*(clouds-0.5)));
 glass+=gold*(0.14*lobe*lobe+0.26*clouds);
 glass=mix(glass,dusk,0.68*band);
 glass=mix(glass,ink,0.56*min(1.0,filigree+seam));
 glass+=gold*(band*trim*0.35+0.8*(1.0-smoothstep(0.06,0.16,bead)));
 glass+=gold*0.6*line(r*6.0+0.5,0.012);
 glass+=pearl*0.22*line(sector*8.0,0.035)*(1.0-smoothstep(0.25,0.63,r));
 glass=mix(glass,pearl,exp(-r*r*10.0));
 return mix(glass*0.83,pearl,1.0-smoothstep(0.135,0.15,r));
}
vec3 shade(vec3 p, vec3 rd, vec3 n,float t,float id,vec2 leafUV) {
 vec2 q=groundUV(p);
 float h=relief(q);
 vec3 light=normalize(vec3(0,R,190.0)-p);
 float diffuse=max(0.0,dot(n,light));
 float shadow=1.0;
 if(t<28.0 && id!=2.0 && id<3.0) {
  float reach=5.0, blocker=0.0;vec3 unusedNormal=vec3(0,1,0);vec2 unusedUV=vec2(0);
  vegetation(p+n*0.018,light,reach,blocker,unusedNormal,unusedUV);
  if(blocker>3.5)shadow=0.30;
 }
 float detail=1.0-smoothstep(8.0,75.0,t);
 float fine=mix(fbm(q*0.07),fbm(q*1.4),detail);
 vec3 col;
 if(id<1.5) {
  float fleck=fbm(q*9.0);
  float terrace=h*9.0+fleck*0.35;
  float layers=line(terrace,0.05);
  float grass=smoothstep(0.32,0.61,fine+0.46*(fleck-0.5));
  col=mix(coral*0.84,jade*0.82,grass);
  col=mix(ink,col,(0.35+0.72*diffuse*shadow)*(0.55+0.85*fleck));
  col+=gold*layers*0.145;
  col+=paper*line(terrace*3.0,0.04)*0.065;
  col+=gold*smoothstep(0.64,0.78,fleck)*0.68;
  col=mix(col,ink,line(q.x*24.0+q.y*9.0+fleck,0.04)*0.16*detail);
 } else if(id<2.5) {
  float a=q.x*9.0+q.y*21.0+Phases.x;
  float b=q.y*37.0-q.x*17.0-Phases.y;
  float c=q.x*84.0-q.y*36.0+Phases.x*2.0;
  float wave=sin(a)+0.45*sin(b)+0.12*sin(c);
  vec3 wn=normalize(n+vec3(cos(a)*0.03-cos(b)*0.026+cos(c)*0.023,0.,cos(a)*0.07+cos(b)*0.055-cos(c)*0.010)*(0.7+0.6*Swell));
  vec3 mirror=reflect(rd,wn);
  float crossLight=abs(mirror.x-light.x);
  float path=exp(-crossLight*4.2);
  float sky=smoothstep(0.08,0.38,mirror.y);
  float silk=fbm(q*vec2(2.5,13.0)+vec2(sin(Phases.y),cos(Phases.x)));
  col=mix(dusk*0.50,jade*0.67,0.22*silk+0.63*sky);
  col+=vec3(0.53,0.28,0.10)*path*(0.35+sky);
  float glint=length((mirror.xy-light.xy)*vec2(1.1,0.68));
  col+=gold*(1.0-smoothstep(0.04,0.29,glint))*0.46;
  col+=pearl*0.36*(1.0-smoothstep(0.062,0.10,glint+0.12*(silk-0.5)));
  float crest=line(q.y*6.0+wave*0.32+silk,0.044);
  col+=mix(jade,gold,path)*crest*smoothstep(0.34,0.76,silk)*0.45;
  float coast=1.0-smoothstep(0.0,0.05,-h);
  col+=paper*coast*(0.24+0.15*wave);
  col=mix(col,mix(dusk,jade,0.45*fine),smoothstep(12.0,42.0,t));
 } else if(id<3.5) {
  float panel=line(q.x*1.1,0.022);
  float rail=atan(mod(p.z+8.0,24.0)-12.0,length(p.xy-vec2(0,R))-R+1.6);
  col=mix(ink,dusk,diffuse)+gold*(0.25*diffuse+panel*0.28);
  col+=gold*(line(rail*1.6,0.035)*0.45+line(q.x*4.0,0.08)*0.15);
 } else if(id<5.0) {
  float seed=id-4.0;
  float a=atan(leafUV.y,leafUV.x);
  float r=length(leafUV);
  float rib=(a*(seed>0.8?13.0:9.0)+seed*10.0)/6.2831853;
  float fold=abs(fract(rib+0.5)-0.5);
  float edge=fanRadius(a,seed)-r;
  float lightness=abs(dot(n,light));
  float striae=line(r*12.0+fold*3.0,0.055);
  float veins=line(rib+0.5,0.021)+0.42*line(rib*5.0+0.5,0.045);
  vec3 pigment=seed<0.38?mix(coral,gold,0.32):(seed>0.8?paper:jade);
  col=mix(ink,pigment,(0.22+0.78*lightness)*(1.0-fold)*smoothstep(0.0,0.62,r));
  col+=pigment*striae*0.16;
  col+=pearl*(0.30*veins+0.4*smoothstep(0.64,0.93,r)*lightness);
  float cut=1.0-smoothstep(0.005,0.022+min(0.07,fwidth(edge)),edge);
  col=mix(col,pearl,cut*0.62);
  col+=gold*line(edge*12.0,0.048)*0.29;
 } else {
  col=mix(ink,coral,0.38*diffuse+0.15);
  col+=gold*(line(leafUV.y*25.0,0.055)*0.27+0.58*pow(1.0-abs(dot(n,rd)),2.0));
 }
 // Side walls recede into blue air. The banks catch warm mist along the axis.
 float axial=exp(-5.5*abs(rd.x-light.x));
 float mist=smoothstep(3.0,30.0,t)*exp(-abs(rd.y)*5.0);
 vec3 air=mix(vec3(0.08,0.32,0.36),gold,axial*0.82);
 col=mix(col,air,0.66*(1.0-exp(-t*0.057)));
 return col+vec3(0.76,0.43,0.19)*mist*(0.22+axial);
}
void main() {
 vec2 uv=(2.0*gl_FragCoord.xy-Resolution)/Resolution.y;
 uv=mat2(0.9982,-0.06,0.06,0.9982)*uv;
 vec3 ro=vec3(-3.5+Drift.x*0.06,0.72+Drift.y*0.012,-8.0);
 vec3 forward=normalize(vec3(0.12,0.13,1.0));
 vec3 right=normalize(cross(forward,vec3(0,1,0)));
 vec3 up=cross(right,forward);
 vec3 rd=normalize(forward*1.65-right*uv.x+up*uv.y);
 vec2 oc=ro.xy-vec2(0,R);
 float aa=max(0.00000001,dot(rd.xy,rd.xy)),bb=dot(oc,rd.xy);
 float shell=(-bb+sqrt(bb*bb-aa*(dot(oc,oc)-R*R)))/aa;
 float end=(190.0-ro.z)/rd.z;
 float t=min(shell,end),id=0.0;
 bool hit=shell<end;
 if(hit)id=relief(groundUV(ro+rd*t))>0.0?1.0:2.0;
 // Ribs reach 1.84 in from the wall; the rest of the margin covers the march's hit distance.
 float hollow=R-1.87;
 vec2 empty=roots(aa,2.0*bb,dot(oc,oc)-hollow*hollow);
 float march=0.015;
 for(int i=0;i<144;i++) {
  if(march>empty.x)march=max(march,empty.y);
  if(march>=t)break;
  vec2 d=world(ro+rd*march);
  if(d.x<max(0.0008,march*0.00013)){hit=true;id=d.y;t=march;break;}
  march+=max(0.001,d.x*0.72);
 }
 vec3 n=vec3(0,1,0);
 if(id==2.0)n=normalize(vec3(-(ro+rd*t).x,R-(ro+rd*t).y,0));
 else if(hit)n=normalAt(ro+rd*t,t);
 vec2 leafUV=vec2(0);
 vegetation(ro,rd,t,id,n,leafUV);
 hit=hit||id>3.5;
 vec2 disk=((ro+rd*end).xy-vec2(0,R))/R;
 vec3 col;
 if(hit) col=shade(ro+rd*t,rd,n,t,id,leafUV);
 else col=windowLight(disk);
 float radius=length(disk);
 col+=gold*(0.27*exp(-radius*2.3)+0.12*exp(-abs(disk.y)*12.0-radius));
 float grain=hash(floor(gl_FragCoord.xy));
 col+=(grain-0.5)*0.034;
 col*=1.0-0.30*dot(uv,uv)/3.7;
 gl_FragColor=vec4(pow(max(col,vec3(0.0)),vec3(1.03)),1.0);
}
