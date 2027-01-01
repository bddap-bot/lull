// Rays through boxes of boxes of triangles. All lengths are decimetres.
uniform highp sampler2D Nodes; // Boxes of each shape.
uniform highp sampler2D Faces; // The triangles in them.
uniform highp sampler2D Tops;  // Boxes of what stands in the scene, then where each stands.
uniform float Things;
uniform float Bare; // Whether to pass by the mushrooms that are new at this stop.

vec4 fetch(highp sampler2D from,float i,float rows) {
 float row=floor(i/ACROSS);
 return texture2D(from,vec2((i-row*ACROSS+0.5)/ACROSS,(row+0.5)/rows));
}

float T,Face,Thing;
vec2 Bary;
bool Without=false; // The same as `Bare`, for some rays.

// From `at` in the tree of one shape if `alone`, in that shape's own measure, else through the
// whole scene. A node is one texel: on each axis where its box begins and ends, then where to go
// on when it is missed, or below zero what a last one holds.
void walk(vec3 o,vec3 d,float far,bool any,float at,bool alone) {
 T=far; Face=-1.0; Thing=-1.0;
 d+=vec3(equal(d,vec3(0)))*1e-7;
 vec3 so=(o-LOW)*FINE,sd=d*FINE,si=1.0/sd;
 vec3 oo=so,dd=sd,inv=si;
 if(alone) { oo=o; dd=d; inv=1.0/d; }
 bool within=alone;
 float back=0.0,thing=-1.0;
 for(int n=0;n<2000;n++) {
  // Every ray of a bundle looks for its next leaf before any of them opens one, which is what
  // keeps a graphics card busy.
  float leaf=0.0; bool done=false;
  for(int m=0;m<8;m++) {
   vec4 a;
   if(within) a=fetch(Nodes,at,NODE_ROWS); else a=fetch(Tops,at,TOP_ROWS);
   if(a.w==END) {
    if(!within||alone) { done=true; break; }
    within=false; at=back; oo=so; dd=sd; inv=si;
    continue;
   }
   vec3 low=floor(a.xyz/(STEPS+1.0)),high=a.xyz-low*(STEPS+1.0);
   // Of the scene's own boxes none has to close with another.
   float over=within?OVER:0.0;
   vec3 p=(low-over-oo)*inv,q=(high+over-oo)*inv,lo=min(p,q),hi=max(p,q);
   if(max(max(lo.x,lo.y),max(lo.z,0.0))>min(min(hi.x,hi.y),min(hi.z,T))) { at=a.w<0.0?at+1.0:a.w; continue; }
   at+=1.0;
   if(a.w<0.0) { leaf=-a.w; break; }
  }
  if(done) break;
  if(leaf==0.0) continue;
  if(!within) {
   thing=leaf-1.0;
   float i=Things+thing*4.0;
   vec4 kept=fetch(Tops,i+3.0,TOP_ROWS);
   if((Without||Bare>0.5)&&kept.w>=1.0) continue;
   back=at;
   vec4 x=fetch(Tops,i,TOP_ROWS),y=fetch(Tops,i+1.0,TOP_ROWS),z=fetch(Tops,i+2.0,TOP_ROWS);
   vec4 from=vec4(o,1);
   oo=vec3(dot(x,from),dot(y,from),dot(z,from));
   dd=vec3(dot(x.xyz,d),dot(y.xyz,d),dot(z.xyz,d));
   dd+=vec3(equal(dd,vec3(0)))*1e-7;
   inv=1.0/dd;
   at=kept.x;
   within=true;
   continue;
  }
  float first=floor(leaf/8.0),count=leaf-first*8.0;
  for(int k=0;k<MOST;k++) {
   if(float(k)>=count) break;
   float face=(first+float(k))*4.0;
   vec4 g=fetch(Faces,face,FACE_ROWS);
   vec3 e=fetch(Faces,face+1.0,FACE_ROWS).xyz,f=fetch(Faces,face+2.0,FACE_ROWS).xyz;
   vec3 h=cross(dd,f),s=oo-g.xyz,r=cross(s,e);
   float over=1.0/dot(e,h),u=dot(s,h)*over,w=dot(dd,r)*over,t=dot(f,r)*over;
   if(u>=-SLACK&&w>=-SLACK&&u+w<=1.0+SLACK&&t>0.0&&t<T) { T=t; Face=first+float(k); Thing=thing; Bary=max(vec2(u,w),0.0); Bary/=max(1.0,Bary.x+Bary.y); }
  }
  if(any&&Face>=0.0) return;
 }
}

vec2 two(float both) { float a=floor(both/(STEPS+1.0)); return vec2(a,both-a*(STEPS+1.0))/STEPS; }
vec3 turned(float both) {
 vec2 e=two(both)*2.0-1.0;
 vec3 n=vec3(e.x,1.0-abs(e.x)-abs(e.y),e.y);
 if(n.y<0.0) n.xz=(1.0-abs(n.zx))*vec2(n.x<0.0?-1.0:1.0,n.z<0.0?-1.0:1.0);
 return normalize(n);
}
