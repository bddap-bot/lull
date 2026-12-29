precision highp float;
varying vec2 At;
uniform sampler2D Painting;
uniform vec2 Texel;
uniform sampler2D Incident;
uniform float HDR;

vec3 pq(vec3 nits) {
 vec3 p=pow(nits/10000.0,vec3(2610.0/16384.0));
 return pow((0.8359375+18.8515625*p)/(1.0+18.6875*p),vec3(2523.0/32.0));
}
vec3 illuminate(vec3 paint) {
 // Linear sRGB to BT.2020. The paint stays near diffuse white (203 cd/m²).
 mat3 wide=mat3(0.6274,0.0691,0.0164, 0.3293,0.9195,0.0880, 0.0433,0.0114,0.8956);
 vec3 linear=pow(max(paint,vec3(0)),vec3(2.2));
 vec3 paper=wide*linear*mix(0.82,1.0,smoothstep(0.06,0.55,paint.g));
 vec3 stored=texture2D(Incident,At).rgb;
 vec3 light=2.0*stored*stored;
 float peak=max(light.r,max(light.g,light.b));
 float warm=smoothstep(0.15,0.65,light.r-light.g);
 vec3 hue=mix(wide*light,light,0.48*warm)/max(peak,0.001);
 float relief=0.5+0.5*clamp(max(paint.r,paint.g),0.0,1.0);
 float glow=3.6*(1.0-exp(-1.6*max(peak-0.24,0.0)));
 float noise=fract(52.982*fract(dot(gl_FragCoord.xy,vec2(0.06711,0.00584))));
 return pq(203.0*(paper+hue*glow*relief))+(noise-0.5)/255.0;
}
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
 gl_FragColor=vec4(HDR>0.5?illuminate(color):color,1);
}
