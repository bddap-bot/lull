varying vec2 At;
uniform float Halo;
uniform sampler2D Ground;
uniform sampler2D Smoke;
// Where the moon stands in the window.
const vec3 AT_MOON=vec3(178.0,R+58.0,LENGTH);
// The way a direction in the world runs across the picture, as a share of half a turn.
float way(vec3 along) {
 vec2 d=vec2(dot(along,Right),dot(along,Up));
 return fract(atan(d.y,d.x)/3.14159265+1.0);
}
vec3 moon(vec2 p) {
 float r=length(p);
 if(r>1.0) return vec3(0);
 float c=cos(Turned),s=sin(Turned);
 vec2 q=mat2(c,-s,s,c)*p;
 // Seas, uplands and a few rayed craters.
 float seas=smoothstep(0.42,0.60,fractal(q*2.3+vec2(31.0,12.0))*0.8+0.16*(1.0-length(q-vec2(-0.28,0.25))));
 float rough=fractal(q*13.0+90.0);
 float face=mix(0.98,0.66,seas)*(0.80+0.34*rough);
 vec2 tycho=q-vec2(0.12,-0.62);
 float ray=pow(max(0.0,grain(vec2(atan(tycho.y,tycho.x)*6.0+9.0,0.5)).x),3.0);
 face+=0.55*ray*exp(-length(tycho)*2.6);
 face+=0.5*exp(-dot(tycho,tycho)*160.0);
 return vec3(1.0,0.96,0.84)*face*(1.0-0.22*pow(r,6.0));
}
// What the great window shows: six panes, each with its own mirrors to steady the moon.
vec4 window(vec3 rd,out float along) {
 float t=(LENGTH-Eye.z)/rd.z;
 vec2 w=(Eye+rd*t).xy-vec2(0,R);
 float r=length(w);
 vec2 onto=normalize(w);
 along=way(vec3(-onto.y,onto.x,0));
 if(r>424.0) return vec4(0);
 vec3 centre=normalize(AT_MOON-Eye);
 vec3 side=normalize(cross(vec3(0,1,0),centre)),over=cross(centre,side);
 vec2 p=vec2(dot(rd,side),dot(rd,over))/0.0297;
 float off=length(p);
 vec3 color=vec3(0.006,0.022,0.034)*(1.0+0.7*w.y/420.0);
 // Stars wheel once a minute with the turning world.
 float c=cos(Turned),s=sin(Turned);
 vec2 sky=mat2(c,-s,s,c)*w/13.0,cell=floor(sky);
 vec4 here=texture2D(Grain,(cell+0.5)/256.0);
 float star=step(0.86,here.x)*smoothstep(0.34,0.05,length(fract(sky)-0.3-0.4*here.yz));
 color+=vec3(0.75,0.88,1.0)*star*here.w*here.w*0.55;
 vec3 disc=moon(p);
 color=disc.x>0.0?disc*1.9:color;
 color+=MOON*Halo*(0.36*exp(-off*0.95)+0.05*exp(-off*0.22))*step(1.0,off);
 // Bars and hub of the frame.
 float a=atan(w.y,w.x)/1.04719755+0.25;
 float bar=abs(fract(a)-0.5)*1.04719755*r;
 float strut=smoothstep(14.0,9.0,bar);
 along=way(vec3(strut>0.3?onto:vec2(-onto.y,onto.x),0));
 float frame=max(strut,smoothstep(392.0,398.0,r));
 frame=max(frame,smoothstep(34.0,31.0,r));
 color=mix(color,vec3(0.0035,0.005,0.006)+MOON*0.05*exp(-off*0.6)+MOON*0.05*smoothstep(410.0,424.0,r),frame);
 // Lamps on the rim.
 color+=vec3(1.0,0.62,0.28)*1.3*smoothstep(8.0,4.0,length(vec2(r-408.0,(fract(a*4.0)-0.5)*1.04719755*r/4.0)));
 return vec4(color,1);
}
float tongues(vec2 p) {
 // p: across in burning-island widths, up in flame heights.
 float lean=0.10*p.y*p.y;
 float x=p.x-lean;
 float rise=Flow.x;
 float wander=(grain(vec2(x*5.0,p.y*2.6-rise)).x-0.5)*0.34*p.y;
 x+=wander;
 float body=0.0;
 for(int i=0;i<11;i++) {
  float k=float(i);
  float at=(k-5.0)/5.6+0.07*sin(k*7.1);
  float tall=(0.40+0.60*fract(k*0.618+0.12))*(1.0-0.80*at*at)*(0.82+0.36*grain(vec2(k*17.3,rise*0.16+k*3.0)).y);
  float up=p.y/tall;
  float wide=0.185*(1.0-up)*(0.55+0.9*sqrt(max(up,0.0)+0.06));
  float d=abs(x-at)/max(wide,0.001);
  body=max(body,(1.0-d*d)*(1.0-0.25*up)*step(up,1.0));
 }
 body=max(body,0.78*(1.0-x*x*1.25)-1.35*p.y);
 float lick=grain(vec2(x*13.0,p.y*5.5-rise*1.9)).y*0.65+grain(vec2(x*27.0,p.y*11.0-rise*3.1)).z*0.35;
 return smoothstep(0.02,0.74,body*(0.30+1.35*lick)-0.10*p.y*lick);
}
vec3 flame(float heat,float up) {
 vec3 color=mix(vec3(0.16,0.012,0.002),vec3(0.62,0.13,0.012),smoothstep(0.03,0.28,heat));
 color=mix(color,vec3(1.05,0.40,0.045),smoothstep(0.25,0.55,heat));
 color=mix(color,vec3(1.35,0.68,0.095),smoothstep(0.55,0.95,heat-0.12*up));
 return color;
}
void main() {
 vec3 rd=look(At);
 vec4 ground=texture2D(Ground,At);
 bool water=ground.a<0.01;
 float standing=step(0.5,ground.a);
 float dist=water?100000.0:8.0*exp2((ground.a-(standing>0.5?0.52:0.02))/0.46*10.0);
 vec3 color=ground.rgb*ground.rgb;
 color=color/(1.0-min(color,vec3(0.98)));
 vec3 p=Eye+rd*min(dist,9000.0);
 vec3 inward=normalize(vec3(-p.x,R-p.y,0));
 vec3 round_=vec3(inward.y,-inward.x,0);
 float along=way(standing>0.5?inward+round_*0.7*(grain(gl_FragCoord.xy*0.11).x-0.5):round_+vec3(0,0,0.6)*(grain(p.xz*0.05).x-0.5));
 if(ground.a>0.995) {
  vec4 seen=window(rd,along);
  color=seen.rgb;
  dist=LENGTH;
 }
 // Glow of the lit air around the window and round the fire.
 vec3 centre=normalize(vec3(0,R,LENGTH)-Eye);
 float offWindow=acos(clamp(dot(rd,centre),-1.0,1.0));
 color+=MOON*Halo*0.030*exp(-offWindow*7.0)*smoothstep(400.0,2600.0,dist);
 vec3 toFire=FIRE-Eye;
 float offFire=acos(clamp(dot(rd,normalize(toFire)),-1.0,1.0));
 color+=EMBER*Halo*(Blaze*0.10*exp(-offFire*13.0)+0.030*exp(-offFire*3.6))*smoothstep(150.0,700.0,dist);
 // The fire.
 float tf=(FIRE.z-Eye.z)/rd.z,cover=0.0;
 vec3 burning=vec3(0);
 if(tf>0.0 && tf<dist+4.0+44.0*standing) {
  // The ground is round and flames rise toward the axis.
  vec2 hub=vec2(0,R),out_=(Eye+rd*tf).xy-hub,from=FIRE.xy-hub;
  vec2 at=vec2(atan(out_.x*-from.y+from.x*out_.y,dot(out_,from))*R,R-length(out_));
  vec2 q=vec2(at.x/54.0,(at.y-1.0-5.0*(grain(vec2(at.x*0.21,3.0)).x-0.5))/(124.0*Blaze));
  if(abs(q.x)<1.9 && q.y>0.0 && q.y<1.5) {
   float heat=tongues(q);
   burning=flame(heat,q.y);
   cover=smoothstep(0.04,0.35,heat)*mix(1.0,0.72,standing);
   color=mix(color,burning,cover);
   if(cover>0.3) along=way(vec3(-out_,0)/R+vec3(0.10+0.5*(grain(at*0.21-vec2(0,Flow.x)).x-0.5),0,0));
  }
 }
 // Smoke in a sheet that leans down the world with the draught toward the cold window.
 float clear=1.0;
 vec3 shone=vec3(0);
 vec2 drifts=vec2(0);
 float slope=0.95;
 for(int i=0;i<8;i++) {
  float shift=(float(i)-3.0)*38.0-40.0;
  float t=(FIRE.z+shift+slope*(Eye.y-60.0)-Eye.z)/(rd.z-slope*rd.y);
  if(t<30.0) t=100000.0;
  if(t>dist) continue;
  vec3 s=Eye+rd*t;
  vec2 uv=vec2(s.x/2000.0+0.5,s.y/2000.0);
  if(uv.x<0.0||uv.x>1.0||uv.y>1.0||uv.y<0.0) continue;
  float k=float(i);
  vec2 warp=grain(s.xy*0.013+vec2(k*31.0,k*17.0)+Flow.yz).xy-0.5;
  vec2 roll=grain(s.xy*0.0062+vec2(k*7.0)-Flow.zy).zw-0.5;
  vec4 here=texture2D(Smoke,uv+warp*0.026+roll*0.055*smoothstep(60.0,320.0,s.y));
  float soot=here.r*here.r;
  float billow=fractal(s.xy*0.032+warp*2.6+vec2(k*13.0,k*29.0-Flow.y*2.0));
  float thick=soot*(0.25+2.3*smoothstep(0.42,0.60,billow+soot*0.30))*(1.35-0.22*abs(k-3.0));
  // The flames keep the air before them clear.
  if(t<tf) thick*=smoothstep(30.0,190.0,s.y);
  float veil=1.0-exp(-thick*1.7);
  if(veil<0.002) continue;
  float d2=dot(s-FIRE,s-FIRE);
  // Lit from beneath through what lies between, and scattered on inside.
  vec3 warm=EMBER*vec3(1.0,0.86,0.8)*Blaze*here.g*(6000.0/(d2+13000.0)+0.17*exp(-sqrt(d2)/420.0))*(0.06+2.0*billow*billow);
  vec3 toward=normalize(AT_MOON-s);
  float ahead=max(0.0,dot(rd,toward));
  vec3 cold=MOON*(0.028+0.30*pow(ahead,160.0)+0.07*pow(ahead,14.0))*exp(-soot*2.6)*(0.5+billow);
  shone+=clear*veil*(warm+cold+vec3(0.006,0.009,0.012));
  drifts+=clear*veil*(here.ba*2.0-1.0);
  clear*=1.0-veil;
 }
 if(ground.a<0.01) {
  // The water is painted later, and wants only what hangs before it.
  shone+=clear*(water?burning*cover:color);
  clear*=water?1.0-cover:0.0;
  gl_FragColor=vec4(sqrt(shone/(1.0+shone)),clear);
  return;
 }
 color=color*clear+shone;
 if(clear<0.72) along=fract(atan(drifts.y,drifts.x)/6.2831853+1.0+0.16*(grain(gl_FragCoord.xy*0.05).x-0.5));
 gl_FragColor=vec4(sqrt(color/(1.0+color)),along);
}
