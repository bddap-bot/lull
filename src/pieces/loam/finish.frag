// The sum of all turns made into one picture, and the noise that is left in its light smoothed
// away in passes that reach less far each time. What each spot is painted, which way it faces and
// how far off it is keep the light of one thing from running into the next.
varying vec2 At;
uniform vec2 Size;
uniform vec4 Turns; // Of this layer, of what things are painted, of what tells how far they are, and whether this is the layer that does.
uniform vec4 Pass;  // How far it reaches, how unlike light may be, whether it is the first, and 1 the last on light alone, 2 the one for the lens.
uniform vec4 Lens;
uniform float Part; // Whether only a part of each pixel may be this, which its alpha tells.
uniform sampler2D From;
uniform sampler2D Plain;
uniform sampler2D Far;

float tone(vec3 c) { return dot(c,vec3(0.3,0.5,0.2)); }
vec3 paint(vec2 at) { return texture2D(Plain,at).rgb/Turns.y+0.015; }
// The same without lone specks.
vec3 painted(vec2 at) {
 vec2 e=1.0/Size; vec3 most=vec3(0),least=vec3(9);
 for(int y=-1;y<=1;y++) for(int x=-1;x<=1;x++) if(x!=0||y!=0) { vec3 p=paint(at+vec2(x,y)*e); most=max(most,p); least=min(least,p); }
 return clamp(paint(at),least,most);
}
vec4 light(vec2 at) {
 vec4 c=texture2D(From,at);
 if(Pass.z<0.5) return c;
 if(Part>0.5) return vec4(c.rgb/max(c.a,1e-4),min(c.a,1.0));
 return vec4(c.rgb/Turns.x/paint(at),c.a/Turns.x);
}
float softness(vec2 at) { return max(0.55*blur(unkept(texture2D(Far,at).a/Turns.z),Lens,Size.y),0.32*clamp(Size.y/2160.0,0.8,1.0)); }
// The same with what is spread over this from beside it: between two depths the mean of them may be sharp
// where neither is.
float soft(vec2 at) {
 float most=softness(at),unit=Size.y/2160.0;
 for(int k=0;k<8;k++) {
  float turn=float(k)*0.7853982,off=(mod(float(k),2.0)<0.5?4.0:10.0)*unit,there=softness(at+vec2(cos(turn),sin(turn))*off/Size);
  most=max(most,there*smoothstep(0.25*off,0.5*off,there));
 }
 return most;
}
void main() {
 vec2 e=1.0/Size;
 vec4 here=light(At);
 if(Part>0.5&&here.a<=0.0) { gl_FragColor=vec4(0); return; }
 if(Pass.z>0.5) {
  // A lone speck brighter or darker than every neighbor is noise.
  float most=0.0,least=1e5;
  for(int y=-1;y<=1;y++) for(int x=-1;x<=1;x++) if(x!=0||y!=0) {
   vec4 s=light(At+vec2(x,y)*e); if(Part<0.5||s.a>0.0) { float b=tone(s.rgb); most=max(most,b); least=min(least,b); }
  }
  float own=tone(here.rgb); here.rgb*=clamp(own,min(least,most),most)/max(own,1e-5);
 }
 if(Pass.w>1.5) {
  // What the lens has blurred is smooth, however few rays went through it, and nothing is sharper than
  // glass and film would have it. The looks lie in no rows, or the noise would.
  float reach=soft(At);
  vec4 all=here; float whole=1.0,near=here.a,back=near;
  for(int k=0;k<24;k++) {
   float turn=float(k)*2.4,out_=2.5*sqrt((float(k)+0.5)/24.0);
   vec2 at=At+vec2(cos(turn),sin(turn))*out_*e*reach;
   float w=exp(-out_*out_*0.30)*mix(0.45,1.0,smoothstep(0.2,0.8,softness(at)/reach));
   vec4 s=light(at); all+=s*w; whole+=w; near=min(near,s.a); back=max(back,s.a);
  }
  vec3 seen=all.rgb/whole;
  // Where it is sharp what is small stands out from what is round it, but no farther than that goes, and
  // not before the noise is gone.
  vec3 round_=vec3(0),low=vec3(1e5),high=vec3(0);
  for(int y=-1;y<=1;y++) for(int x=-1;x<=1;x++) { vec3 s=light(At+vec2(x,y)*1.5*e).rgb; round_+=s/9.0; low=min(low,s); high=max(high,s); }
  seen=mix(seen,clamp(here.rgb+0.9*(here.rgb-round_),0.85*low,1.15*high),(1.0-smoothstep(0.35,0.9,reach))*smoothstep(16.0,64.0,Turns.x)*(1.0-Part));
  if(Turns.w>0.5) {
   // Where the sun burns, an edge mixed evenly is all burnt: there the darker side counts for more.
   vec3 even=vec3(0); float much=0.0,most=0.0;
   for(int y=-1;y<=1;y++) for(int x=-1;x<=1;x++) {
    vec3 s=light(At+vec2(x,y)*e).rgb; float b=tone(s),w=exp(-float(x*x+y*y)*0.9)/(1.0+b);
    even+=s*w; much+=w; most=max(most,b);
   }
   seen=mix(seen,even/much,smoothstep(0.8,2.5,most)*(1.0-smoothstep(0.4,1.2,reach)));
  }
  // A blurred edge is as far as one side of it or the other, for between them there is nothing for the
  // sun to fall on. What mixes the sun on both is the picture as it is seen.
  float far=all.a/whole,wide=back-near; far=mix(far,far*2.0<near+back?near-0.1*wide:back+0.1*wide,smoothstep(0.006,0.018,wide));
  gl_FragColor=vec4(seen,Turns.w>0.5?far:Part>0.5?here.a:all.a/whole); return;
 }
 vec4 plain=texture2D(Plain,At)/Turns.y; float far=texture2D(Far,At).a/Turns.z;
 // How bright it is round here and how much that varies: a pixel far outside of that is noise.
 vec2 by=e*(Pass.z>0.5?1.0:Pass.x); float mean=0.0,square=0.0,many=0.0;
 for(int y=-1;y<=1;y++) for(int x=-1;x<=1;x++) {
  vec4 s=light(At+vec2(x,y)*by); float w=Part>0.5?step(1e-5,s.a):exp(-abs(texture2D(Far,At+vec2(x,y)*by).a/Turns.z-far)*30.0);
  float b=tone(s.rgb); mean+=b*w; square+=b*b*w; many+=w;
 }
 mean/=many; float vary=sqrt(max(0.0,square/many-mean*mean));
 // Light found by chance varies as the root of how much there is.
 float near=1.0/(Pass.y*sqrt(mean+0.003)),level=mean+clamp(tone(here.rgb)-mean,-1.1*vary,1.1*vary);
 float odd=(tone(here.rgb)-level)*near,own=0.14*max(exp(-odd*odd),0.02);
 // Nor is one much brighter than the rest a light of its own.
 float most=Pass.z>0.5&&Turns.w<0.5?2.2*mean+0.02:1e5;
 here.rgb*=min(1.0,most/max(tone(here.rgb),1e-5));
 vec3 sum=here.rgb*own; float total=own,deep=here.a,parts=1.0,wide=Turns.w>0.5?max(soft(At)*1.6,0.3):0.0;
 for(int y=-2;y<=2;y++) for(int x=-2;x<=2;x++) if(x!=0||y!=0) {
  vec2 o=vec2(x,y),at=At+o*e*Pass.x; vec4 s=light(at); s.rgb*=min(1.0,most/max(tone(s.rgb),1e-5));
  if(Part>0.5&&s.a<=0.0) continue;
  if(wide>0.0) { float with=exp(-dot(o,o)*Pass.x*Pass.x/wide/wide); deep+=s.a*with; parts+=with; }
  float unlike=(tone(s.rgb)-level)*near,w=0.14*exp(-dot(o,o)*0.35-unlike*unlike);
  if(Part<0.5) {
   vec4 p=texture2D(Plain,at)/Turns.y; vec3 off=abs(p.rgb-plain.rgb)/(p.rgb+plain.rgb+0.03);
   w*=exp(-dot(off,vec3(2.0))-abs(p.a-plain.a)*5.0-abs(texture2D(Far,at).a/Turns.z-far)*50.0/Pass.x);
  }
  sum+=s.rgb*w; total+=w;
 }
 sum/=total;
 if(Pass.w>0.5) { if(Part<0.5) sum*=painted(At); else here.a=1.0; }
 if(wide>0.0) here.a=deep/parts;
 gl_FragColor=vec4(sum,here.a);
}
