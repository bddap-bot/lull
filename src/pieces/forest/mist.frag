uniform sampler2D Clouds;
uniform vec4 Eye;
uniform vec4 MoonSeen;
varying vec3 world;
varying vec2 rise;
varying vec4 drift;
void main(){
 float thick=texture2D(Clouds,drift.xy).r*0.6+texture2D(Clouds,drift.zw).g*0.4;
 thick=smoothstep(0.40,0.64,thick);
 thick*=smoothstep(0.0,0.7,rise.x)*exp(-rise.x*rise.x/10.0)*rise.y;
 // Mist is deep, so a crown's shadow has no edge in it.
 float moon=0.0;
 vec2 aside=vec2(0.0147,0.0062);
 for(int i=0;i<4;i++){moon+=0.25*texture2D(Shadow,moonward.xy+aside,4.5).r;aside=vec2(-aside.y,aside.x);}
 float toward=max(dot(normalize(world-Eye.xyz),MoonSeen.xyz),0.0);
 vec3 col=mix(vec3(0.090,0.142,0.212),vec3(0.27,0.37,0.48)*(0.8+0.8*pow(toward,5.0)),moon);
 float cover=0.55*thick*(0.55+0.45*moon);
 gl_FragColor=vec4(mix(col,HAZE,0.5*haze(world.z))*cover,cover);
}
