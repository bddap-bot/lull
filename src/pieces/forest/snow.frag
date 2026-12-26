uniform sampler2D Relief;
uniform sampler2D Shadow;
varying vec3 world;
varying vec3 up;
// How rippled, how pocked, how much sky and moon a neighbour leaves, how much bare stone.
varying vec4 kind;
// Along and beside the hare's trail, and the way it leads.
varying vec4 path;
varying vec2 moonward;
float hash(vec2 p){return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453);}
// Slope and depth of one paw print, its size given as the inverse of its half length and width.
vec3 paw(vec2 at,vec2 size){
 vec2 q=at*size;
 float dent=exp(-dot(q,q));
 return vec3(q*size*dent*0.06,dent);
}
void main(){
 vec3 toEye=EYE-world;
 float far=length(toEye);
 toEye/=far;
 vec3 face=normalize(up);
 vec2 across=vec2(-WIND.y,WIND.x);
 vec2 p=vec2(dot(world.xz,WIND),dot(world.xz,across));
 // Two sizes of the same relief, turned against each other so that neither repeats visibly.
 // Mipmaps smear what is seen edge on, and the camera drifts too slowly for a sharper one to
 // shimmer.
 float sharp=-0.7-1.4*(1.0-smoothstep(0.05,0.4,dot(face,toEye)));
 vec4 fine=texture2D(Relief,p/TILE,sharp)*2.0-1.0;
 vec2 q=vec2(0.966*p.x+0.259*p.y,0.966*p.y-0.259*p.x);
 vec4 broad=texture2D(Relief,q/(TILE*3.7)+0.37,sharp)*2.0-1.0;
 vec2 slope=(fine.xy+broad.xy*0.6)*kind.x*mix(0.55,1.0,smoothstep(0.6,0.95,face.y))+(fine.zw+broad.zw*0.45)*kind.y;
 slope=WIND*slope.x+across*slope.y;
 // Laid on from above, relief smears down steep sides, which take theirs from the side.
 bool sideways=abs(face.x)>abs(face.z);
 vec4 rough=texture2D(Relief,(sideways?world.zy:world.xy)/(TILE*0.8))*2.0-1.0;
 vec2 side=(rough.xy+rough.zw)*0.6*(kind.x+kind.y);
 vec3 dent=mix(sideways?vec3(0.0,side.yx):vec3(side,0.0),vec3(slope.x,0.0,slope.y),smoothstep(0.45,0.8,face.y));
 float trodden=0.0;
 float fresh=length(path.zw);
 if(abs(path.y)<0.4&&fresh>0.01){
  float stride=1.15;
  float leap=floor(path.x/stride);
  vec2 at=vec2(path.x-leap*stride-0.5,path.y+0.07*sin(leap*2.3));
  float skew=0.05*sin(leap*4.1);
  vec3 prints=paw(at-vec2(0.24+skew,0.085),vec2(11.0,24.0))+paw(at-vec2(0.24-skew,-0.085),vec2(11.0,24.0))
   +paw(at-vec2(-0.02,0.022),vec2(20.0,28.0))+paw(at-vec2(-0.20,-0.022),vec2(20.0,28.0));
  prints*=fresh;
  vec2 onward=path.zw/fresh;
  dent.xz+=onward*prints.x+vec2(-onward.y,onward.x)*prints.y;
  trodden=min(prints.z,1.0);
 }

 float gap=texture2D(Shadow,moonward,0.5).r;
 float soft=texture2D(Shadow,moonward,3.0).r;
 float moon=mix(gap,soft,0.45)*kind.z;
 // Skylight is so even that shade would lose its relief.
 dent*=1.0+1.5*(1.0-moon);
 vec3 n=normalize(face-dent);
 float facing=max(dot(n,MOON),0.0);
 // Snow passes light on, so slopes turned from the moon darken slowly and bluely.
 float sheen=pow(max(dot(n,normalize(MOON+toEye)),0.0),10.0);
 float open=(0.68+0.32*soft)*(0.66+0.34*kind.z)*(0.36+0.72*(0.5+0.5*dot(n,MOON)));
 vec3 sky=vec3(0.155,0.270,0.418)*open;
 vec3 snow=sky+moon*(vec3(0.41,0.41,0.37)*facing+vec3(0.06,0.065,0.065)*(0.6+kind.x)*sheen);
 snow*=1.0-0.22*trodden;
 snow+=vec3(0.0,0.022,0.034)*moon*(1.0-facing);

 // Needles and bits of twig shed by the boughs, half sunk.
 vec2 place=world.xz*11.0;
 float shed=hash(floor(place)+31.0);
 vec2 along=vec2(cos(shed*311.0),sin(shed*311.0));
 vec2 off=fract(place)-0.5;
 float twig=(1.0-smoothstep(0.02,0.065,abs(dot(off,vec2(-along.y,along.x))+0.12*off.x*off.x)))*(1.0-smoothstep(0.30,0.42,abs(dot(off,along))));
 snow=mix(snow,vec3(0.075,0.098,0.125),0.6*twig*step(0.8,shed)*smoothstep(0.35,0.8,kind.y)*(1.0-smoothstep(10.0,20.0,far)));

 // A few crystals at a time catch the moon.
 vec2 cell=floor(world.xz*85.0);
 float pick=hash(cell);
 vec2 spot=fract(world.xz*85.0)-0.5;
 float tilt=0.5+0.5*sin(hash(cell+7.0)*60.0+dot(toEye.xz,vec2(190.0,240.0)));
 float glint=step(0.994,pick)*pow(tilt,14.0)*max(0.0,1.0-dot(spot,spot)*4.5);
 snow+=vec3(0.42,0.46,0.48)*glint*moon*(1.0-smoothstep(6.0,26.0,far));

 float grit=rough.z+rough.w;
 vec3 stone=(vec3(0.110,0.150,0.200)*open+vec3(0.150,0.155,0.155)*moon*(0.25*sheen+facing))*(1.0+0.8*grit);
 float dusted=smoothstep(0.10,0.45,texture2D(Relief,vec2(world.x-world.z,world.y*0.6)/(TILE*2.6)).b*2.0-1.0+0.25*grit);
 vec3 col=mix(snow,stone,smoothstep(0.42,0.58,kind.w*(1.0-0.5*dusted)+0.9*grit*kind.w*(1.0-kind.w)));
 float fog=1.0-exp(-pow(abs(world.z-12.0)/64.0,2.0));
 gl_FragColor=vec4(mix(col,vec3(0.078,0.125,0.19),fog),1.0);
}
