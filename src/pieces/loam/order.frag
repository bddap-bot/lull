varying vec2 At;
uniform highp sampler2D Before; // The same of the picture before.
uniform float Layer; // Whether there is a picture of the ground without the new mushrooms.
uniform vec4 Lens;
uniform vec2 Size;
uniform vec3 Right;
uniform vec3 Up;
uniform vec3 Eye;
uniform vec3 Ahead;
// Whether what a ray meets is a mushroom new at this stop: how far the passage has got when it has
// come up, and which it is.
vec2 risen(vec2 at,vec2 off) {
 vec2 on=(at*2.0-1.0)*Lens.xy;
 vec3 aside=(Up*off.x-Right*off.y)*Lens.z,o=Eye+aside;
 walk(o,normalize((Ahead+Right*on.x+Up*on.y)*Lens.w-aside),400.0,false,0.0,false);
 if(Face<0.0) return vec2(0);
 vec4 kept=fetch(Tops,Things+Thing*4.0+3.0,TOP_ROWS); float part=floor(kept.w);
 return part<1.0?vec2(0):vec2(part/100.0,floor(kept.z));
}
// Whether what the last ray met is part of a mushroom.
bool fungal(float stuff) { return stuff==CAP||stuff==GILL||stuff==STEM||stuff==BRACKET||stuff==WART; }
// That, how far what is here nods in the wind, and when it takes its place as the ground turns to that
// of this stop, in 0..1: each leaf by itself, and what is wide in patches. A mushroom goes whole, and
// makes room for itself when it has grown: its moment is its own at every stop, kept below zero where
// others keep how far they nod.
void main() {
 vec2 new_=risen(At,vec2(0)); float bends=0.0,turns=0.5;
 if(new_.x>0.0) {
  bends=-max(fract(fetch(Tops,Things+Thing*4.0+3.0,TOP_ROWS).w),0.01);
  // The ground turns before that comes up, if it is ever seen.
  if(Layer>0.5) { Without=true; risen(At,vec2(0)); Without=false; }
 }
 if(Face>=0.0) {
  float stuff=fetch(Faces,Face*4.0+3.0,FACE_ROWS).w; vec2 on=(At*2.0-1.0)*Lens.xy;
  vec3 p=Eye+normalize(Ahead+Right*on.x+Up*on.y)*T;
  turns=hash(vec2(Thing*0.37,fract(stuff)*91.0));
  stuff=floor(stuff);
  if(stuff==SOIL||stuff==BARK||stuff==ROCK||stuff==SNOW||stuff==WATER) turns=smoothstep(0.3,0.7,fractal3(p*0.7).x);
  vec4 kept=fetch(Tops,Things+Thing*4.0+3.0,TOP_ROWS);
  // The snow on one goes with it.
  if(fungal(stuff)||(stuff==SNOW&&(kept.w>=1.0||kept.z<0.0))) {
   turns=fract(kept.w);
   if(new_.x==0.0) bends=-max(turns,0.01);
  } else if(new_.x==0.0&&(stuff==GREEN||stuff==PETAL)) bends=clamp(dot(fetch(Tops,Things+Thing*4.0+1.0,TOP_ROWS),vec4(p,1))/STEPS*1.8,0.0,1.0);
 }
 // One of the stop before, and all that the lens spread it over.
 // How far that is, only the picture before would know: looked for close by, and as far as most are spread.
 float was=texture2D(Before,At).g;
 for(int k=0;k<16;k++) if(was>=0.0) {
  float turn=float(k)*0.7853982,wide=k<8?1.5:5.0*Size.y/1080.0;
  was=texture2D(Before,(floor(At*Size+vec2(cos(turn),sin(turn))*wide)+0.5)/Size).g;
 }
 // Where a new one that turns by itself stands before it, that goes first.
 if(was<0.0&&(Layer>0.5||new_.x==0.0)) turns=-was;
 // All round what the lens and the pixel spread it over, too. The two go a quarter turn apart, or they
 // would undo each other past where it is sharp.
 float when=new_.x;
 for(int k=0;k<8;k++) if(when==0.0) {
  float turn=float(k)*0.7853982; vec2 off=vec2(cos(turn),sin(turn))*1.2;
  when=risen(At+off/Size,off).x;
 }
 gl_FragColor=vec4(when,bends,turns,new_.y);
}
