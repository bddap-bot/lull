// Lengths are in kilometres. x runs along the ring's turn, z along its axis, y up from the ground
// beneath the eye.
uniform sampler2D Country;
uniform sampler2D Grain;
uniform vec3 Eye;
uniform vec3 Right;
uniform vec3 Up;
uniform vec3 Ahead;
uniform vec2 Lens;
// The angle one sample of the picture takes up.
uniform float Pixel;
const vec3 LIGHT=vec3(0.34,0.50,-0.7965);
const vec3 AIR=vec3(0.0058,0.0135,0.0331);
const float AIR_HIGH=8.0;
const float DUST=0.0085;
const float DUST_HIGH=1.3;
// No land stands higher.
const float TOP=6.0;

vec4 grain(vec2 p) { return texture2D(Grain,p/256.0); }
float fractal(vec2 p) {
 return grain(p).x*0.5+grain(p*2.03+7.0).y*0.25+grain(p*4.1+3.0).z*0.15+grain(p*8.3).w*0.1;
}
// Height above the ring's floor: the floor curves up ahead and behind.
float above(vec3 p) { float r=length(vec2(p.x,R-p.y)); return (2.0*R*p.y-p.x*p.x-p.y*p.y)/(R+r); }
vec2 around(vec3 p) { return vec2(R*atan(p.x,R-p.y),p.z); }
float over(vec3 p) { return max(above(p),0.0); }

vec3 look(vec2 at) {
 vec2 s=(at*2.0-1.0)/Lens;
 return normalize(Ahead+Right*s.x+Up*s.y);
}
