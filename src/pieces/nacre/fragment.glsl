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
   if(base>0.035 && seed>0.14 && noise(center*0.47)>0.29) {
    float y=R-sqrt((R-base)*(R-base)-center.x*center.x);
    vec3 origin=ro+rd*entry-vec3(center.x,y,center.y),ray=rd;
    float sway=sin(Phases.z+cell.y*0.9)*0.023*Swell;
    origin.x+=sway*origin.y; ray.x+=sway*ray.y;
    bool shrub=seed<0.38,tall=seed>0.8;
    float height=(shrub?0.20+seed*0.25:(tall?1.05+(seed-0.8)*2.0:0.34+seed*1.03))*(1.0-smoothstep(11.0,15.0,center.y));
    float spread=shrub?0.27:(tall?0.145:0.23);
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
       closest=t;id=4.0+seed;normal=normalize(vec3(at.x,at.x*sway,at.z));leafUV=vec2(atan(at.z,at.x)*0.02,at.y*0.5);
      }
     }
     for(int crown=0;crown<3;crown++) {
      if(crown==2 && !tall)break;
      float curvature=shrub?0.85:(tall?4.4:3.0);
      float top=height*(1.0-float(crown)*(tall?0.26:0.33));
      float tilt=0.40*sin(seed*31.0+float(crown)*2.3);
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
       float petal=spread*(0.84+0.16*cos(a*(tall?13.0:9.0)+seed*10.0))*(1.0-float(crown)*0.13);
       if(dt>=0.0 && t<closest && length(at.xz)<petal && (origin+ray*dt).y>0.0) {
        closest=t; id=4.0+seed; leafUV=at.xz;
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
vec3 environment(vec3 rd) {
 float glow=pow(max(0.0,dot(rd,normalize(vec3(-0.35,0.7,0.6)))),5.0);
 return mix(vec3(0.14,0.31,0.35),vec3(0.93,0.81,0.61),glow);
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
 float contour=line(h*15.0,0.035)*smoothstep(0.58,0.8,h);
 vec3 col;
 if(id<1.5) {
  col=mix(coral,paper,0.30+0.28*fine);
  col=mix(col,ink,contour*0.09*detail);
  float grass=smoothstep(0.35,0.63,fbm(q*0.8))*smoothstep(0.16,0.6,h);
  col=mix(col,mix(ink,jade,0.6+0.4*fine),grass*0.80);
  float etch=line(q.x*24.0+q.y*9.0+noise(q*3.0),0.06);
  col*=vec3(0.28,0.38,0.39)+vec3(1.25,1.08,0.80)*diffuse*shadow;
  col-=etch*0.035*detail;
 } else if(id<2.5) {
  float a=q.x*9.0+q.y*21.0+Phases.x;
  float b=q.y*37.0-q.x*17.0-Phases.y;
  float c=q.x*84.0-q.y*36.0+Phases.x*2.0;
  float wave=sin(a)+0.45*sin(b)+0.12*sin(c);
  vec3 wn=normalize(n+vec3(cos(a)*0.03-cos(b)*0.026+cos(c)*0.023,0.,cos(a)*0.07+cos(b)*0.055-cos(c)*0.010)*(0.7+0.6*Swell));
  float fresnel=0.05+0.85*pow(1.0-max(dot(-rd,wn),0.0),3.0);
  col=mix(ink*0.65,jade*0.64,exp(min(h,0.0)*5.0));
  col=mix(col,environment(reflect(rd,wn)),fresnel*0.78);
  float crest=smoothstep(1.0,1.5,wave)*smoothstep(0.3,0.7,noise(q*2.0));
  col+=paper*crest*(0.018+0.07*fresnel);
  float coast=1.0-smoothstep(0.0,0.055,-h);
  col=mix(col,paper,coast*0.25*(0.65+0.2*wave));
  float glint=pow(max(0.0,dot(reflect(-light,wn),-rd)),48.0);
  col+=paper*glint*0.75;
 } else if(id<3.5) {
  float panel=line(q.x*1.1,0.04);
  col=mix(ink,coral,0.5+0.4*diffuse);
  col=mix(col,paper,panel*0.27);
  col+=paper*pow(max(0.0,dot(reflect(-light,n),-rd)),32.0)*0.5;
 } else {
  vec2 local=leafUV;
  float vein=line(atan(local.y,local.x)*9.0/6.28318+length(local)*3.0,0.04);
  float seed=id-4.0;
  col=seed<0.38?mix(paper,coral,0.18):(seed>0.8?mix(coral,paper,0.62):mix(jade,paper,0.18+0.28*sin(seed*23.0)));
  col=mix(col,ink,vein*0.38);
  col*=vec3(0.25,0.39,0.40)+vec3(1.05,0.92,0.68)*(0.35+0.65*abs(dot(n,light)));
  col+=paper*line(length(local)*55.0+sin(atan(local.y,local.x)*18.0)*0.23,0.025)*0.09;
  col+=coral*pow(1.0-abs(dot(n,-rd)),3.0)*0.4;
 }
 float hatch=line((q.x+q.y*0.44)*35.0,0.08)*(1.0-diffuse);
 col*=1.0-hatch*0.01*detail;
 float fog=1.0-exp(-t*0.011);
 return mix(col,vec3(0.42,0.64,0.61),fog*0.91);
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
 vec3 col=environment(rd);
 if(hit){vec3 p=ro+rd*t;col=shade(p,rd,n,t,id,leafUV);}
 else {
  float end=(190.0-ro.z)/rd.z;
  vec3 p=ro+rd*end;
  vec2 disk=(p.xy-vec2(0,R))/R;
  float r=length(disk),a=atan(disk.y,disk.x);
  float ribs=line(a*24.0/6.28318,0.014,min(fwidth(a),fwidth(atan(-disk.y,-disk.x)))*24.0/6.28318)+line(r*9.0,0.015);
  col=mix(vec3(0.65,0.78,0.68),paper,0.45);
  col=mix(col,ink,clamp(ribs,0.,1.)*0.5);
  col=mix(col,paper,(1.0-smoothstep(0.20,0.23,r)));
  float cloud=fbm(disk*12.0+vec2(sin(Phases.w),cos(Phases.w))*0.08);
  col*=0.85+cloud*0.23;
 }
 float grain=hash(floor(gl_FragCoord.xy))*0.012;
 col+=grain-0.006;
 col*=1.0-0.14*dot(uv,uv)/3.0;
 gl_FragColor=vec4(pow(max(col,vec3(0.0)),vec3(0.88)),1.0);
}
