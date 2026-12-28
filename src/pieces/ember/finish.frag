precision highp float;
varying vec2 At;
uniform sampler2D Painting;
uniform vec2 Texel;
void main() {
 vec2 e=Texel*0.5;
 vec4 a=texture2D(Painting,At+vec2(-e.x,-e.y)),b=texture2D(Painting,At+vec2(e.x,-e.y));
 vec4 c=texture2D(Painting,At+vec2(-e.x,e.y)),d=texture2D(Painting,At+vec2(e.x,e.y));
 vec3 paint=(a.rgb+b.rgb+c.rgb+d.rgb)*0.25;
 vec2 slope=vec2(b.a+d.a-a.a-c.a,c.a+d.a-a.a-b.a);
 vec3 n=normalize(vec3(-slope*0.9,1.0));
 // A lamp high on the left, as over a picture in a dim room.
 vec3 lamp=normalize(vec3(-0.55,0.75,0.75));
 float lit=dot(n,lamp)/lamp.z;
 float value=dot(paint,vec3(0.36,0.46,0.18));
 vec3 color=paint*(1.0+0.34*(lit-1.0));
 color+=vec3(1.0,0.93,0.80)*pow(max(0.0,dot(n,normalize(lamp+vec3(0,0,1)))),60.0)*0.028*(0.35+value);
 // Glaze: thin brown over the darks and the corners.
 vec2 q=At*2.0-1.0;
 float corner=dot(q,q);
 vec3 glaze=mix(vec3(1),vec3(0.90,0.84,0.72),0.55*(1.0-smoothstep(0.1,0.5,value)));
 color*=glaze*(1.0-0.13*corner);
 gl_FragColor=vec4(color,1);
}
