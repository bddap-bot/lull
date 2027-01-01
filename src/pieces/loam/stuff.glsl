// What a ray has met.
struct Met {
 vec3 at,normal,flat_;
 vec3 color;   // Of light thrown back,
 vec3 through; // and of light let through.
 float gloss,rough; // A clear coat over it.
};

vec3 bump(vec3 n,vec3 g,float by) { g-=n*dot(g,n); return normalize(n-g*by); }
// How deep a bird has trodden the snow, that walked up the near bank: three toes before, one behind.
float trodden(vec2 at,float which) {
 float away=-at.y,step_=floor(away/0.95),side=mod(step_,2.0)*2.0-1.0;
 float bend=0.5+0.5*which,mid=(step_+0.5)*0.95;
 float way=0.45*cos(mid*bend+which*9.0)-0.22;
 float along=-3.6-2.2*which+0.45*sin(mid*bend+which*9.0)/bend-0.22*(mid-9.0);
 vec2 ahead=normalize(vec2(way,1.0)),q=vec2(at.x-along,away-mid);
 q=vec2(dot(q,vec2(ahead.y,-ahead.x))-0.10*side,dot(q,ahead)+0.05)*(1.0+0.2*hash(vec2(step_,which)));
 float off=max(abs(q.x)-0.012,0.0)+max(-q.y-0.14,0.0)+max(q.y-0.32,0.0);
 q=vec2(abs(q.x),q.y); vec2 toe=vec2(0.5,0.866); float l=clamp(dot(q,toe),0.0,0.25);
 off=min(off,length(q-toe*l)-0.010);
 return 1.0-smoothstep(0.004,0.042,off);
}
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
 if(e.w<3.0||floor(e.w)==9.0) seed.xz=fract(seed.xz+vec2(0.37,0.71)*fract(e.w)*2.5);
 n=normalize(n.x*x+n.y*y+n.z*z); f=normalize(f.x*x+f.y*y+f.z*z);
 if(dot(f,n)<0.0) f=-f;
 bool behind=dot(f,d)>0.0;
 if(behind) { f=-f; n=-n; }
 if(dot(n,d)>-0.02) n=normalize(n-d*(dot(n,d)+0.02));
 float s=floor(e.w);
 vec3 p=m.at;
 float wet=Weather.z;
 vec3 even=n; m.through=vec3(0); m.gloss=0.0; m.rough=0.5; m.color=vec3(0.2);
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
 } else if(s<1.5) { // A fallen leaf: seed.x its color, y how rotten, z a number of its own.
  float old=seed.y; Blade b=blade(on,seed.z);
  vec3 fresh=just_fallen(seed.x,b.blot.x);
  vec3 dead=mix(vec3(0.180,0.105,0.058),vec3(0.31,0.205,0.125),fract(seed.x*7.3));
  vec3 rotten=mix(vec3(0.090,0.062,0.043),vec3(0.215,0.160,0.112),b.blot.y)*(0.7+0.6*fract(seed.x*5.1));
  float bad=smoothstep(0.0,1.0,old*1.5+b.blot.x*0.8-0.55);
  m.color=mix(fresh,dead,smoothstep(0.05,0.45,bad));
  m.color=mix(m.color,rotten,smoothstep(0.55,1.0,bad));
  m.color*=0.75+0.5*b.speck.x;
  m.color=mix(m.color,m.color*0.35,smoothstep(0.62,0.75,b.speck.y)*0.7);
  veined(b,behind,mix(0.65,0.12,smoothstep(0.1,0.8,old)),m.color,m.through);
  n=bump(n,slope(vec3(on*vec2(1.0,1.6),seed.z),9.0),0.05);
  m.gloss=mix(0.5,0.25,old)+0.4*wet; m.rough=mix(0.42,0.22,wet);
 } else if(s<2.5) { // Moss: on.y is the way up a sprig.
  float tip=on.y;
  m.color=mix(vec3(0.030,0.040,0.010),mix(vec3(0.090,0.135,0.022),vec3(0.175,0.195,0.040),seed.x),tip*tip);
  m.color=mix(m.color,vec3(0.16,0.12,0.05),step(0.86,fract(seed.z*13.7+on.x*3.0))*0.6);
  m.color*=0.75+0.5*Moss;
  m.through=m.color*vec3(0.9,1.0,0.5);
  m.gloss=0.35*wet; m.rough=0.35;
 } else if(s<3.5) { // Bark.
  // How its two measures grow over the face, to tell the slope of the plates.
  float thick=fract(e.w)*4.0; vec2 to=two(e.x),by=two(e.y)-to,cy=two(e.z)-to;
  vec3 k=cross(b.xyz,c.xyz),g=cross(c.xyz,k),q=cross(k,b.xyz); float area=dot(k,k)*lay.w;
  vec3 round_=(by.x*g+cy.x*q)/area,along=(by.y*g+cy.y*q)/area;
  round_=round_.x*x+round_.y*y+round_.z*z; along=along.x*x+along.y*y+along.z*z;
  float high=plates(on,thick); vec2 step_=vec2(0.02/(6.28319*thick),0.02/64.0);
  vec3 way=(plates(on+vec2(step_.x,0),thick)-high)/step_.x*round_+(plates(on+vec2(0,step_.y),thick)-high)/step_.y*along;
  vec2 h=fractal3(local*vec3(9,5,9)),l=fractal3(local*23.0);
  float top=smoothstep(0.10,0.80,high);
  m.color=mix(vec3(0.036,0.027,0.020),mix(vec3(0.105,0.080,0.058),vec3(0.180,0.150,0.118),h.x),top)*(0.55+0.9*l.x);
  float lichen=smoothstep(0.57,0.64,fractal3(local*3.1+31.0).y+0.12*(h.y-0.5)+0.35*(noise3(local*0.6).x-0.62));
  m.color=mix(m.color,vec3(0.21,0.24,0.18)*(0.6+0.6*h.y),lichen*0.4*smoothstep(0.35,0.75,high));
  float green=smoothstep(0.50,0.70,fractal3(p*0.7).x+0.22*n.y+0.12*Moss-0.012*max(p.y,0.0)*4.0);
  m.color=mix(m.color,vec3(0.044,0.062,0.017)*(0.2+0.8*h.x+0.8*l.y),green*0.75*smoothstep(0.38,0.56,l.x+0.15*green));
  m.color*=0.50+0.95*smoothstep(0.30,0.62,fibers(wound(on,thick)));
  n=bump(n,way,0.16);
  m.gloss=0.10*wet; m.rough=0.6;
 } else if(s<4.5) { // Bare wood and twigs.
  vec2 g=fractal3(vec3(on.x*6.0,on.y*3.0,seed.z*9.0)),h=fractal3(p*14.0);
  m.color=mix(vec3(0.060,0.043,0.031),vec3(0.155,0.118,0.084),seed.x*seed.x)*(0.45+0.7*g.x+0.5*h.y);
  m.color=mix(m.color,vec3(0.17,0.19,0.14),smoothstep(0.60,0.68,fractal3(local*7.0+seed.z*40.0).x)*0.45);
  n=bump(n,slope(p,9.0),0.08);
  m.gloss=0.2+0.3*wet; m.rough=0.4;
 } else if(s<5.5) { // Rock.
  vec2 g=fractal3(local*0.8+seed.z*9.0),h=fractal3(local*5.0),k=noise3(local*40.0);
  m.color=mix(vec3(0.060,0.057,0.052),vec3(0.150,0.140,0.122),g.x)*(0.45+0.7*h.x+0.45*k.x);
  m.color=mix(m.color,vec3(0.13,0.085,0.055),smoothstep(0.55,0.75,g.y)*0.5);
  float lichen=smoothstep(0.60,0.65,fractal3(local*3.7+13.0).y+0.10*(h.y-0.5))*step(0.0,n.y);
  m.color=mix(m.color,vec3(0.27,0.29,0.23)*(0.6+0.6*h.y),lichen*0.6*seed.x);
  float green=smoothstep(0.40,0.66,fractal3(p*1.3+5.0).x+0.30*(n.y-0.5)+0.15*(h.y-0.5)+0.08*Moss);
  vec2 speck=noise3(local*95.0);
  m.color*=0.72+0.56*speck.x; m.color=mix(m.color,vec3(0.26,0.25,0.23),smoothstep(0.80,0.90,speck.y)*0.5);
  m.color=mix(m.color,vec3(0.042,0.058,0.016)*(0.2+0.7*h.y+0.8*k.y),green*0.75*smoothstep(0.40,0.62,k.x+0.3*green));
  float low=1.0-smoothstep(0.15,0.5,p.y-seed.y); // seed.y is where the water stands.
  m.color*=mix(1.0,0.45,low);
  n=bump(n,slope(local,3.0),0.18); n=bump(n,slope(local,13.0),0.10);
  m.gloss=0.2*wet+0.75*low; m.rough=mix(0.5,0.16,low);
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
  // Close to, a skin is like fine leather.
  vec2 pore=noise3(local*47.0+seed.z*5.0); m.color*=0.90+0.20*pore.x;
  // Thin caps show their gills through the skin.
  if(thin) m.color*=1.0-0.45*smoothstep(0.35,0.9,edge)*smoothstep(-0.2,0.6,sin(on.x*176.0))-0.25*(1.0-smoothstep(0.0,0.35,edge));
  m.color=mix(m.color,m.color*vec3(0.55,0.45,0.38),smoothstep(0.55,0.78,h.y)*0.45);
  m.color=mix(m.color,vec3(0.07,0.048,0.03),smoothstep(0.58,0.74,fractal3(local*9.0+seed.z*50.0).x)*0.40);
  m.through=m.color*0.55*vec3(1.15,0.85,0.55)*smoothstep(0.1,0.9,edge);
  // Crumbs of what they pushed up through cling to the top.
  vec2 crumb=cells(local.xz*7.0+seed.z*17.0+1.1*(noise3(local*11.0+seed.z*3.0)-0.5));
  float dirt=step(crumb.y,0.20*(1.0-edge))*(1.0-smoothstep(0.0,0.07,crumb.x-0.05-0.16*fract(crumb.y*173.0)+0.22*(pore.y-0.5)));
  m.color=mix(m.color,mix(vec3(0.045,0.030,0.020),vec3(0.15,0.095,0.050),fract(crumb.y*41.0)),dirt); m.through*=1.0-dirt;
  n=bump(n,slope(local,5.0),0.08); n=bump(n,slope(local,17.0),0.03);
  m.gloss=(0.6*tint.a+0.18*wet)*(0.55+0.9*h.x)*(1.0-dirt); m.rough=mix(0.44,0.20,min(1.0,tint.a+0.4*wet));
 } else if(s<7.5) { // Gills.
  vec4 tint=under(seed.x);
  m.color=tint.rgb*(0.85+0.3*fract(on.x*37.0+seed.z));
  m.through=m.color*0.6*vec3(1.1,0.85,0.6);
 } else if(s<8.5) { // Stems.
  vec2 h=fractal3(vec3(on.x*22.0,on.y*3.0,seed.z*30.0)),k=fractal3(local*9.0);
  vec4 tint=stalk(seed.x);
  m.color=tint.rgb*(0.72+0.5*h.x);
  m.color=mix(m.color,vec3(0.10,0.066,0.04),(1.0-smoothstep(0.02,0.35,on.y))*smoothstep(0.35,0.6,k.x));
  m.through=m.color*0.30*vec3(1.1,0.85,0.6);
  n=bump(n,slope(vec3(on.x*4.0,on.y,seed.z),5.0),0.06);
  m.gloss=0.2*wet+0.1; m.rough=0.35;
 } else if(s<9.5) { // Living leaves and blades: seed.x how yellow.
  float mid=abs(on.x-0.5)*2.0;
  float vein=smoothstep(0.75,0.95,abs(fract(on.y*9.0-mid*2.4)-0.5)*2.0),rib=1.0-smoothstep(0.0,0.09,mid);
  vec2 h=fractal3(vec3(on*vec2(5,8),seed.z*23.0));
  m.color=mix(vec3(0.072,0.112,0.030),vec3(0.150,0.195,0.055),h.x*0.6+0.4*seed.z);
  m.color=mix(m.color,vec3(0.265,0.215,0.120),smoothstep(0.2,0.8,seed.x+0.4*(h.y-0.5)));
  m.color=mix(m.color,vec3(0.18,0.115,0.062),smoothstep(0.7,1.1,seed.x+0.5*(h.x-0.5)));
  m.color*=1.0+0.35*vein+0.5*rib;
  m.through=m.color*mix(vec3(1.30,1.15,0.45),vec3(1.05,0.92,0.62),smoothstep(0.2,0.7,seed.x))*0.70;
  m.gloss=0.24; m.rough=mix(0.45,0.25,wet);
 } else if(s<10.5) { // Snow.
  // The wind has worked it, and bits of bark and bud have come down on it.
  m.color=vec3(0.90,0.92,0.95)*(0.93+0.07*fractal3(p*2.3).x);
  vec2 bit=cells(p.xz*2.7+0.8*(noise3(p*9.0)-0.5));
  float bark=step(bit.y,0.16)*(1.0-smoothstep(0.0,0.025,bit.x-0.015-0.35*bit.y*fract(bit.y*91.0)));
  m.color=mix(m.color,vec3(0.10,0.065,0.04),bark);
  m.through=vec3(0.0);
  n=bump(n,slope(p*vec3(1.0,1.0,1.9),0.9),0.10); n=bump(n,slope(p,11.0),0.07); n=bump(n,slope(p,37.0),0.05);
  if(seed.x!=0.5&&p.z>-26.0&&p.x<0.0) {
   float deep=trodden(p.xz,seed.x),e=0.012;
   vec2 dips=vec2(trodden(p.xz+vec2(e,0),seed.x),trodden(p.xz+vec2(0,e),seed.x))-deep;
   n=bump(n,vec3(-dips.x,0,-dips.y)/e,0.035); m.color*=1.0-vec3(0.42,0.36,0.27)*deep;
  }
  float glint=step(0.985,hash(floor(p.xz*60.0)+floor(p.y*60.0)));
  m.gloss=0.25+0.6*glint; m.rough=0.25;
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
  if(behind||n.y<-0.2) m.color=vec3(0.62,0.57,0.47);
  n=bump(n,slope(vec3(on.x*2.0,on.y*6.0,seed.z),3.0),0.06);
  m.gloss=0.15+0.4*wet; m.rough=0.35;
 } else if(s>14.5) { // The bells of a foxglove: on.x round them, their lower lip at three quarters, on.y out to it.
  float own=seed.y+1.0; bool white=own>0.80; float low=1.0-smoothstep(0.10,0.27,abs(on.x-0.75));
  vec2 h=fractal3(vec3(on*vec2(5,4),seed.z*31.0));
  vec3 deep=white?vec3(0.66,0.63,0.55):mix(vec3(0.35,0.080,0.225),vec3(0.50,0.165,0.36),own);
  m.color=mix(deep,mix(deep,vec3(0.74,0.66,0.66),0.40),low*0.6)*(0.72+0.5*h.x)*(0.80+0.25*smoothstep(0.2,0.9,on.y));
  m.color=mix(m.color,vec3(0.52,0.55,0.34),0.5*(1.0-smoothstep(0.0,0.22,on.y)));
  if(behind) { // Within: pale, with dark spots ringed with white along the lower side.
   m.color=mix(m.color,vec3(0.70,0.60,0.62),0.10+0.42*low);
   vec2 spot=cells(on*vec2(26,9)+seed.z*13.0); float here=low*step(0.25,spot.y)*smoothstep(0.15,0.35,on.y);
   m.color=mix(m.color,vec3(0.80,0.76,0.75),here*(1.0-smoothstep(0.16,0.22,spot.x)));
   m.color=mix(m.color,white?vec3(0.30,0.20,0.10):vec3(0.13,0.012,0.055),here*(1.0-smoothstep(0.05,0.09,spot.x)));
  }
  m.through=m.color*0.65;
  m.gloss=0.12; m.rough=0.5;
 } else { // The rags of a veil.
  m.color=vec3(0.74,0.69,0.56)*(0.7+0.5*fractal3(local*14.0).x);
  m.through=m.color*0.3;
 }
 // Snow that has only dusted things, or frost on what stands out.
 if(s<9.6||s>10.5) {
  float g=fractal3(p*3.0).x,h=fractal3(p*22.0).y;
  // It slides off a leaf, first where that is thin.
  float leaf=s>0.5&&s<1.5?0.26+0.34*smoothstep(0.3,1.0,abs(on.x-0.5)*2.0):0.0;
  float soft=s>2.5&&s<3.5?0.22:0.0,lies=smoothstep(-0.05-soft,0.25+soft,Weather.y*1.13-0.50+0.60*(n.y-0.4)+0.25*(g-0.5)+0.60*(h-0.5)-leaf);
  lies*=smoothstep(0.0,0.30,Weather.y)*smoothstep(0.02,0.34,n.y)*step(wetline(p),p.y);
  // It does not hold to the sides of a trunk or a stone.
  if(s>2.5&&s<3.5) lies*=smoothstep(0.22,0.62,0.65*even.y+0.35*n.y+0.3*(g-0.5));
  if(s>4.5&&s<5.5) lies*=smoothstep(0.50,0.78,n.y+0.25*(h-0.5));
  // By running water it melts from what lies on the bank.
  if(s>0.5&&s<4.6) lies*=smoothstep(0.10,0.65,p.y-wetline(p)+0.25*(g-0.5));
  m.color=mix(m.color,vec3(0.88,0.91,0.95),lies); m.through*=1.0-lies; m.gloss=mix(m.gloss,0.15,lies);
  // Frost is needles, thickest along the margins of leaves.
  float margin=(s>0.5&&s<1.5)||(s>8.5&&s<9.6)?smoothstep(0.45,1.0,abs(on.x-0.5)*2.0):0.0;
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
