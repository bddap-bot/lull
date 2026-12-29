varying vec2 At;
uniform sampler2D Ground;
uniform sampler2D Air;
uniform sampler2D Palette;
vec3 light(vec4 kept) { vec3 c=kept.rgb*kept.rgb; return c/(1.0-min(c,vec3(0.985))); }
vec3 mixed(vec3 c) {
 c=clamp(c,0.0,1.0)*16.0;
 float b=floor(min(c.b,15.0)),f=c.b-b;
 vec2 at=vec2((c.r+0.5)/289.0,(c.g+0.5)/17.0);
 return mix(texture2D(Palette,at+vec2(b/17.0,0)).rgb,texture2D(Palette,at+vec2((b+1.0)/17.0,0)).rgb,f);
}
void main() {
 vec4 ground=texture2D(Ground,At);
 vec4 air=texture2D(Air,At);
 vec3 rd=look(At);
 vec3 color=light(air);
 float along=air.a;
 if(ground.a<0.01) {
  vec2 oc=Eye.xy-vec2(0,R);
  float a=dot(rd.xy,rd.xy),b=dot(oc,rd.xy),c=dot(oc,oc)-R*R;
  float t=(-b+sqrt(max(0.0,b*b-a*c)))/a;
  vec3 p=Eye+rd*t;
  vec3 up=normalize(vec3(-p.x,R-p.y,0)),across=vec3(up.y,-up.x,0);
  vec2 q=vec2(atan(p.x,R-p.y)*R,p.z);
  // Wavelets of three sizes; the far ones are too small to tell apart and only spread the light.
  float seen=t*0.0016;
  vec2 slope=vec2(0);
  float spread=0.030;
  vec3 sizes=vec3(0.11,0.41,1.5);
  vec3 steep=vec3(0.055,0.075,0.085);
  for(int i=0;i<3;i++) {
   float size=i==0?sizes.x:(i==1?sizes.y:sizes.z),s=i==0?steep.x:(i==1?steep.y:steep.z);
   float fade=1.0/(1.0+pow(seen*size*2.4,2.0));
   vec2 at=q*vec2(size*0.55,size);
   vec4 n=grain(at+vec2(Flow.y*(1.0+float(i)),Flow.z*(1.3+float(i)*1.2)));
   vec4 m=grain(at*1.37-vec2(Flow.z*(1.1+float(i)),Flow.y)+77.0);
   slope+=(n.xy+m.zw-1.0)*s*fade;
   spread+=s*0.45*(1.0-fade);
  }
  vec3 sum=vec3(0);float total=0.0;
  float jitter=grain(gl_FragCoord.xy*7.3).x-0.5;
  for(int i=0;i<9;i++) {
   float k=(float(i)-4.0+jitter)/2.0;
   vec3 n=normalize(up+across*(slope.x+0.25*spread*sin(k*9.0))+vec3(0,0,1)*(slope.y+k*spread));
   vec3 back=reflect(rd,n);
   if(dot(back,up)<0.0) back=reflect(back,up);
   vec3 to=back;
   float w=exp(-k*k*0.5);
   float ahead=dot(to,Ahead);
   vec2 there=vec2(dot(to,Right),dot(to,Up))/max(ahead,0.05)*Lens*0.5+0.5;
   // Waves across the view fray the sides of what they mirror.
   there.x+=0.30*slope.x+0.24*spread*sin(k*9.0);
   vec3 sky=vec3(0.010,0.018,0.023);
   // Seen flatter, a wavelet's back hides more of itself.
   float facing=max(dot(-rd,n),0.02);
   float bounce=0.02+0.98*pow(1.0-facing,5.0);
   vec2 inside=smoothstep(vec2(-0.02),vec2(0.06),there)*smoothstep(vec2(1.02),vec2(0.94),there);
   sky=mix(sky,light(texture2D(Air,clamp(there,0.003,0.997))),inside.x*inside.y);
   sum+=w*min(sky,vec3(5.0))*min(bounce*1.25,1.0);total+=w;
  }
  color=sum/total;
  color+=vec3(0.0016,0.0052,0.0062)+EMBER*0.0016;
  // Lakes up the walls and overhead glitter wherever their own moon stands right.
  vec3 toWindow=normalize(vec3(0.0,R,LENGTH)-p);
  vec3 half_=normalize(toWindow-rd);
  float tilt=acos(clamp(dot(half_,up),0.0,1.0));
  float glint=exp(-tilt*tilt/0.045)*smoothstep(500.0,1200.0,t);
  color+=MOON*glint*0.16*(0.35+1.3*grain(q*0.13).x);
  color=mix(color,HAZE,haze(t)*0.8);
  color=color*air.a+light(air);
  vec2 d=vec2(dot(across,Right),dot(across,Up));
  along=fract(atan(d.y,d.x)/3.14159265+1.0+slope.x*0.35);
 }
#ifdef INCIDENT
 // Keep two units of scene light in an eight-bit target, before the palette and shoulder.
 gl_FragColor=vec4(sqrt(color*0.5),along);
#else
 color*=2.6;
 vec3 shown=pow(1.0-exp(-color),vec3(1.0/2.2));
 shown=mix(shown,shown*shown*(3.0-2.0*shown),0.55);
 // Darks go cool and green, lights go warm, as over a toned ground.
 float value=dot(shown,vec3(0.3,0.55,0.15));
 shown=mix(shown*vec3(0.90,1.03,1.04),shown,smoothstep(0.05,0.45,value));
 gl_FragColor=vec4(mixed(shown),along);
#endif
}
