#version 100
precision highp float;
uniform sampler2D Atlas;
varying vec2 uv;
varying vec4 lit;
void main(){
 vec4 t=texture2D(Atlas,uv);
 vec3 kind=t.rgb/max(t.a,0.004);
 // The bark tile of atlas.rs.
 float bark=step(uv.x,0.5)*step(0.875,uv.y);
 float n=kind.r*lit.x;
 vec3 needle=mix(vec3(0.038,0.068,0.095),vec3(0.115,0.190,0.225),clamp(n*1.9,0.0,1.0));
 needle=mix(needle,vec3(0.39,0.50,0.57),smoothstep(0.5,1.25,n));
 needle=mix(needle,vec3(0.032,0.048,0.064)+vec3(0.10,0.125,0.145)*n,bark);
 vec3 snow=mix(vec3(0.13,0.19,0.255),vec3(0.55,0.65,0.74),min(kind.b/max(kind.g,0.25),1.0)*min(lit.y,1.15));
 vec3 col=mix(needle,snow,smoothstep(0.1,0.95,kind.g));
 col=mix(col,vec3(0.078,0.125,0.19),lit.w);
 float cover=clamp((t.a*lit.z-0.42)*2.2+0.5,0.0,1.0);
 // Keeps the outlines of the foliage where multisampling is unavailable.
 if(cover<0.15)discard;
 gl_FragColor=vec4(col,cover);
}
