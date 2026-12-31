varying vec3 At;
varying vec3 Faces;
varying vec2 On;
uniform vec2 Size;
uniform vec3 Eye;
uniform vec4 Sway;
uniform vec4 Seed;
uniform vec3 Lies; // The share of a frame this moment is, how much of the sky it still has where it lies, and how much of all light.
uniform sampler2D Lit;
void main() {
 // Each moment looks past another spot, so that where it goes in among others it has a soft edge.
 float there=unkept(texture2D(Lit,(gl_FragCoord.xy+Seed.zw*5.0)/Size).a),here=length(At-Eye);
 float before=1.0-smoothstep(there+0.05,there+0.40,here);
 if(before<=0.0) discard;
 vec3 n=normalize(Faces),v=normalize(At-Eye); bool behind=dot(n,v)>0.0; if(behind) n=-n;
 Blade b=blade(On,Seed.y);
 vec3 c=just_fallen(Seed.x,b.blot.x)*(0.45+0.8*b.speck.x),through;
 veined(b,behind,0.65,c,through);
 float up=0.5+0.5*n.y;
 vec3 sky=Above*(0.30+0.75*up),low=Above*vec3(0.16,0.13,0.08);
 vec3 light=(c*mix(low,sky,up)+through*mix(sky,low,up)*0.8)*Lies.y;
 float faces=dot(n,Sun),sun=dapple(At,Sway);
 light+=0.8*Sunlight*sun*(faces>0.0?c*faces:through*-faces);
 vec3 h=normalize(Sun-v); float shine=0.04+0.16*fifth(1.0+dot(n,v));
 light+=Above*shine*0.6*(0.4+0.6*max(0.0,reflect(v,n).y))+Sunlight*sun*pow(max(0.0,dot(h,n)),40.0)*0.12*step(0.0,faces);
 gl_FragColor=vec4(light*Lies.z,1)*Lies.x*before;
}
