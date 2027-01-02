varying vec3 P;
varying vec3 N;
// Shares of it across and down, how much it is pressed together, and how worn it is.
varying vec4 Place;
// How the light falls through: cloth in red, grass in green.
uniform sampler2D Shade;
uniform sampler2D Weave;

// Metres to the nearest stitch or edge of a hem, and how many cloths lie there.
float Dot;
float line(float d,float half_) {
 float soft=max(0.0006,0.5*Dot);
 return clamp((half_+soft-abs(d))/(2.0*soft),0.0,1.0)*min(1.0,half_/soft);
}
float stitches(float along,float d,float at) {
 float one=(1.0-smoothstep(0.32,0.5,abs(fract(along/0.0052)-0.5)));
 return line(d-at,0.0007)*mix(one,0.6,smoothstep(0.0012,0.0030,Dot));
}
void main() {
 vec2 size=Cloth.xy;
 Dot=Across.w*length(P-Eye);
 vec2 m=Place.xy*size;
 vec3 v=normalize(P-Eye);
 vec3 n=normalize(N);
 if(dot(n,v)>0.0) n=-n;
 vec3 along=normalize(cross(n,vec3(0.0,1.0,0.0)));
 along*=-sign(along.x);
 vec3 up=cross(along,n);up*=sign(up.y+0.001);

 // Hems: turned over twice, and puckered where the thread has drawn them in.
 float left=m.x,right=size.x-m.x,top=m.y,low=size.y-m.y;
 float cut=Cloth.w;
 vec2 gone=GONE*size;
 if(cut>0.5) {
  // The edges of the missing corner were hemmed as well.
  float a=m.x-gone.x,b=(size.y-gone.y)-m.y;
  if(low<gone.y+0.001) left=min(left,abs(a));
  if(m.x<gone.x+0.001) low=min(low,abs(b));
 }
 float layers=1.0,pucker=0.0,thread=0.0;
 float foot=0.026,rim=0.011;
 layers+=1.7*(1.0-smoothstep(foot-0.0012,foot+0.0008,low));
 layers+=1.7*(1.0-smoothstep(rim-0.0010,rim+0.0008,min(left,right)));
 layers+=1.4*(1.0-smoothstep(0.019,0.021,top));
 thread+=stitches(m.x,low,foot-0.003)+stitches(m.y,min(left,right),rim-0.002)+stitches(m.x,top,0.018);
 float draws=texture2D(Weave,vec2(m.x*2.9,0.37)).x+texture2D(Weave,vec2(m.x*7.3,0.61)).x-1.0;
 float drawn=texture2D(Weave,vec2(m.y*3.1,0.13)).x+texture2D(Weave,vec2(m.y*6.7,0.87)).x-1.0;
 float byFoot=exp(-abs(low-foot)/0.016),bySide=exp(-abs(min(left,right)-rim)/0.011);

 // The mend: a square of better cloth, a little crooked, with the stripe of the sheet it came from.
 float mend=0.0;
 vec2 q=vec2(0);
 if(cut<0.5) {
  q=m-MEND.xy;
  q=mat2(0.9964,0.0845,-0.0845,0.9964)*q;
  q+=0.0035*(texture2D(Weave,m*1.9).xy-0.5);
  vec2 d=vec2(0.158,0.163)-abs(q);
  float in_=min(d.x,d.y);
  mend=smoothstep(-0.0006,0.0008,in_);
  layers+=mend*1.15+mend*0.9*(1.0-smoothstep(0.0115,0.0135,in_));
  float run=d.x<d.y?q.y:q.x;
  thread+=mend*stitches(run*0.62,in_,0.0062)*1.3;
  pucker+=exp(-abs(in_-0.004)/0.012)*(texture2D(Weave,vec2(run*8.0,0.29)).x-0.5)*1.6;
 }
 // Three threads of indigo, mostly washed out of the mend.
 float s=cut>0.5?m.x-0.205:q.x-0.031;
 float band=line(s,0.0105)+line(s-0.0240,0.0042)+line(s+0.0240,0.0042);
 band*=cut>0.5?1.0:mend;

 // Relief too fine for the net: creases that washing leaves, sharper where the cloth is pressed together.
 vec2 w=m*0.62;
 vec4 broad=texture2D(Weave,w)-0.5;
 vec4 fine=texture2D(Weave,w*2.7+0.31)-0.5;
 float pressed=clamp(Place.z*5.0,0.0,1.0);
 float wear=Place.w*(1.0-mend);
 // Limp cotton keeps every small crease it is given.
 vec2 slope=broad.xy*(0.34+0.16*cut+0.5*pressed)+fine.xy*(0.12+0.25*pressed)*(1.0+0.9*wear);
 slope.x+=0.9*byFoot*draws+pucker;
 slope.y+=0.9*bySide*drawn;
 slope*=1.0-0.35*mend;
 vec3 whole=n;
 n=normalize(n+along*slope.x+up*slope.y);

 // Threads: some are thick and some thin, and show against the light.
 float slub=texture2D(Weave,vec2(m.x*0.45,m.y*9.0)).z+texture2D(Weave,vec2(m.x*9.0,m.y*0.45)).z-1.0;
 // Where it is worn there is less of it, and threads have gone from it.
 float ladder=smoothstep(0.30,0.48,texture2D(Weave,vec2(m.x*11.0,m.y*0.30)).z-0.5)+smoothstep(0.34,0.48,texture2D(Weave,vec2(m.x*0.27,m.y*12.0)).z-0.5);
 float worn=mix(1.0,1.36-0.92*wear,1.0-cut);
 float body=Cloth.z*worn*(1.0+(0.16+0.22*wear)*slub)*(1.0-0.45*wear*min(ladder,1.0));

 vec2 at=plate(falls(P).xy);
 vec2 e=vec2(0.8/SHADE);
 vec4 shade=0.25*(texture2D(Shade,at+e*vec2(0.5,1.5))+texture2D(Shade,at+e*vec2(-1.5,0.5))+texture2D(Shade,at+e*vec2(-0.5,-1.5))+texture2D(Shade,at+e*vec2(1.5,-0.5)));
 // Where it lies over itself the edge of that is soft, for the mirrors are many.
 vec2 wide=vec2(11.0/SHADE,0.0);
 float over=0.25*(texture2D(Shade,at+wide.xy).r+texture2D(Shade,at-wide.xy).r+texture2D(Shade,at+wide.yx).r+texture2D(Shade,at-wide.yx).r);
 float others=max((0.3*shade.r+0.7*over)*8.0-1.25,0.0);

 float through=dot(n,Sun);
 // The face turned to the eye is lit from behind as a rule, and sometimes from before.
 float back=clamp(-through,0.0,1.0),front=clamp(through,0.0,1.0);
 // Good cotton hands the light on to every side, and glows when the wind lays it along the light.
 float aloft=cut*smoothstep(0.15,0.80,abs(whole.y));
 // Turned aside, the cloth has more of itself in the way: that is what draws a fold against the light.
 float deep=0.5/max(back,mix(0.16,0.7,aloft))+0.5/max(abs(dot(n,v)),0.22);
 float pass=exp(-body*layers*mix(1.0,deep,0.85));
 float forward=pow(max(dot(v,Sun),0.0),14.0);
 vec3 warm=mix(vec3(1.0,0.84,0.62),vec3(1.0,0.97,0.92),pass);
 float clear=(1.0-0.86*min(shade.g,1.0))*exp(-body*1.35*others);
 float falls=mix(0.05+0.95*back*back,0.10+1.6*pow(abs(dot(n,vec3(-0.74,0.36,0.57))),1.5),aloft);
 vec3 light=Gold*warm*pass*falls*(mix(0.155,0.40,cut)+0.46*forward)*clear;
 light+=Gold*front*0.30*clear;
 // What the sky and the ground shed on the near face, and what comes through from behind.
 float sky=0.5+0.5*n.y;
 float hollow=1.0-0.42*clamp(Place.z*3.0,0.0,1.0);
 light+=Blue*vec3(1.04,0.96,1.02)*(0.13+0.22*sky)*hollow;
 light+=Blue*0.42*pass*vec3(1.05,1.0,0.94);
 light+=(Gold*0.055+Blue*0.10)*vec3(0.72,0.70,0.34)*(1.0-sky);
 light+=Arch*(0.25+0.75*arched(n));
 // In the evening the sky is brightest low behind the yard, and old cotton lets that in.
 light+=Arch*(1.0-cut)*2.2*pass*exp(-7.0*max(v.y,0.0));
 // Laid flat by the wind, it has the lit land overhead shining down through it.
 float down=0.5+0.5*dot(-normalize(0.6*n+whole),ARCHED);
 light+=Arch*cut*6.0*down*down*down*sqrt(pass);
 vec3 cotton=mix(vec3(0.80,0.765,0.69),vec3(0.86,0.85,0.83),max(cut,mend));
 // It has yellowed where it is still whole, and washed out where it is not. Two marks never came out.
 float yellow=(1.0-cut)*(1.0-mend)*(1.0-wear);
 cotton*=mix(vec3(1.0),vec3(1.0,0.94,0.82),clamp(yellow*(0.45+1.1*(broad.w+0.5)),0.0,1.0));
 vec2 mark=m+0.045*(texture2D(Weave,m*0.9+0.17).xy-0.5);
 float one=length(mark-vec2(0.93,1.17))/0.105,two=length((mark-vec2(1.42,0.44))*vec2(1.0,1.5))/0.07;
 float rim_=(one-0.93)/0.06;
 float stain=max(0.14*(1.0-smoothstep(0.75,1.0,one))+0.75*exp(-rim_*rim_)*smoothstep(-0.25,0.25,broad.w+fine.w),0.6*(1.0-smoothstep(0.6,1.0,two)));
 cotton*=mix(vec3(1.0),vec3(0.90,0.79,0.60),stain*(1.0-cut)*(1.0-mend)*0.85);
 cotton*=mix(vec3(1.0),mix(vec3(0.27,0.40,0.70),vec3(0.14,0.25,0.58),cut),mix(0.85,0.95,cut)*min(band,1.0));
 cotton*=1.0-0.30*clamp(thread,0.0,1.0);
 cotton*=1.0+0.10*broad.w+0.05*fine.w;
 vec3 c=film(cotton*light*1.2);
 gl_FragColor=vec4(c+(texture2D(Weave,gl_FragCoord.xy/256.0).w-0.5)*0.010,1.0);
}
