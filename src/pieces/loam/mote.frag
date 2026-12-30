varying vec3 Place;
varying vec2 On;
varying float Cover;
varying float Glow;
uniform vec2 Size;
uniform vec3 Eye;
uniform vec4 Sway;
uniform vec4 Kind;
uniform sampler2D Lit;
void main() {
 float there=unkept(texture2D(Lit,gl_FragCoord.xy/Size).a),here=length(Place-Eye);
 float r=dot(On,On);
 // What glows is a small lamp in the haze round it.
 float shape=Glow>0.0?exp(-r*50.0)+0.16*exp(-r*7.0)*(1.0-r):1.0-smoothstep(0.55,1.0,r);
 float a=Cover*max(shape,0.0)*(1.0-smoothstep(there-0.1,there+0.3,here));
 if(a<0.0005) discard;
 vec3 v=normalize(Place-Eye);
 float toward=pow(clamp(dot(v,Sun)*0.5+0.5,0.0,1.0),3.0);
 // Flakes are no darker than the snow they fall on.
 bool snows=Kind.y>1.0;
 vec3 white=snows?vec3(0.92):vec3(0.24,0.21,0.16);
 vec3 light=white*(Above*(snows?0.90:0.22)+Sunlight*dapple(Place,Sway)*(0.20+1.8*toward));
 gl_FragColor=vec4((light+Glow*vec3(0.75,1.0,0.06))*a,a);
}
