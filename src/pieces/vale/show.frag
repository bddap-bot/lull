varying vec2 At;
uniform sampler2D Lit;
uniform sampler2D Dim;
uniform sampler2D Sooner;
uniform sampler2D Later;
// How far the clouds have drifted since either picture of them, and how much of the later shows.
uniform vec4 Since;
uniform float Between;
// How far the wind has blown, the time, and how hard it blows now.
uniform vec4 Moving;
// The mist before the land has been seen in full, and how far this picture has come out.
uniform float Veil;
uniform float Risen;
vec3 light(vec3 k) { k*=k; return k/(1.0-min(k,vec3(0.985))); }
vec3 film(vec3 c) { return clamp(c*(2.51*c+0.03)/(c*(2.43*c+0.59)+0.14),0.0,1.0); }
vec2 seenAt(vec3 way) {
 return vec2(dot(way,Right),dot(way,Up))/max(dot(way,Ahead),0.05)*Lens/ROOM*0.5+0.5;
}
// Clouds along a way, over what lies this far behind.
vec4 clouds(vec3 way,float far) {
 if(way.y<0.012) return vec4(0);
 vec3 hit=way*(LOW*0.7+HIGH*0.3-Eye.y)/way.y;
 float t=length(hit);
 vec4 a=texture2D(Sooner,seenAt(hit-vec3(Since.x,0,Since.y)));
 vec4 b=texture2D(Later,seenAt(hit-vec3(Since.z,0,Since.w)));
 vec4 c=mix(vec4(light(a.rgb),a.a),vec4(light(b.rgb),b.a),Between);
 return c*smoothstep(t*0.80,t*0.96,far)*smoothstep(0.012,0.035,way.y);
}
void main() {
 vec4 still=texture2D(Dim,At);
 float kind=still.a;
 float far=0.05*exp2(texture2D(Lit,At).a*15.0);
 vec3 rd=look(At);
 if(kind>0.9) {
  // The plate's distance is too coarse for waves; the lake's level is known.
  float a=dot(rd.xy,rd.xy),b=rd.y*(Eye.y-R),c=Eye.y*Eye.y-2.0*R*(Eye.y-WATER);
  far=-c/(b+sqrt(b*b-a*c));
 }
 vec3 p=vec3(0,Eye.y,Eye.z)+rd*far;
 vec2 q=around(p);
 vec2 at=At;
 float lake=step(0.9,kind),smear=0.0;
 if(lake>0.5) {
  // Small waves tilt what the lake mirrors, more where the wind is on it.
  float blown=smoothstep(0.40,0.60,fractal(q*1.9-Moving.xy*0.35));
  vec2 small=grain(q*vec2(150.0,14.0)-Moving.z*vec2(9.0,1.5)).xy-0.5+grain(q*vec2(420.0,45.0)+Moving.z*vec2(13.0,-3.3)).zw-0.5;
  blown*=0.5+Moving.w;
  at+=small*vec2(0.0018,0.0040)*(0.25+blown)/(1.0+far*0.35);
  smear=0.0045*(0.25+1.6*blown)/(1.0+far*0.35);
 } else if(kind>0.4&&kind<0.6) {
  // Treetops lean with each gust that crosses them.
  float gust=grain(q*3.1-Moving.xy*2.6).x*(0.35+1.3*Moving.w);
  float nod=sin(Moving.z*6.2831853*978.0/2560.0+grain(q*110.0).y*40.0);
  at.x+=(gust*gust*1.4+0.35*nod*gust)*0.00085/(0.35+far);
 }
 vec3 lit=vec3(0),dim=vec3(0);
 // Too many waves to tell apart draw what the lake mirrors out, up and down.
 float total=0.0;
 for(int i=0;i<7;i++) {
  vec2 there=at+vec2(0,(float(i)-3.0+grain(gl_FragCoord.xy+0.5).y-0.5)*smear);
  vec4 d=texture2D(Dim,there);
  if(i!=3&&(smear==0.0||d.a<0.9)) continue;
  lit+=light(texture2D(Lit,there).rgb);dim+=light(d.rgb);total+=1.0;
 }
 lit/=total;dim/=total;
 // Shadows of the clouds, on what is near enough to lie under them.
 vec3 under=p+LIGHT*(LOW+0.2-min(over(p),LOW))/LIGHT.y;
 float dark=cover(around(under))*smoothstep(90.0,40.0,far)*smoothstep(LOW+0.5,LOW-0.3,over(p));
 vec3 c=lit*(1.0-0.86*dark)+dim*(1.0-0.16*dark);
 // Low mist, thickest on the water, in slow banks.
 float wet=0.0;
 for(int i=0;i<7;i++) {
  float t=min(far,16.0)*(float(i)+0.35+0.3*grain(gl_FragCoord.xy+0.5).x)/7.0;
  vec3 m=vec3(0,Eye.y,Eye.z)+rd*t;
  float high=above(m);
  vec2 g=around(m)-Moving.xy*0.4;
  wet+=exp(-high/0.055)*smoothstep(0.44,0.72,fractal(g*0.9+13.0))*min(far,16.0)/7.0;
 }
 float mist=1.0-exp(-wet*0.33);
 c=mix(c,vec3(0.62,0.70,0.78)*1.05*(1.0-0.45*dark),mist*0.85);
 c=mix(c,vec3(0.70,0.78,0.86),Veil*smoothstep(0.34,0.06,rd.y));
 vec4 cloud=clouds(rd,far);
 // Far clouds take on the color of the air before them.
 float away=(LOW-Eye.y)/max(rd.y,0.01);
 vec3 veil=light(texture2D(Dim,At).rgb);
 c=c*(1.0-cloud.a)+mix(cloud.rgb,veil*cloud.a,1.0-exp(-away/38.0));
 if(lake>0.5) {
  vec3 back=vec3(rd.x,-rd.y,rd.z)+vec3(0,(at.y-At.y)*2.0,0);
  vec4 mirrored=clouds(normalize(back),1000.0);
  float f=0.02+0.98*pow(1.0+min(rd.y,0.0),5.0);
  // Only where the lake mirrors sky and not the hills, which are darker.
  float sky=smoothstep(0.10,0.45,dot(lit+dim,vec3(0.33))/f/8.0);
  c=mix(c,c*(1.0-mirrored.a)+mirrored.rgb*f,sky*(1.0-mist));
 }
 c=film(c*0.46*vec3(1.03,1.0,0.96));
 vec2 edge=At-0.5;
 c*=1.0-0.42*dot(edge,edge);
 c=pow(c,vec3(1.0/2.2));
 c+=(grain(gl_FragCoord.xy+floor(Moving.z*24.0)*17.0+0.5).x-0.5)*0.012;
 gl_FragColor=vec4(c,Risen);
}
