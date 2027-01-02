// The shadow a stem throws on the sheet before it, soft by how far it has come.
varying vec3 Shape;
void main() {
 vec3 along;
 vec3 p=stem(position.y,along);
 vec3 side=vec3(Across.z,0.0,-Across.x);
 vec3 at=falls(p);
 float leans=side.z/dot(Sun,side);
 at.z=(at.z-swung(p.y,at.x)*leans)/(1.0-across(Slant,at.x)*Sun.y*leans);
 vec3 fall=along-Sun*dot(along,side)/dot(Sun,side);
 vec3 aside=normalize(cross(fall,side));
 float half_=girth(position.y),blur=0.0028+0.007*max(at.z,0.0);
 aside*=position.x*(half_+blur);
 at.xy+=vec2(dot(aside.xz,Across.xz)/Plane.w,-aside.y/Cloth.y);
 Shape=vec3(position.x*(half_+blur),half_,blur);
 // What has come through to this side throws none.
 gl_Position=vec4(plate(at.xy)*2.0-1.0,at.z>0.02?0.0:2.0,1.0);
}
