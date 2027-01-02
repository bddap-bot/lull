varying vec3 P;
varying vec4 Shape;
varying vec2 Own;
varying vec2 Lit;
void main() {
 float aside=abs(Shape.x),half_=Shape.y,blur=Shape.z,t=Shape.w;
 float own=Own.x;
 float cover=clamp((half_+blur-aside)/(2.0*blur),0.0,1.0)*pow(min(1.0,half_/blur*1.15),Own.y>0.01?0.55:1.0);
 cover*=1.0-smoothstep(0.985,1.0,t);
 vec3 v=normalize(P-Eye);
 float forward=pow(max(dot(v,Sun),0.0),5.0);
 vec3 green=mix(vec3(0.050,0.070,0.024),vec3(0.120,0.120,0.042),fract(own*5.7));
 // Here and there one has dried.
 green*=mix(vec3(1.25,1.12,0.80),vec3(0.62,0.82,0.80),Lit.y);
 green=mix(green,vec3(0.25,0.205,0.10),step(0.86,fract(own*11.3))*0.8);
 vec3 glow=vec3(0.165,0.165,0.036);
 if(Own.y>0.01) {
  float head=smoothstep(0.70,0.78,t);
  vec3 straw=mix(vec3(0.24,0.165,0.085),vec3(0.20,0.13,0.10),fract(own*3.1));
  green=mix(green,straw,head);
  glow=mix(glow,vec3(0.62,0.42,0.20),head);
  // Spikelets stand off it one above the other, each with a hair of light.
  float sharp=clamp(0.004/blur,0.0,1.0);
  float row=fract(t*mix(64.0,40.0,fract(own*9.1))+0.5*step(0.0,Shape.x)+aside/max(half_,1e-4)*0.7);
  float grain=(1.0-smoothstep(0.45,0.95,row))*(1.0-smoothstep(0.25,1.05,aside/max(half_,1e-4)));
  cover*=mix(1.0,mix(1.0,0.22+0.78*grain,sharp),head);
 }
 float low=mix(0.22,1.0,smoothstep(0.0,0.55,t));
 vec3 light=Blue*(0.22+0.55*low)+Arch*(0.6+2.2*low);
 vec3 c=green*(light+Gold*0.28*low*Lit.x)+glow*Gold*Lit.x*low*(0.10+1.0*forward);
 // The tips stand clear of the rest and take the light first.
 c+=Gold*Lit.x*smoothstep(0.45,1.0,t)*vec3(0.100,0.078,0.026)*(0.35+forward);
 // Sun down through the sheet reaches what stands behind it.
 c+=green*Gold*(1.0-Lit.x)*0.10*low;
 c=hazed(c,v,length(P-Eye));
 cover*=smoothstep(0.0,0.05,t+0.02);
 gl_FragColor=vec4(film(c),cover);
}
