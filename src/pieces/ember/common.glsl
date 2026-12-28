const vec3 EMBER = vec3(1.0, 0.39, 0.06);
const vec3 MOON = vec3(0.50, 0.74, 0.84);
uniform vec3 Eye;
uniform vec3 Right;
uniform vec3 Up;
uniform vec3 Ahead;
uniform vec2 Lens;
uniform vec4 Flow;
uniform float Blaze;
uniform float Turned;
uniform sampler2D Grain;
vec4 grain(vec2 p) { return texture2D(Grain,p/256.0); }
float fractal(vec2 p) {
 return grain(p).x*0.5+grain(p*2.03+7.0).y*0.25+grain(p*4.1+3.0).z*0.15+grain(p*8.3).w*0.1;
}
vec3 look(vec2 at) {
 vec2 s=(at*2.0-1.0)/Lens;
 return normalize(Ahead+Right*s.x+Up*s.y);
}
// How much of what is seen at a distance is the air before it.
const vec3 HAZE=vec3(0.0085,0.0165,0.0215);
float haze(float far) { return 1.0-exp(-far/6500.0); }
const float NEAR=8.0;
const float FAR=6400.0;
vec4 seen(vec3 at) {
 vec3 d=at-Eye;
 float far=dot(d,Ahead);
 return vec4(dot(d,Right)*Lens.x,dot(d,Up)*Lens.y,(far*(FAR+NEAR)-2.0*FAR*NEAR)/(FAR-NEAR),far);
}
