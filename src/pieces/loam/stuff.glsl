// What a ray has met.
struct Met {
 vec3 at,normal,flat_;
 vec3 color;   // Of light thrown back,
 vec3 through; // and of light let through.
 float gloss,rough; // A clear coat over it.
};

vec3 bump(vec3 n,vec3 g,float by) { g-=n*dot(g,n); return normalize(n-g*by); }
vec3 slope(vec3 p,float size) {
 float e=0.08;
 float h=fractal3(p*size).x;
 return vec3(fractal3((p+vec3(e/size,0,0))*size).x,fractal3((p+vec3(0,e/size,0))*size).x,fractal3((p+vec3(0,0,e/size))*size).x)/e-h/e;
}

// Where on a trunk bark is, round and along it.
vec3 wound(vec2 on,float thick) {
 float a=on.x*6.28319; vec3 q=vec3(vec2(cos(a),sin(a))*thick*2.9,on.y*64.0);
 return vec3(q.xy+0.5*(noise3(q*vec3(0.9,0.9,0.5)+11.0)-0.5),q.z);
}
// Its fibers, frayed and split.
float fibers(vec3 q) { return fractal3(q*vec3(11.0,11.0,2.8)+7.0).x; }
// How high bark stands, round and along its trunk: long plates that part and join again, cracked across.
float plates(vec2 on,float thick) {
 vec3 q=wound(on,thick);
 float rift=abs(2.0*noise3(q*vec3(1.6,1.6,0.42)).x-1.0),side=abs(2.0*noise3(q*vec3(2.9,2.9,0.8)+5.0).y-1.0);
 float across=abs(2.0*noise3(q*vec3(1.3,1.3,2.4)+23.0).x-1.0);
 vec2 fine=fractal3(q*vec3(5.0,5.0,2.6)+3.0);
 return smoothstep(0.02,0.42,rift)*(0.62+0.38*smoothstep(0.0,0.30,side))*(0.84+0.16*smoothstep(0.0,0.16,across))+0.42*(fine.x-0.5)+0.30*(fibers(q)-0.5);
}

// How a blade stands up between its veins, which run from its rib in so many rows, leaning on.
float quilt(vec2 on,float rows,float lean,float own) {
 float mid=abs(on.x-0.5)*2.0; vec2 q=noise3(vec3(on*vec2(7,9),own*23.0))-0.5;
 float off=abs(fract(0.35*q.x+on.y*rows-lean*mid)-0.5)*2.0;
 return 0.8*(1.0-off*off*off)*smoothstep(0.0,0.2,mid)+1.2*q.y-0.5*(1.0-smoothstep(0.0,0.10,mid));
}
// The rind of a stick, round and along it: cracked lengthwise, and off in places. Then how far off it is.
vec2 rind(vec2 on,float own) {
 float a=on.x*6.28319; vec3 q=vec3(cos(a)*1.3,sin(a)*1.3,on.y*30.0)+own*vec3(19,7,31);
 float rift=abs(2.0*noise3(q*vec3(1.9,1.9,0.55)).x-1.0),off=smoothstep(0.55,0.58,fractal3(q*vec3(0.9,0.9,0.30)+5.0).x-0.06+0.12*fract(own*5.7));
 vec2 fine=fractal3(q*vec3(4.0,4.0,2.2));
 return vec2(mix(0.55*smoothstep(0.0,0.30,rift)+0.9*(fine.x-0.5),-0.55+0.35*noise3(q*vec3(9.0,9.0,0.7)).x,off),off);
}

vec3 quilted(vec2 on,float rows,float lean,float own,float wide,vec3 round_,vec3 along) {
 float h=quilt(on,rows,lean,own);
 return wide*((quilt(on+vec2(0.006,0),rows,lean,own)-h)/0.006*round_+(quilt(on+vec2(0,0.006),rows,lean,own)-h)/0.006*along);
}
// Nothing small stands steeper than this.
vec3 eased(vec3 way) { return way/(1.0+1.1*length(way)); }

Met met(vec3 o,vec3 d) {
 Met m; m.at=o+d*T;
 vec4 a=fetch(Faces,Face*4.0,FACE_ROWS),b=fetch(Faces,Face*4.0+1.0,FACE_ROWS);
 vec4 c=fetch(Faces,Face*4.0+2.0,FACE_ROWS),e=fetch(Faces,Face*4.0+3.0,FACE_ROWS);
 float w=1.0-Bary.x-Bary.y;
 vec2 on=two(e.x)*w+two(e.y)*Bary.x+two(e.z)*Bary.y;
 vec3 n=turned(a.w)*w+turned(b.w)*Bary.x+turned(c.w)*Bary.y;
 vec3 f=cross(b.xyz,c.xyz);
 float i=Things+Thing*4.0;
 vec3 x=fetch(Tops,i,TOP_ROWS).xyz,y=fetch(Tops,i+1.0,TOP_ROWS).xyz,z=fetch(Tops,i+2.0,TOP_ROWS).xyz;
 vec4 kept=fetch(Tops,i+3.0,TOP_ROWS); vec3 seed=vec3(kept.yz,fract(kept.w));
 vec4 lay=fetch(Nodes,kept.x-1.0,NODE_ROWS); // Where the shape begins, and its measure.
 vec3 local=lay.xyz+(a.xyz+b.xyz*Bary.x+c.xyz*Bary.y)*lay.w;
 if(e.w<3.0||floor(e.w)==9.0||e.w>=16.0) {
  seed.xz+=vec2(0.37,0.71)*fract(e.w)*2.5; seed.z=fract(seed.z);
  seed.x=floor(e.w)==9.0?min(seed.x,1.0):fract(seed.x); // A green blade is no older than straw.
 }
 n=normalize(n.x*x+n.y*y+n.z*z); f=normalize(f.x*x+f.y*y+f.z*z);
 if(dot(f,n)<0.0) f=-f;
 bool behind=dot(f,d)>0.0;
 if(behind) { f=-f; n=-n; }
 if(dot(n,d)>-0.02) n=normalize(n-d*(dot(n,d)+0.02));
 float s=floor(e.w);
 vec3 p=m.at;
 float wet=Weather.z;
 vec3 even=n; m.through=vec3(0); m.gloss=0.0; m.rough=0.5; m.color=vec3(0.2);
 // How its two measures grow over the face, to tell the slope of what is told by them.
 vec3 round_=vec3(0),along=vec3(0); float wide=1.0;
 if((s>0.5&&s<1.5)||(s>2.5&&s<4.5)||(s>8.5&&s<9.5)||s>15.5) {
  vec2 to=two(e.x),by=two(e.y)-to,cy=two(e.z)-to;
  vec3 k=cross(b.xyz,c.xyz),g=cross(c.xyz,k),q=cross(k,b.xyz); float area=dot(k,k)*lay.w;
  round_=(by.x*g+cy.x*q)/area; along=(by.y*g+cy.y*q)/area;
  // On a narrow one nothing finer than its rib is seen.
  wide=(1.0-smoothstep(4.0,8.0,length(round_)))*(1.0-smoothstep(12.0,24.0,T));
  // Those three are for the shape's own fine measure.
  round_=(round_.x*x+round_.y*y+round_.z*z)*lay.w; along=(along.x*x+along.y*y+along.z*z)*lay.w;
 }
 if(s<0.5) { // Soil: crumbs, and what has rotted into it.
  vec2 g=fractal3(p*1.7),h=fractal3(p*9.0+4.0);
  vec2 bits=cells(p.xz*7.0);
  m.color=mix(vec3(0.060,0.040,0.026),vec3(0.125,0.085,0.052),g.x);
  m.color=mix(m.color,vec3(0.17,0.115,0.065),smoothstep(0.55,0.75,h.y)*0.7);
  m.color*=0.6+0.8*bits.y;
  float moss=smoothstep(0.55,0.68,fractal3(p*0.6+20.0).x+0.1*Moss)*step(0.6,n.y)*smoothstep(0.35,0.6,h.y);
  m.color=mix(m.color,vec3(0.055,0.085,0.018)*(0.6+h.x),moss*0.7);
  n=bump(n,slope(p,5.0),0.10*1.6);
  m.gloss=0.35*wet; m.rough=0.45;
  // The bed is gravel, with silt and rotted bits between.
  float bed=1.0-smoothstep(-0.10,0.10,p.y-wetline(p));
  if(bed>0.0) {
   vec2 w=p.xz+0.05*(noise3(p*5.0)-0.5),big=cells(w*3.1),small=cells(w*8.7+5.0);
   float tall=max(1.0-big.x*1.9,0.0),low_=max(1.0-small.x*1.7,0.0);
   bool on_big=tall>0.25&&big.y>0.45; float k=on_big?big.y:small.y;
   vec3 stone=mix(vec3(0.045,0.040,0.036),vec3(0.170,0.155,0.130),fract(k*13.7)); stone=mix(stone,vec3(0.110,0.080,0.058),step(0.80,fract(k*29.3)));
   stone*=(0.45+0.75*smoothstep(0.0,0.5,on_big?tall:low_))*(0.7+0.6*noise3(p*21.0).x);
   m.color=mix(m.color,mix(stone,vec3(0.055,0.042,0.030),0.75*smoothstep(0.45,0.65,g.y)),bed);
  }
 } else if(s<1.5) { // A fallen leaf: seed.x its color, y how rotten, z a number of its own.
  // In a heap each has come down and rotted at a time of its own.
  float own=fract(e.w)*2.5,old=clamp(seed.y+(own>0.0?0.45*(fract(own*7.7)-0.5)*smoothstep(0.0,0.2,seed.y+0.1):0.0),0.0,1.0); Blade b=blade(on,seed.z);
  vec3 fresh=just_fallen(seed.x,b.blot.x);
  float sort_=fract(seed.x*7.3);
  vec3 dead=sort_<0.40?vec3(0.200,0.118,0.064):sort_<0.70?vec3(0.330,0.225,0.135):sort_<0.85?vec3(0.110,0.066,0.040):vec3(0.265,0.220,0.172);
  vec3 rotten=mix(vec3(0.060,0.040,0.027),vec3(0.205,0.145,0.098),b.blot.y*0.6+0.4*fract(seed.x*3.1))*(0.5+0.9*fract(seed.x*5.1));
  float bad=smoothstep(0.0,1.0,old*1.5+b.blot.x*0.8-0.55);
  m.color=mix(fresh,dead,smoothstep(0.05,0.45,bad));
  m.color=mix(m.color,rotten,smoothstep(0.55,1.0,bad));
  m.color*=(0.87+0.26*b.speck.x)*(0.72+0.56*fract(seed.z*9.1));
  // Its margin went first, and mold has spotted it.
  m.color*=1.0-0.35*smoothstep(0.55,1.0,abs(on.x-0.5)*2.0+0.5*(b.blot.y-0.5));
  vec2 mold=cells(on*vec2(5,8)+seed.z*37.0); m.color*=1.0-0.6*step(mold.y,0.22)*(1.0-smoothstep(0.05,0.22,mold.x+0.15*(b.speck.x-0.5)));
  // Rain has splashed soil over what lies low.
  float mud=smoothstep(0.52,0.72,fractal3(p*2.3+40.0).x+0.14*old+0.10*(b.speck.y-0.5)); m.color=mix(m.color,vec3(0.075,0.050,0.032)*(0.6+0.8*b.speck.x),0.75*mud);
  m.color=mix(m.color,m.color*0.35,smoothstep(0.72,0.95,b.speck.y)*0.45);
  // Between the veins a net of finer ones, and pinpricks where it is going.
  vec2 net=on*vec2(34,46)+seed.z*13.0; vec2 mesh=cells(net+0.7*(b.speck-0.5)),prick=cells(on*vec2(17,29)+seed.z*91.0);
  m.color*=0.80+0.45*smoothstep(0.15,0.60,mesh.x);
  m.color*=1.0-0.75*step(prick.y,0.10+0.20*old)*(1.0-smoothstep(0.10,0.24,prick.x));
  veined(b,behind,mix(0.65,0.12,smoothstep(0.1,0.8,old)),m.color,m.through);
  n=bump(n,eased(quilted(on,11.0,3.2,seed.z,wide*(1.0-0.6*old),round_,along)*0.006),behind?-1.0:1.0);
  float soaked=wet*smoothstep(0.40,0.62,fractal3(p*1.1+60.0).x+0.25*old); m.color*=1.0-0.35*soaked;
  m.gloss=mix(0.5,0.20,old)+0.7*soaked; m.rough=mix(0.44,0.18,soaked);
 } else if(s<2.5) { // Moss: on.y is the way up a sprig.
  float tip=on.y; vec2 place=fractal3(p*0.9+3.0),near=noise3(p*6.0);
  m.color=mix(vec3(0.024,0.028,0.009),mix(vec3(0.060,0.088,0.018),vec3(0.150,0.158,0.040),smoothstep(0.30,0.72,place.x+0.25*(near.x-0.5))),tip*tip);
  // Here and there it has dried or died.
  m.color=mix(m.color,vec3(0.135,0.098,0.042)*(0.4+0.8*tip),0.8*smoothstep(0.56,0.74,place.y+0.3*(near.y-0.5)));
  m.color=mix(m.color,vec3(0.16,0.12,0.05),step(0.86,fract(seed.z*13.7+on.x*3.0))*0.6);
  m.color*=0.75+0.5*Moss;
  m.through=m.color*vec3(0.9,1.0,0.5);
  m.gloss=0.35*wet; m.rough=0.35;
 } else if(s<3.5) { // Bark.
  float thick=fract(e.w)*4.0;
  float high=plates(on,thick); vec2 step_=vec2(0.02/(6.28319*thick),0.02/64.0);
  vec3 way=(plates(on+vec2(step_.x,0),thick)-high)/step_.x*round_+(plates(on+vec2(0,step_.y),thick)-high)/step_.y*along;
  vec2 h=fractal3(local*vec3(9,5,9)),l=fractal3(local*23.0);
  float top=smoothstep(0.10,0.80,high);
  m.color=mix(vec3(0.036,0.027,0.020),mix(vec3(0.105,0.080,0.058),vec3(0.180,0.150,0.118),h.x),top)*(0.55+0.9*l.x);
  float lichen=smoothstep(0.57,0.64,fractal3(local*3.1+31.0).y+0.12*(h.y-0.5)+0.35*(noise3(local*0.6).x-0.62));
  m.color=mix(m.color,vec3(0.21,0.24,0.18)*(0.6+0.6*h.y),lichen*0.4*smoothstep(0.35,0.75,high));
  float green=smoothstep(0.50,0.70,fractal3(p*0.7).x+0.22*n.y+0.12*Moss-0.012*max(p.y,0.0)*4.0);
  m.color=mix(m.color,vec3(0.044,0.062,0.017)*(0.2+0.8*h.x+0.8*l.y),green*0.75*smoothstep(0.38,0.56,l.x+0.15*green));
  m.color*=0.50+0.72*smoothstep(0.30,0.62,fibers(wound(on,thick)));
  n=bump(n,way,0.16);
  m.gloss=0.10*wet; m.rough=0.6;
 } else if(s<4.5) { // Sticks, in their rind and out of it.
  vec2 g=fractal3(vec3(on.x*6.0,on.y*3.0,seed.z*9.0)),h=fractal3(p*14.0),r=rind(on,seed.z);
  float broken=max(1.0-smoothstep(0.006,0.010,on.y),smoothstep(0.990,0.994,on.y)),bare=max(r.y,broken);
  float turn=on.x*6.28319,streak=noise3(vec3(cos(turn)*9.0,sin(turn)*9.0,on.y*14.0+seed.z*40.0)).x;
  vec3 skin=mix(vec3(0.050,0.036,0.027),vec3(0.165,0.128,0.094),seed.x*seed.x)*(0.45+0.7*g.x+0.5*h.y)*(0.45+0.85*smoothstep(-0.2,0.5,r.x));
  // Pores lie across it.
  vec2 pore=cells(vec2(on.x*5.0,on.y*120.0)); skin=mix(skin,skin*1.9+0.02,step(pore.y,0.45)*(1.0-smoothstep(0.10,0.20,pore.x)));
  m.color=mix(skin,mix(vec3(0.15,0.105,0.068),vec3(0.30,0.225,0.145),seed.z)*(0.45+0.85*streak),bare);
  float crust=smoothstep(0.58,0.61,fractal3(local*7.0+seed.z*40.0).x+0.10*(h.x-0.5))*(1.0-bare);
  m.color=mix(m.color,vec3(0.205,0.205,0.155)*(0.55+0.8*h.y),crust*0.55);
  vec3 way=(rind(on+vec2(0.01,0),seed.z).x-r.x)/0.01*round_+(rind(on+vec2(0,0.0006),seed.z).x-r.x)/0.0006*along;
  n=bump(n,eased(way*0.010),1.0);
  m.gloss=(0.12+0.35*wet)*(0.5+h.x); m.rough=mix(0.55,0.35,wet);
 } else if(s<5.5) { // Rock.
  vec2 g=fractal3(local*0.8+seed.z*9.0),h=fractal3(local*5.0),k=noise3(local*40.0);
  m.color=mix(vec3(0.052,0.046,0.040),vec3(0.200,0.178,0.148),smoothstep(0.25,0.75,g.x))*(0.35+0.8*h.x+0.5*k.x);
  // Laid down in layers once, and cracked since.
  vec3 tilt=vec3(0.4,2.6,0.7)+seed.z; float bed=noise3(vec3(dot(local,tilt)*4.0,g*2.0)).x,crack=1.0-smoothstep(0.0,0.05,abs(fractal3(local*1.7+seed.z*5.0+0.2*h.x).x-0.5));
  m.color*=(0.70+0.6*bed)*(1.0-0.6*crack);
  m.color=mix(m.color,vec3(0.13,0.085,0.055),smoothstep(0.55,0.75,g.y)*0.5);
  float lichen=smoothstep(0.60,0.65,fractal3(local*3.7+13.0).y+0.10*(h.y-0.5))*step(0.0,n.y);
  m.color=mix(m.color,vec3(0.31,0.30,0.235)*(0.5+0.8*h.y),lichen*(0.35+0.5*seed.x));
  float green=smoothstep(0.40,0.66,fractal3(p*1.3+5.0).x+0.30*(n.y-0.5)+0.15*(h.y-0.5)+0.08*Moss);
  vec2 speck=noise3(local*95.0);
  m.color*=0.72+0.56*speck.x; m.color=mix(m.color,vec3(0.26,0.25,0.23),smoothstep(0.80,0.90,speck.y)*0.5);
  m.color=mix(m.color,vec3(0.042,0.058,0.016)*(0.2+0.7*h.y+0.8*k.y),green*0.60*smoothstep(0.44,0.58,k.x+0.25*green+0.3*(h.x-0.5)));
  float low=1.0-smoothstep(0.15,0.5,p.y-seed.y); // seed.y is where the water stands.
  m.color*=mix(1.0,0.45,low);
  n=bump(n,slope(local,3.0),0.18); n=bump(n,slope(local,13.0),0.15); n=bump(n,slope(local,41.0),0.05);
  m.gloss=(0.2*wet+0.40*low)*(0.4+1.2*h.x); m.rough=mix(0.5,0.28,low);
 } else if(s<6.5) { // The skin of a mushroom.
  vec2 h=fractal3(local*7.0);
  vec4 tint=kind(seed.x);
  float edge=on.y; // 0 at the top, 1 at the margin.
  m.color=tint.rgb*mix(vec3(0.78,0.74,0.70),vec3(1.20,1.35,1.15),pow(edge,1.6));
  m.color=mix(m.color,m.color*vec3(1.30,1.42,1.30),smoothstep(0.42,0.72,fractal3(local*1.6+seed.z*13.0).x)*0.6);
  // Red ones fade to ocher in patches.
  if(tint.r>6.0*tint.g) m.color=mix(m.color,vec3(0.40,0.17,0.05),0.45*smoothstep(0.48,0.76,fractal3(local*2.4+seed.z*31.0).y+0.12*edge));
  float streak=fractal3(vec3(cos(on.x*6.2832)*9.0,sin(on.x*6.2832)*9.0,edge*2.0+seed.z*20.0)).x;
  bool thin=under(seed.x).a>0.5;
  m.color*=thin?0.86+0.28*streak:0.95+0.10*streak;
  // Fibers from the middle out, and no two of one color.
  float fiber=noise3(vec3(cos(on.x*6.2832)*31.0,sin(on.x*6.2832)*31.0,edge*3.0+seed.z*20.0)).x;
  m.color*=(thin?0.80+0.40*fiber:0.94+0.12*fiber)*(0.82+0.36*fract(seed.z*7.3));
  // The dry ones of a brown crack into scales that lie closer toward the middle.
  if(!thin&&tint.a<0.3&&tint.r<0.45) {
   vec2 plate=cells(local.xz*9.0+0.9*(noise3(local*6.0)-0.5));
   m.color*=mix(1.0,0.72+0.5*smoothstep(0.15,0.45,plate.x),0.8-0.8*smoothstep(0.20,0.75,edge));
  }
  // Close to, a skin is like fine leather.
  vec2 pore=noise3(local*47.0+seed.z*5.0); m.color*=0.90+0.20*pore.x;
  // Thin caps show their gills through the skin.
  if(thin) m.color*=1.0-0.45*smoothstep(0.35,0.9,edge)*smoothstep(-0.2,0.6,sin(on.x*176.0))-0.25*(1.0-smoothstep(0.0,0.35,edge));
  m.color=mix(m.color,m.color*vec3(0.55,0.45,0.38),smoothstep(0.55,0.78,h.y)*0.45);
  m.color=mix(m.color,vec3(0.07,0.048,0.03),smoothstep(0.58,0.74,fractal3(local*9.0+seed.z*50.0).x)*0.40);
  m.through=m.color*0.55*vec3(1.15,0.85,0.55)*smoothstep(0.1,0.9,edge);
  // Crumbs of what they pushed up through cling to the top.
  vec2 crumb=cells(local.xz*11.0+seed.z*17.0+1.1*(noise3(local*17.0+seed.z*3.0)-0.5));
  float dirt=step(crumb.y,0.34*(1.0-0.8*edge))*(1.0-smoothstep(0.0,0.07,crumb.x-0.03-0.10*fract(crumb.y*173.0)+0.22*(pore.y-0.5)));
  m.color=mix(m.color,mix(vec3(0.045,0.030,0.020),vec3(0.15,0.095,0.050),fract(crumb.y*41.0)),dirt); m.through*=1.0-dirt;
  n=bump(n,slope(local,5.0),0.13); n=bump(n,slope(local,17.0),0.07);
  // Slugs have rasped it down to the flesh, and soil has splashed and smeared it.
  vec2 gnaw=fractal3(local*6.1+seed.z*71.0);
  float eaten=(thin?0.0:1.0)*smoothstep(0.685,0.705,gnaw.x+0.10*(pore.x-0.5)+0.05*edge);
  m.color=mix(m.color,mix(vec3(0.40,0.32,0.22),vec3(0.22,0.145,0.085),smoothstep(0.35,0.7,gnaw.y))*(0.75+0.5*pore.y),eaten);
  m.color*=1.0-0.45*(thin?0.0:1.0)*smoothstep(0.655,0.685,gnaw.x+0.10*(pore.x-0.5)+0.05*edge)*(1.0-eaten);
  float soil=smoothstep(0.54,0.70,fractal3(local*3.1+seed.z*23.0).y+0.13*edge+0.12*(h.y-0.5));
  m.color=mix(m.color,vec3(0.085,0.058,0.036)*(0.6+0.8*h.x),soil*0.62); dirt=max(dirt,max(eaten,soil));
  n=bump(n,slope(local,4.3),0.10*eaten);
  m.gloss=(0.6*tint.a+0.18*wet)*(0.55+0.9*h.x)*(1.0-dirt); m.rough=mix(0.44,0.20,min(1.0,tint.a+0.4*wet));
 } else if(s<7.5) { // Gills.
  vec4 tint=under(seed.x);
  m.color=tint.rgb*(0.85+0.3*fract(on.x*37.0+seed.z));
  m.through=m.color*0.6*vec3(1.1,0.85,0.6);
 } else if(s<8.5) { // Stems.
  vec2 h=fractal3(vec3(on.x*22.0,on.y*3.0,seed.z*30.0)),k=fractal3(local*9.0);
  vec4 tint=stalk(seed.x);
  m.color=tint.rgb*(0.55+0.8*h.x);
  m.color=mix(m.color,vec3(0.10,0.066,0.04),(1.0-smoothstep(0.02,0.35,on.y))*smoothstep(0.35,0.6,k.x));
  m.through=m.color*0.30*vec3(1.1,0.85,0.6);
  n=bump(n,slope(vec3(on.x*4.0,on.y,seed.z),5.0),0.06);
  m.gloss=0.2*wet+0.1; m.rough=0.35;
 } else if(s<9.5||s>15.5) { // Living leaves and blades, and the hearts of sorrel, last: seed.x how yellow.
  bool heart=s>15.5;
  float mid=abs(on.x-0.5)*2.0,rows=heart?0.0:9.0;
  vec2 h=fractal3(vec3(on*vec2(5,8),seed.z*23.0)),k=noise3(vec3(on*vec2(11,15),seed.z*11.0));
  float off=abs(fract(on.y*rows-mid*2.4+0.35*(noise3(vec3(on*vec2(7,9),seed.z*23.0)).x-0.5))-0.5)*2.0;
  float vein=heart?0.5*smoothstep(0.80,0.97,abs(fract(on.x*9.0)-0.5)*2.0)*(1.0-on.y):smoothstep(0.84,0.97,off)*(1.0-0.45*mid),rib=1.0-smoothstep(0.0,heart?0.03:0.07,mid);
  m.color=mix(vec3(0.062,0.098,0.028),vec3(0.136,0.174,0.054),h.x*0.7+0.3*seed.z)*(1.12+0.35*wide*(k.x-0.5));
  // Those that come up last are paler, and edges redden.
  m.color=mix(m.color,vec3(0.145,0.175,0.058),0.5*smoothstep(0.6,0.9,fract(seed.z*3.7)));
  m.color=mix(m.color,vec3(0.120,0.060,0.035),0.45*smoothstep(0.80,1.0,mid)*smoothstep(0.45,0.70,h.y));
  m.color=mix(m.color,vec3(0.195,0.140,0.068),smoothstep(0.2,0.8,seed.x+0.4*(h.y-0.5)));
  m.color=mix(m.color,vec3(0.125,0.075,0.040),smoothstep(0.45,0.95,seed.x+0.5*(h.x-0.5)));
  m.color*=1.0+0.45*vein*wide+0.6*rib;
  m.through=0.75*m.color*mix(vec3(1.30,1.15,0.45),vec3(1.05,0.92,0.62),smoothstep(0.2,0.7,seed.x))*(heart?0.85:0.70)*(1.0-0.45*rib-0.30*vein);
  // Here and there something has eaten at it: a brown spot, yellow about.
  vec2 bite=cells(on*vec2(3.0,5.0)+seed.z*29.0+0.25*(h-0.5));
  float ill=wide*step(bite.y,0.09),reach=0.05+0.9*bite.y;
  m.color=mix(m.color,vec3(0.21,0.17,0.050),ill*(1.0-smoothstep(reach,reach+0.10,bite.x))*0.7);
  m.color=mix(m.color,vec3(0.070,0.042,0.024)*(0.6+0.8*k.y),ill*(1.0-smoothstep(reach-0.03,reach,bite.x)));
  if(behind) m.color=mix(m.color,vec3(dot(m.color,vec3(0.4,0.5,0.1)))*vec3(1.05,1.15,0.85),0.35)*1.15;
  n=bump(n,eased(quilted(on,rows,2.4,seed.z,wide,round_,along)*(heart?0.004:0.008)),behind?-1.0:1.0);
  m.gloss=(heart?0.16:0.34)*(0.5+h.y)*(behind?0.4:1.0)*(1.0-0.6*min(seed.x,1.0))+0.15*wet; m.rough=mix(0.46,0.26,wet);
 } else if(s<10.5) { // Snow.
  // The wind has worked it, and bits of bark and bud have come down on it.
  m.color=vec3(0.90,0.92,0.95)*(0.93+0.07*fractal3(p*2.3).x)*(0.84+0.20*fractal3(p*13.0).x)*(0.80+0.34*noise3(p*71.0).x);
  vec2 bit=cells(p.xz*2.7+0.8*(noise3(p*9.0)-0.5));
  float bark=step(bit.y,0.16)*(1.0-smoothstep(0.0,0.025,bit.x-0.015-0.35*bit.y*fract(bit.y*91.0)));
  m.color=mix(m.color,vec3(0.10,0.065,0.04),bark);
  m.through=vec3(0.0);
  n=bump(n,slope(p*vec3(1.0,1.0,1.9),0.9),0.12); n=bump(n,slope(p,5.0),0.07); n=bump(n,slope(p,17.0),0.10); n=bump(n,slope(p,49.0),0.09);
  // Here and there a flake is a mirror, and each leans its own way.
  vec3 cell=floor(p*55.0); vec2 flake=cell.xz+cell.y*vec2(37.0,17.0); float glint=step(0.95,hash(flake));
  n=normalize(n+glint*0.9*(vec3(hash(flake+3.1),0.5,hash(flake.yx+7.7))-0.5));
  m.gloss=0.22+1.6*glint; m.rough=mix(0.25,0.16,glint);
 } else if(s<11.5) { // Petals.
  float line=smoothstep(0.55,1.0,abs(fract(on.x*5.0+0.4*on.y*(on.x-0.5))*2.0-1.0)),h=fractal3(vec3(on*vec2(4,7),seed.z*19.0)).x;
  m.color=mix(vec3(0.66,0.65,0.62),seed.x<0.5?vec3(0.70,0.62,0.69):vec3(0.30,0.26,0.62),0.5)*(0.48+0.22*on.y+0.25*h);
  m.color=mix(m.color,m.color*vec3(0.76,0.70,0.80),line*(1.0-0.6*on.y));
  m.color=mix(m.color,vec3(0.36,0.42,0.16),0.6*(1.0-smoothstep(0.10,0.35,on.y)));
  if(on.y<0.02) m.color=vec3(0.70,0.62,0.10);
  m.through=m.color*0.75*(1.0-0.4*line);
 } else if(s<12.5) { // Nuts and husks.
  vec2 h=fractal3(local*8.0);
  m.color=mix(vec3(0.13,0.065,0.03),vec3(0.28,0.165,0.075),seed.x)*(0.6+0.7*h.x);
  m.gloss=0.7; m.rough=0.2;
 } else if(s<13.5) { // Brackets in zones.
  vec4 tint=kind(seed.x); vec2 h=fractal3(vec3(on*6.0,seed.z*11.0));
  float zone=on.y*7.0+0.9*(h.x-0.5)+seed.z*3.0; float band=0.5+0.5*sin(zone*6.2832);
  m.color=mix(tint.rgb*0.35,tint.rgb*1.15,band)*(0.7+0.5*h.y);
  m.color=mix(m.color,vec3(0.74,0.69,0.58),smoothstep(0.86,0.97,on.y));
  if(behind||n.y<-0.2) m.color=mix(vec3(0.24,0.175,0.11),vec3(0.46,0.40,0.31),h.x);
  n=bump(n,slope(vec3(on.x*2.0,on.y*6.0,seed.z),3.0),0.06);
  m.gloss=0.15+0.4*wet; m.rough=0.35;
 } else if(s>14.5) { // The bells of a foxglove: on.x round them, their lower lip at three quarters, on.y out to it.
  float own=seed.y+1.0; float low=1.0-smoothstep(0.10,0.27,abs(on.x-0.75));
  vec2 h=fractal3(vec3(on*vec2(5,4),seed.z*31.0));
  vec3 deep=mix(vec3(0.30,0.105,0.215),vec3(0.46,0.235,0.37),own);
  m.color=mix(deep,mix(deep,vec3(0.74,0.66,0.66),0.40),low*0.6)*(0.72+0.5*h.x)*(0.80+0.25*smoothstep(0.2,0.9,on.y));
  m.color=mix(m.color,vec3(0.52,0.55,0.34),0.5*(1.0-smoothstep(0.0,0.22,on.y)));
  if(behind) { // Within: pale, with dark spots ringed with white along the lower side.
   m.color=mix(m.color,vec3(0.70,0.60,0.62),0.10+0.42*low);
   vec2 spot=cells(on*vec2(26,9)+seed.z*13.0); float here=low*step(0.25,spot.y)*smoothstep(0.15,0.35,on.y);
   m.color=mix(m.color,vec3(0.80,0.76,0.75),here*(1.0-smoothstep(0.16,0.22,spot.x)));
   m.color=mix(m.color,vec3(0.13,0.012,0.055),here*(1.0-smoothstep(0.05,0.09,spot.x)));
  }
  m.through=m.color*0.65;
  m.gloss=0.12; m.rough=0.5;
 } else { // The rags of a veil.
  m.color=vec3(0.74,0.69,0.56)*(0.7+0.5*fractal3(local*14.0).x);
  m.through=m.color*0.3;
 }
 // Nothing out of doors is of one color, however close it is looked at.
 if(s<6.5||(s>7.5&&s<8.5)) {
  vec2 dust=noise3(p*63.0),grit=noise3(p*137.0); float much=s>5.5?0.5:1.0;
  m.color*=1.0+much*(0.55*(dust.x-0.5)+0.55*(grit.x-0.5));
  if(s<5.5) n=bump(n,(noise3(p*63.0+vec3(0.5,0,0)).x-dust.x)*vec3(1,0,0)+(noise3(p*63.0+vec3(0,0,0.5)).x-dust.x)*vec3(0,0,1),0.5);
 }
 // Snow that has only dusted things, or frost on what stands out.
 if(s<9.6||s>10.5) {
  float g=fractal3(p*3.0).x,h=fractal3(p*22.0).y;
  // It slides off a leaf, first where that is thin.
  float leaf=s>0.5&&s<1.5?0.26+0.34*smoothstep(0.3,1.0,abs(on.x-0.5)*2.0):0.0;
  bool fallen_=s>0.5&&s<1.5;
  float soft=s>2.5&&s<3.5?0.36:0.0;
  float lies=smoothstep(-0.05-soft,0.25+soft,Weather.y*1.13-0.50+0.60*((fallen_?even.y:n.y)-0.4)+(fallen_?1.1:0.25)*(g-0.5)+(fallen_?0.25:0.60)*(h-0.5)-leaf);
  lies*=smoothstep(0.0,0.30,Weather.y)*smoothstep(0.02,0.34,fallen_?even.y:n.y)*step(wetline(p),p.y);
  // It does not hold to the sides of a trunk or a stone.
  if(s>2.5&&s<3.5) lies*=smoothstep(0.16,0.74,0.65*even.y+0.35*n.y+0.3*(g-0.5));
  // Nor is a stone dusted below the snow that caps it, or that had a torn hem.
  if(s>4.5&&s<5.5) lies*=smoothstep(0.50,0.78,n.y+0.25*(h-0.5))*smoothstep(0.10,0.50,p.y-wetline(p))*(1.0-smoothstep(0.5,0.7,Weather.y));
  // Moss under deep snow is not dusted, but covered. Blades shed it, and on twigs and caps it lies in clumps.
  if(s>1.5&&s<2.5) lies*=0.35;
  if(s>8.5&&s<9.6) lies*=0.12;
  if((s>3.5&&s<4.5)||(s>5.5&&s<6.5)) lies*=smoothstep(0.46,0.54,fractal3(p*2.6+9.0).x+0.10*(h-0.5));
  // By running water it melts from what lies on the bank.
  if(s<4.6) lies*=fallen_||s<0.5?smoothstep(0.35,1.20,p.y-wetline(p)+0.9*(g-0.5)):smoothstep(0.10,0.65,p.y-wetline(p)+0.25*(g-0.5));
  // It fills what is hollow.
  n=normalize(mix(n,even+vec3(0,0.4,0),0.7*lies));
  m.color=mix(m.color,vec3(0.88,0.91,0.95),lies); m.through*=1.0-lies; m.gloss=mix(m.gloss,0.15,lies);
  // Frost is needles, thickest along the margins of leaves.
  float margin=(s>0.5&&s<1.5)||(s>8.5&&s<9.6)||s>15.5?smoothstep(0.45,1.0,abs(on.x-0.5)*2.0):0.0;
  // Finer than a pixel they are a paleness, not specks.
  float needles=0.35*fractal3(p*29.0).x+0.65*fractal3(p*7.0).x,bare=s>5.5&&s<6.5?0.45:1.0;
  float rime=Weather.w*bare*smoothstep(0.32,0.92,needles+0.18*n.y+0.30*margin-0.10)*(0.45+0.4*margin);
  m.color=mix(m.color,vec3(0.80,0.86,0.92),rime); m.through*=1.0-rime;
 }
 // Damp by the creek.
 float damp=1.0-smoothstep(0.05,0.45,p.y-wetline(p));
 if(s<4.5) { m.color*=mix(1.0,0.55,damp); m.gloss=max(m.gloss,damp*0.6); m.rough=mix(m.rough,0.34,damp); }
 if(dot(n,d)>-0.02) n=normalize(n-d*(dot(n,d)+0.02));
 m.normal=n; m.flat_=f;
 return m;
}
