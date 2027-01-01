// A corner of the sheet and how wide it hangs; along its line, and what a dot of the picture takes in
// at a metre; metres of cloth across and down, how dense it is, and 1 for the one that was cut.
uniform vec4 Plane;
uniform vec4 Across;
uniform vec4 Cloth;
// Where the light that passes a place crosses the sheet, in shares of it, and how far on that is.
vec3 falls(vec3 p) {
 vec3 side=vec3(Across.z,0.0,-Across.x);
 vec3 h=p-Plane.xyz;
 float t=dot(h,side)/dot(Sun,side);
 h-=Sun*t;
 return vec3(dot(h.xz,Across.xz)/Plane.w,-h.y/Cloth.y,t);
}
// The same on the plate that is kept of its shadows, which has a margin.
vec2 plate(vec2 at) { return at/vec2(1.3,1.5)+vec2(0.115,0.1); }
