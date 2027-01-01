varying vec3 P;
// Metres aside, half as wide as it is, by how much it is out of focus, and how far up.
varying vec4 Shape;
varying vec2 Own;
// How much of the light reaches it, and how rank the grass is there.
varying vec2 Lit;
void main() {
 vec3 along;
 vec3 p=stem(position.y,along);
 float half_=girth(position.y);
 float far=max(length(p-Eye),0.1);
 float blur=far*0.013*abs(1.0/far-1.0/3.3)+far*0.00048;
 float reach=half_+blur;
 vec3 side=normalize(cross(along,p-Eye));
 P=p+side*position.x*reach;
 Shape=vec4(position.x*reach,half_,blur,position.y);
 Own=kind.zw;
 Lit=vec2(1.0-shaded(p),0.5+0.3*sin(root.x*1.9+1.7*sin(root.y*1.1))+0.2*sin(root.y*2.7+root.x*0.8));
 gl_Position=View*vec4(P,1.0);
}
