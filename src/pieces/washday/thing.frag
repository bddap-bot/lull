uniform sampler2D Grain;
varying vec3 P;
varying vec3 N;
varying vec3 Tint;
// Metres round and along, and how weathered: less than nothing is cord, and less than that steel.
varying vec3 Place;
vec4 fibre(float round,float along) { return texture2D(Grain,(Place.xy*vec2(round,along)+0.5)/256.0); }
void main() {
 vec3 n=normalize(N),v=normalize(P-Eye),tint=Tint;
 float old=Place.z,shine=0.0;
 if(old>0.0) {
  vec4 fine=fibre(mix(300.0,170.0,old),mix(10.0,7.0,old)),broad=fibre(mix(110.0,42.0,old),mix(6.0,1.7,old));
  // Rain takes the soft wood and leaves the hard, and the sun opens it along the grain.
  float split=old*smoothstep(0.74,0.96,fibre(58.0,2.3).b)*smoothstep(0.25,0.7,broad.a);
  tint*=0.62+0.34*fine.r+0.42*broad.g;
  tint=mix(tint,tint*vec3(1.12,0.96,0.78),broad.r);
  tint*=1.0-0.72*split;
 } else if(old<-1.5) shine=1.0;
 else tint*=0.80+0.4*fract(Place.y*55.0+Place.x*0.6);
 float edge=pow(1.0-abs(dot(n,v)),3.0);
 // What the grass sends back, to what is low and looks down.
 vec3 under=(Blue*0.16+Gold*0.03)*vec3(0.75,0.85,0.45)*(0.5-0.5*n.y)*exp(-max(P.y,0.0)*0.35);
 vec3 light=Gold*(0.55*max(dot(n,Sun),0.0)+0.8*edge*max(dot(v,Sun),0.0))+Blue*(0.35+0.35*n.y)+Arch*arched(n)+under;
 vec3 c=tint*light;
 vec3 half_way=normalize(Sun-v);
 c+=shine*(Gold*0.5*pow(max(dot(n,half_way),0.0),24.0)+Blue*0.25*max(n.y,0.0));
 gl_FragColor=vec4(film(c),1.0);
}
