varying vec2 At;
uniform vec4 Lens;   // Half the picture's width and height at a distance of one, the lens's radius, where it is sharp.
uniform vec2 Size;
uniform vec3 Eye;
uniform vec3 Right;
uniform vec3 Up;
uniform vec3 Ahead;
uniform float Turn;  // Which sample of each pixel this is.
uniform float Legs;  // How often light may be thrown on.
uniform float Layer; // 0 what the crowns light, 1 what the sun does, 2 and 3 the same of the creek's bed, 4 what the creek mirrors, 5 how things are painted.

float Seed,Own;
vec2 Pixel;
// Spread evenly over the turns of one pixel, unlike its neighbors, and each pick in an order of its
// own, for picks that go in step leave a grain that no number of turns takes away.
vec2 pick() {
 Seed+=1.0;
 float k=Seed+Own;
 vec2 start=vec2(hash(Pixel+k*vec2(17.13,3.71)),hash(Pixel.yx+k*vec2(5.97,23.3)+91.0));
 float stride=mod((Seed-1.0)*11.0,64.0)*2.0+1.0;
 return fract(start+Turn*fract(stride*vec2(0.7548776662,0.5698402910)));
}
vec3 around(vec3 n,vec2 u,float share) {
 vec3 a=normalize(cross(n,abs(n.y)<0.9?vec3(0,1,0):vec3(1,0,0))),b=cross(n,a);
 float turn=6.2831853*u.x,r=sqrt(u.y*share);
 return normalize(a*cos(turn)*r+b*sin(turn)*r+n*sqrt(max(0.0,1.0-r*r)));
}
bool water(float face) { return fetch(Faces,face*4.0+3.0,FACE_ROWS).w>=WATER; }

// The sun on what was met, before the crowns take their share of it.
vec3 sunned(Met m,vec3 d) {
 float faces=dot(m.normal,Sun);
 vec3 color=faces>0.0?m.color*faces:m.through*-faces;
 if(faces>0.0&&m.gloss>0.0) {
  vec3 h=normalize(Sun-d); float a=m.rough*m.rough,c=dot(h,m.normal);
  float e=c*c*(a*a-1.0)+1.0,q=a*a/max(3.1416*e*e,1e-6);
  color+=vec3(m.gloss*(0.04+0.96*fifth(1.0-dot(h,Sun)))*min(q,40.0)*faces*0.785);
 }
 if(dot(color,vec3(1))<1e-4) return vec3(0);
 vec3 to=around(Sun,pick(),0.00004);
 vec3 from=m.at+m.flat_*(faces>0.0?0.004:-0.004);
 walk(from,to,400.0,true,0.0,false);
 // Water lets most of it through.
 if(Face>=0.0&&water(Face)) { walk(from+to*(T+0.003),to,400.0,true,0.0,false); }
 return Face<0.0||water(Face)?color*Sunlight:vec3(0);
}

void main() {
 vec2 pixel=gl_FragCoord.xy; Pixel=pixel; Seed=0.0; Own=0.0;
 bool mirror=Layer>3.5&&Layer<4.5,plain=Layer>4.5;
 // All pixels step through the same spots, for an edge to be smooth after few turns. Of the lens four
 // that lie in a square have each their own: more would be noise where a thing is hardly blurred, and the
 // same for all would show what is far out of focus as so many copies of itself.
 vec4 spot=fract(0.5+Turn*vec4(0.8566748839,0.7338918566,0.6287067210,0.5385972572)); vec2 u=spot.xy; Seed=2.0;
 // A tent wide enough that no edge is a staircase.
 u=vec2(u.x<0.5?sqrt(2.0*u.x)-1.0:1.0-sqrt(2.0-2.0*u.x),u.y<0.5?sqrt(2.0*u.y)-1.0:1.0-sqrt(2.0-2.0*u.y));
 vec2 on=((pixel+u*0.70)/Size*2.0-1.0)*Lens.xy;
 vec3 o,d;
 if(mirror) { // As the eye would see it from under the water, all around.
  vec2 e=(pixel+u*0.70)/Size*2.0-1.0;
  vec3 n=vec3(e.x,1.0-abs(e.x)-abs(e.y),e.y);
  if(n.y<0.0) { gl_FragColor=vec4(0); return; }
  d=normalize(n); o=Eye;
 } else {
  d=Ahead+Right*on.x+Up*on.y;
  float fourth=mod(floor(pixel.x),2.0)+2.0*mod(floor(pixel.y),2.0);
  vec2 through_=fract(spot.zw+fourth*vec2(0.25,0.3819660));
  float r=sqrt(through_.x)*Lens.z,turn=through_.y*6.2831853;
  vec3 aside=Right*cos(turn)*r+Up*sin(turn)*r;
  o=Eye+aside; d=normalize(d*Lens.w-aside);
 }
 // Every layer sees a pixel through the same spots of it and of the lens, so that on an edge they
 // all have as much of either side; what comes after is each layer's own.
 Own=Layer*32.0;
 vec3 light=vec3(0),share=vec3(1);
 float mark=0.0;
 if(Layer>1.5&&!plain) {
  if(mirror) { // From the water on.
   // Down to where the water lies that way, and off it again.
   float t=(level(18.0)-Eye.y)/-d.y;
   for(int k=0;k<5;k++) t=(level(clamp(-Eye.z-d.z*t,0.0,60.0))-Eye.y)/-d.y;
   o+=vec3(d.x,-d.y,d.z)*min(t,90.0); o.y+=0.02;
  } else {
   walk((o-WATER_LOW)*WATER_FINE,d*WATER_FINE,400.0,false,WATER_ROOT,true);
   if(Face<0.0) { gl_FragColor=vec4(0); return; }
   vec4 a=fetch(Faces,Face*4.0,FACE_ROWS),b=fetch(Faces,Face*4.0+1.0,FACE_ROWS),c=fetch(Faces,Face*4.0+2.0,FACE_ROWS);
   vec3 n=normalize(turned(a.w)*(1.0-Bary.x-Bary.y)+turned(b.w)*Bary.x+turned(c.w)*Bary.y);
   o+=d*(T+0.002); d=refract(d,n,1.0/1.33);
   mark=1.0;
  }
 }
 bool under=Layer>1.5&&Layer<3.5,fine=true;
 for(int leg=0;leg<BOUNCES;leg++) {
  walk(o,d,400.0,false,0.0,false);
  float far=T;
  if(Face<0.0) { light+=share*beyond(d,fine?1.0:0.0); if(leg==0&&Layer<1.5) mark=Layer<0.5?0.0:1.0; break; }
  if(water(Face)) {
   if(leg==0&&Layer<0.5) { mark=1.0; break; }
   if(leg==0&&Layer<1.5) { gl_FragColor=vec4(0,0,0,kept(T)); return; }
   o+=d*(T+0.002); continue;
  }
  Met m=met(o,d);
  float coat=m.gloss*(0.04+0.96*fifth(1.0+dot(m.normal,d)));
  // Its shine too, or what shines on a deep color is told from noise by nothing.
  if(plain) { gl_FragColor=vec4(m.color+0.5*m.through+coat,dot(m.normal,vec3(0.35,0.45,0.20))*0.5+0.5); return; }
  // Nothing shines that is under water.
  if(under&&leg==0) { share*=exp(-vec3(0.05,0.11,0.24)*far*1.6); m.gloss=coat=0.0; }
  if(leg==0&&(Layer==1.0||Layer==3.0)) {
   vec3 c=sunned(m,d)*share;
   // What burns out would leave stairs along its edge.
   gl_FragColor=vec4(c/(1.0+0.15*max(c.x,max(c.y,c.z))),Layer<2.0?kept(far):1.0); return;
  }
  // Light from the sun's patches, thrown on by what they fall on.
  if((leg>0||mirror)&&Sunlight.x>0.0) {
   float lit=dapple(m.at,vec4(0));
   if(lit>0.03) light+=min(share*sunned(m,d)*lit,vec3(4));
  }
  vec2 v=pick(),w=pick();
  // As often as it gives its share of the light, or few rays would carry most of it.
  vec3 whole=m.color+m.through;
  float shine=min(coat/(coat+max(whole.x,max(whole.y,whole.z))+1e-4),0.9)*step(0.001,m.gloss);
  // On a deep color all but its red may be shine, which few rays would leave to chance.
  shine=max(shine,min(coat*5.0,0.20));
  if(leg>1||coat<=0.0) shine=0.0;
  if(v.x<shine) {
   float a=m.rough*m.rough; float c=sqrt((1.0-w.y)/(1.0+(a*a-1.0)*w.y));
   vec3 x=normalize(cross(m.normal,abs(m.normal.y)<0.9?vec3(0,1,0):vec3(1,0,0))),y=cross(m.normal,x);
   float s=sqrt(1.0-c*c),turn=6.2831853*w.x;
   vec3 h=x*cos(turn)*s+y*sin(turn)*s+m.normal*c;
   d=reflect(d,h);
   if(dot(d,m.flat_)<=0.0) break;
   share*=coat/shine; o=m.at+m.flat_*0.004;
  } else {
   float thru=max(m.through.x,max(m.through.y,m.through.z));
   thru=thru/(thru+max(m.color.x,max(m.color.y,m.color.z))+1e-5);
   bool over=v.y<thru;
   share*=(over?m.through/thru:m.color/(1.0-thru))/(1.0-shine);
   vec3 n=over?-m.normal:m.normal;
   d=around(n,w,1.0);
   float side=dot(d,m.flat_);
   if((side<0.0)!=over) d=reflect(d,m.flat_);
   o=m.at+m.flat_*(over?-0.004:0.004);
  }
  fine=false;
  if(Legs<float(BOUNCES)&&float(leg)>Legs-1.5) { light+=share*Above*GUESS; break; }
  float left=max(share.x,max(share.y,share.z));
  if(leg>1) { if(hash(Pixel+Turn*7.7+float(leg)*31.0)>left) break; share/=max(left,1e-3); }
 }
 if(!(dot(light,vec3(1))>=0.0)) light=vec3(0);
 gl_FragColor=vec4(min(light,vec3(12)),mirror?1.0:mark);
}
