varying vec3 world;
varying vec2 disc;
varying float strength;
uniform vec4 Eye;
uniform vec4 MoonSeen;
void main(){
 float round=dot(disc,disc);
 if(round>1.0)discard;
 float moon=texture2D(Shadow,moonward.xy,1.5).r;
 // Ice lets the moon through, so that a flake is brightest against it.
 float toward=max(dot(normalize(world-Eye.xyz),MoonSeen.xyz),0.0);
 vec3 col=mix(vec3(0.38,0.49,0.60),vec3(0.70,0.80,0.90)*(1.0+0.5*pow(toward,6.0)),moon);
 float soft=1.0-round;
 float cover=strength*0.8*soft*soft*(3.0-2.0*soft)*(1.0-haze(world.z));
 // Too faint to see, it would still hide the mist behind it.
 if(cover<0.04)discard;
 gl_FragColor=vec4(col*cover,cover);
}
