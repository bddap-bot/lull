// A butterfly: wings cut out of a sheet, and a dark body.
varying vec3 At;
varying vec3 Faces;
varying vec2 On; // Out from the body and ahead, or less than nothing on the body and along it.
uniform vec2 Size;
uniform vec3 Eye;
uniform vec4 Sway;
uniform vec4 Seed;
uniform vec4 Lies;
uniform sampler2D Lit;
// How far inside three sides a spot is.
float within(vec2 p,vec2 a,vec2 b,vec2 c) {
 vec2 e=normalize(b-a),f=normalize(c-b),g=normalize(a-c);
 return min(min(dot(p-a,vec2(e.y,-e.x)),dot(p-b,vec2(f.y,-f.x))),dot(p-c,vec2(g.y,-g.x)));
}
float spot(vec2 p,vec2 at,float wide) { return 1.0-smoothstep(wide*0.7,wide*1.2,length(p-at)); }
void main() {
 float there=unkept(texture2D(Lit,gl_FragCoord.xy/Size).a),here=length(At-Eye);
 if(here>there+0.1) discard;
 vec3 n=normalize(Faces),v=normalize(At-Eye); bool under=dot(n,v)>0.0; if(under) n=-n;
 vec3 c=vec3(0.035,0.028,0.022),through=vec3(0); float cover=1.0;
 if(On.x>=0.0) {
  vec2 p=On; p.x+=0.02*sin(p.y*17.0);
  // The fore wing is a rounded corner, the hind wing nearly a disk.
  float fore=within(p,vec2(-0.12,0.16),vec2(0.98,0.80),vec2(0.80,-0.10))+0.02-0.10*smoothstep(0.80,1.0,p.x)*smoothstep(0.45,0.8,p.y);
  vec2 q=(p-vec2(0.37,-0.32))*mat2(0.90,0.43,-0.43,0.90); float round_=length(q/vec2(0.50,0.40)),hind=(1.0-round_)*0.42;
  float inside=max(fore,hind); cover=smoothstep(0.0,0.035,inside);
  if(cover<=0.0) discard;
  bool first=fore>0.0; float rim=1.0-smoothstep(0.02,0.10,first?fore:hind);
  float vein=smoothstep(0.86,0.98,abs(fract(atan(p.y+0.02,p.x+0.05)*5.2)-0.5)*2.0)*smoothstep(0.2,0.4,p.x);
  float mottle=grain(p*9.0+Seed.y*40.0).x;
  if(Seed.x<0.5) {
   // Speckled wood.
   c=vec3(0.105,0.066,0.036)*(0.7+0.6*mottle);
   float pale=spot(p,vec2(0.62,0.43),0.085)+spot(p,vec2(0.74,0.22),0.075)+spot(p,vec2(0.50,0.20),0.07)+spot(p,vec2(0.80,0.54),0.06)+spot(p,vec2(0.42,0.33),0.05);
   for(int k=0;k<4;k++) { float a=-0.35-0.42*float(k); vec2 o=vec2(0.37,-0.32)+vec2(cos(a),sin(a))*vec2(0.33,0.27); pale+=spot(p,o,0.062)*(first?0.0:1.0); }
   c=mix(c,vec3(0.50,0.38,0.17),min(pale,1.0)*0.9);
   float eye=spot(p,vec2(0.80,0.54),0.036);
   for(int k=0;k<4;k++) { float a=-0.35-0.42*float(k); vec2 o=vec2(0.37,-0.32)+vec2(cos(a),sin(a))*vec2(0.33,0.27); eye+=spot(p,o,0.034)*(first?0.0:1.0); }
   c=mix(c,vec3(0.012),min(eye,1.0));
   if(under) c=mix(c,vec3(0.24,0.17,0.09),0.55);
  } else if(Seed.x<1.5) {
   // Brimstone.
   c=(under?vec3(0.33,0.37,0.19):vec3(0.44,0.43,0.11))*(0.75+0.4*mottle);
   c=mix(c,vec3(0.55,0.22,0.04),spot(p,first?vec2(0.52,0.30):vec2(0.36,-0.34),0.035));
  } else if(Seed.x<2.5) {
   // Holly blue, silver below.
   c=under?vec3(0.56,0.63,0.70):mix(vec3(0.17,0.24,0.62),vec3(0.03,0.03,0.05),rim*(first?1.0:0.6));
   if(under) c*=1.0-0.75*step(0.80,grain(p*13.0+5.0).z);
   else c*=0.85+0.3*mottle;
  } else {
   // A white with dark tips.
   c=under?vec3(0.62,0.62,0.44):vec3(0.74,0.74,0.70);
   if(first&&!under) c=mix(c,vec3(0.06),max(smoothstep(1.32,1.40,p.x+p.y*0.75),spot(p,vec2(0.62,0.22),0.05)));
  }
  c*=1.0-0.35*vein*(Seed.x>0.5?0.8:1.0);
  c*=1.0-0.5*(1.0-smoothstep(0.0,0.16,p.x));
  through=c*vec3(0.55,0.50,0.38);
 }
 float up=0.5+0.5*n.y;
 vec3 sky=Above*(0.30+0.75*up),low=Above*vec3(0.16,0.13,0.08);
 float faces=dot(n,Sun),sun=dapple(At,Sway);
 vec3 light=c*mix(low,sky,up)+through*mix(sky,low,up)+0.8*Sunlight*sun*(faces>0.0?c*faces:through*-faces);
 gl_FragColor=vec4(light*Lies.z,1)*cover*Lies.x;
}
