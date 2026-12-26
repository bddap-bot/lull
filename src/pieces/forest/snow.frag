uniform sampler2D Relief;
uniform vec4 Eye;
varying vec3 world;
varying vec3 up;
// How rippled, how pocked, how much sky and moon a neighbour leaves, and the bed of the
// stream at two, bare stone at one, or snow blown against its foot at minus one.
varying vec4 kind;
// Along and beside the hare's trail, and the way it leads.
varying vec4 path;
// Slope and depth of one paw print, its size given as the inverse of its half length and width.
vec3 paw(vec2 at,vec2 size){
 vec2 q=at*size;
 float dent=exp(-dot(q,q));
 return vec3(q*size*dent*0.06,dent);
}
void main(){
 vec3 toEye=Eye.xyz-world;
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
 vec2 slope=(fine.xy+broad.xy*0.6)*kind.x*mix(0.55,1.0,smoothstep(0.6,0.95,face.y))+(fine.zw+broad.zw*0.45)*0.95*kind.y;
 slope=WIND*slope.x+across*slope.y;
 // Laid on from above, relief smears down steep sides, which take theirs from the side.
 float turn=smoothstep(0.35,0.65,abs(face.x)/(abs(face.x)+abs(face.z)+0.001));
 vec4 front=texture2D(Relief,world.xy/(TILE*0.8))*2.0-1.0;
 vec4 flank=texture2D(Relief,world.zy/(TILE*0.8))*2.0-1.0;
 vec4 rough=mix(front,flank,turn);
 vec2 ahead=(front.xy*1.3*kind.x+front.zw*kind.y)*(1.0-turn);
 vec2 aside=(flank.xy*1.3*kind.x+flank.zw*kind.y)*turn;
 vec3 dent=mix(vec3(ahead.x,ahead.y+aside.y,aside.x),vec3(slope.x,0.0,slope.y),smoothstep(0.45,0.8,face.y));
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

 vec2 shadow=shaded();
 float gap=texture2D(Shadow,shadow,0.5).r;
 float soft=texture2D(Shadow,shadow,3.0).r;
 float moon=mix(gap,soft,0.45)*kind.z;
 // Skylight is so even that shade would lose its relief.
 dent*=1.0+2.2*(1.0-moon);
 // Close to the eye the relief is seen large, and would look soft.
 dent*=2.1-1.1*smoothstep(4.0,14.0,far);
 dent*=1.0-0.75*max(-kind.w,0.0);
 // Loose snow holds no steep little faces.
 dent/=1.0+0.45*length(dent);
 vec3 n=normalize(face-dent);
 float facing=max(dot(n,MOON),0.0);
 // Snow passes light on, so slopes turned from the moon darken slowly and bluely.
 float sheen=pow(max(dot(n,normalize(MOON+toEye)),0.0),10.0);
 float open=(0.68+0.32*soft)*(0.66+0.34*kind.z)*(0.10+1.06*(0.5+0.5*dot(n,MOON)));
 vec3 sky=vec3(0.155,0.270,0.418)*open;
 vec3 snow=sky+moon*(vec3(0.41,0.41,0.37)*facing+vec3(0.06,0.065,0.065)*(0.6+kind.x)*sheen);
 // Packed crust and loose snow differ in tone even where both face the moon.
 snow*=1.0+0.12*(broad.w+0.7*fine.z)*(1.0-0.6*(1.0-moon));
 snow*=1.0-0.22*trodden;
 snow+=vec3(0.0,0.022,0.034)*moon*(1.0-facing);

 // Needles and bits of twig shed by the boughs, half sunk.
 vec2 place=world.xz*11.0;
 float shed=hash(floor(place)+31.0);
 vec2 along=vec2(cos(shed*311.0),sin(shed*311.0));
 vec2 off=fract(place)-0.5;
 float twig=(1.0-smoothstep(0.02,0.065,abs(dot(off,vec2(-along.y,along.x))+0.12*off.x*off.x)))*(1.0-smoothstep(0.30,0.42,abs(dot(off,along))));
 snow=mix(snow,vec3(0.075,0.098,0.125),0.6*twig*step(0.8,shed)*smoothstep(0.35,0.8,kind.y)*(1.0-smoothstep(7.0,13.0,far)));

 // A few crystals at a time catch the moon.
 vec2 cell=floor(world.xz*85.0);
 float pick=hash(cell);
 vec2 spot=fract(world.xz*85.0)-0.5;
 float tilt=0.5+0.5*sin(hash(cell+7.0)*60.0+dot(toEye.xz,vec2(190.0,240.0)));
 float glint=step(0.994,pick)*pow(tilt,14.0)*max(0.0,1.0-dot(spot,spot)*4.5);
 snow+=vec3(0.42,0.46,0.48)*glint*moon*step(0.6,face.y)*(1.0-smoothstep(6.0,26.0,far));

 // The stream throws wandering light up onto the snow that overhangs it.
 vec2 lap=vec2(world.x+world.z,world.y*2.2)*1.8/TILE;
 float thrown=(1.0-smoothstep(0.05,0.55,world.y-WATER))*(1.0-smoothstep(0.15,0.8,face.y))*(1.0-smoothstep(16.0,30.0,far));
 if(thrown>0.0){
  float web=texture2D(Relief,lap+vec2(turns(0.05,Eye.w),turns(0.02,Eye.w)),1.0).x-texture2D(Relief,lap.yx+vec2(turns(-0.03,Eye.w),turns(0.045,Eye.w)),1.0).z;
  snow+=vec3(0.10,0.16,0.21)*thrown*smoothstep(0.02,0.30,abs(web));
 }

 float bedded=smoothstep(0.1,0.9,kind.w-1.0);
 float grit=(rough.z+rough.w)*(1.0-0.85*bedded);
 vec3 stone=(vec3(0.125,0.187,0.255)*open+vec3(0.135,0.152,0.165)*moon*(0.25*sheen+facing))*max(1.0+0.8*grit,0.55);
 float dusted=smoothstep(0.10,0.45,texture2D(Relief,vec2(world.x-world.z,world.y*0.6)/(TILE*2.6)).b*2.0-1.0+0.25*grit);
 float bare=clamp(kind.w,0.0,1.0);
 if(world.y<WATER+0.2){
  // Cobbles on the bed, and rock darkened by the water that laps it.
  float below=1.0-smoothstep(WATER-0.08,WATER,world.y);
  float under=max(WATER-world.y,0.0);
  // Bright water lights the sides of what stands in it, above the surface and below.
  stone+=vec3(0.036,0.056,0.074)*(1.0-bedded)*(1.0-smoothstep(0.0,0.2,world.y-WATER))*(1.0-smoothstep(0.3,0.9,face.y))*(1.0+0.6*grit);
  // Too small to draw far off, and smeared where the bed is seen edge on.
  float drawn=smoothstep(0.35,0.7,dot(face,toEye))*(1.0-smoothstep(12.0,19.0,far));
  vec3 cobbles=vec3(0.55);
  if(below*bedded*drawn>0.0){
   // Rounded stones of two sizes, cut through by the bed however steep it is, and swaying as the
   // ripples bend the sight of them, more the deeper they lie.
   vec3 place=world+0.03*vec3(fine.x,rough.z,fine.z);
   place.xz+=0.018*under*sin(world.zx*vec2(7.0,9.0)+6.2831853*vec2(0.55,0.70)*Eye.w);
   float crown=0.0,tone=0.0;
   vec3 facet=vec3(0.0,1.0,0.0);
   for(int large=0;large<2;large++){
    float across=large==1?0.30:0.11;
    vec3 at=place/across+float(large)*7.3;
    for(int i=0;i<2;i++)for(int j=0;j<2;j++)for(int k=0;k<2;k++){
     vec3 cell=floor(at-0.5)+vec3(float(i),float(j),float(k));
     vec2 key=cell.xz+cell.y*vec2(37.0,17.0);
     float grade=hash(key+4.0);
     // Gaps between them, more between the large.
     if(grade<(large==1?0.45:0.2))continue;
     vec3 odd=vec3(hash(key),hash(key+9.0),hash(key+5.0))-0.5;
     vec3 d=at-cell-0.5-0.4*odd;
     // Longer one way than the others, each its own way.
     vec3 lie=normalize(odd.zxy+0.01);
     d-=0.35*lie*dot(d,lie);
     float size=0.32+0.26*grade;
     float top=(size-dot(d,d)/size)*across/0.11;
     if(top>crown){crown=top;tone=hash(key+2.0);facet=d/size;}
    }
   }
   float cobble=(0.25+0.75*smoothstep(0.0,0.16,crown))*(0.35+0.95*max(dot(facet,MOON),0.0));
   cobbles=mix(cobbles,mix(vec3(1.40,1.04,0.76),vec3(1.12,0.96,0.80),tone)*(0.82+0.3*tone*tone)*(0.42+1.1*cobble)*(1.0+0.5*fine.z),drawn);
  }
  stone*=mix(vec3(1.0),cobbles,below*bedded);
  // Steep sides would go black in the dark water.
  stone*=1.0+(0.5+0.6*bedded)*below*(1.0-smoothstep(0.5,0.9,face.y));
  // Light goes down and comes back through the water, which takes the red first.
  stone*=mix(vec3(1.0),mix(1.35,3.8,bedded)*exp(-under*mix(vec3(3.4,2.6,2.3),vec3(3.2,2.4,2.0),bedded)),below);
  float damp=1.0-smoothstep(0.02,0.15,world.y-WATER+0.04*grit);
  stone=mix(stone,stone*0.80+vec3(0.35,0.41,0.45)*moon*pow(sheen,3.0)+vec3(0.10,0.15,0.20)*pow(1.0-max(dot(n,toEye),0.0),2.0),damp*(1.0-below));
  bare=max(bare,damp*smoothstep(0.25,0.6,bare));
 }
 vec3 col=mix(snow,stone,smoothstep(0.42,0.58,bare*(1.0-0.35*dusted)+0.9*grit*bare*(1.0-bare)));
 gl_FragColor=vec4(mix(col,HAZE,haze(world.z)),1.0);
}
