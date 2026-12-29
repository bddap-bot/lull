varying vec3 Around;
varying vec3 World;
varying vec3 Normal;
varying float Wood;
void main() {
 vec3 toEye=Eye-World;
 float far=length(toEye);
 // Log distance in the lower half of alpha, and again in the upper half for what stands up.
 float range=clamp(log2(far/8.0)/10.0,0.0,1.0)*0.46;
 if(Wood<-1.5) {
  float out_=length(World.xy-vec2(0,R));
  if(out_<420.0) discard;
 } else if(Wood<-0.5) { gl_FragColor=vec4(0);return; }
 vec3 n=normalize(Normal);
 vec3 toFire=FIRE-World;
 float d2=dot(toFire,toFire);
 vec3 fire=normalize(toFire);
 // Each sixth of the ground has mirrors of its own, so that the moon stands over the far end of all.
 vec3 moonward=normalize(vec3(0.0,R,LENGTH)-vec3(World.xy,0));
 float beam=0.75+0.5*smoothstep(0.25,0.6,texture2D(Grain,Around.xz*0.0011/256.0*6.0).x);
 vec3 local=normalize(vec3(-World.x,R-World.y,0.0));
 vec3 albedo;
 float glow=0.0,wrap=0.25;
 vec3 hamlet=vec3(0);
 vec2 q=Around.xz;
 float up=0.52;
 if(Wood<-1.5) {
  vec2 w=World.xy-vec2(0,R);
  float ang=atan(w.x,-w.y),out_=length(w);
  float strata=fractal(vec2(out_*0.05,ang*6.0));
  float cracks=fractal(vec2(ang*60.0,out_*0.012));
  n=normalize(n+vec3(strata-0.5,cracks-0.5,0.0)*1.6);
  // Woods, meadows and bare rock, by patches a few hundred metres wide.
  float country=fractal(vec2(ang*4.3,out_*0.0075)+11.0);
  albedo=mix(vec3(0.10,0.10,0.095),vec3(0.21,0.18,0.15),strata);
  albedo=mix(albedo,vec3(0.035,0.055,0.045),smoothstep(0.50,0.42,country));
  albedo=mix(albedo,vec3(0.24,0.27,0.17),smoothstep(0.54,0.62,country));
  albedo*=0.5+0.9*cracks;
  // Terraces cut into the wall, their edges catching the moon and strung with lamps, and
  // buttresses that carry the window's load down to the ground.
  float step_=(out_-430.0)/82.0,tread=fract(step_);
  float inside=smoothstep(960.0,900.0,out_);
  albedo*=mix(1.0,0.45+0.75*smoothstep(0.0,0.5,tread),inside);
  float buttress=smoothstep(0.075,0.05,abs(fract(ang*24.0/6.2831853)-0.5)*out_/600.0);
  albedo=mix(albedo,vec3(0.26,0.25,0.22),buttress*0.75*inside);
  glow=0.055*inside*smoothstep(0.90,0.96,tread)*(0.35+0.65*exp(-(out_-420.0)/260.0));
  float lamp=smoothstep(0.30,0.12,abs(fract(ang*out_/34.0)-0.5))*smoothstep(0.045,0.02,abs(tread-0.86));
  // They gather in hamlets, with dark country between.
  lamp*=smoothstep(0.55,0.68,fractal(vec2(ang*3.1,out_*0.0042)+40.0));
  hamlet=vec3(1.0,0.58,0.22)*lamp*inside*0.75;
  float rim=1.0-smoothstep(420.0,452.0,out_);
  albedo=mix(albedo,vec3(0.10,0.12,0.13),rim);
  // Moonlight spilling round the frame.
  glow+=0.030*exp(-(out_-420.0)/110.0)*(0.5+strata)+0.10*smoothstep(441.0,433.0,out_)*(0.5+0.5*sin(ang*36.0));
  up=0.02;
 } else if(Wood<1.5) {
  float patch_=fractal(q*0.021),fine=fractal(q*0.33);
  float wooded=smoothstep(0.42,0.60,Wood*0.6+patch_*0.55);
  n=normalize(n+vec3(patch_-0.5,0.0,fine-0.5)*mix(0.7,1.3,wooded));
  albedo=mix(vec3(0.16,0.15,0.085),vec3(0.045,0.07,0.045),wooded)*(0.55+0.9*fine);
  albedo=mix(vec3(0.21,0.17,0.12)*(0.6+0.7*fine),albedo,smoothstep(0.3,2.6,Around.y));
  up=0.02;
 } else {
  float needles=fractal(vec2(q.x+q.y,Around.y*40.0)*1.7);
  albedo=mix(vec3(0.035,0.055,0.04),vec3(0.075,0.09,0.05),needles);
  if(Wood>2.9) { albedo=vec3(0.02,0.015,0.012); wrap=0.0; }
  albedo*=0.6+0.7*smoothstep(0.1,0.9,Around.y);
  wrap=0.45;
 }
 float lit=max(0.0,(dot(n,fire)+wrap)/(1.0+wrap));
 // Only the burning island itself flickers; farther off the light holds, and so does the paint.
 float blaze=mix(1.0,Blaze,exp(-d2/9000.0));
 vec3 light=EMBER*blaze*lit*52000.0/(d2+7000.0);
 light+=MOON*0.42*beam*max(0.0,(dot(n,moonward)+wrap)/(1.0+wrap));
 light+=vec3(0.020,0.036,0.046)*(0.65+0.35*dot(n,local));
 light+=EMBER*0.010*(0.7+0.3*dot(n,local));
 vec3 color=albedo*light+MOON*glow+hamlet;
 // Rim light, which picks standing things out of the dark.
 if(Wood>1.5) color+=EMBER*blaze*pow(max(0.0,1.0-abs(dot(n,toEye/far))),2.0)*lit*500.0/(d2+4000.0);
 // Hamlets: a few lit windows gathered along the far shores and slopes.
 if(Wood<1.5 && Wood>-0.5 && far>900.0) {
  vec2 cell=floor(q/22.0),in_=fract(q/22.0)-0.5;
  vec4 here=texture2D(Grain,(cell+0.5)/256.0);
  float town=smoothstep(0.60,0.74,grain(q*0.0052+31.0).x*0.7+grain(q*0.017).y*0.3);
  float on=step(0.62,here.x)*town*step(1.0,Around.y)*smoothstep(0.42,0.1,length(in_-(here.yz-0.5)*0.4));
  color+=vec3(1.0,0.56,0.20)*on*(0.35+0.65*here.w)*1.1;
 }
 // The air between.
 color=mix(color,HAZE+MOON*0.012,haze(far));
 gl_FragColor=vec4(sqrt(color/(1.0+color)),(Wood>1.5?0.52:0.02)+range);
}
