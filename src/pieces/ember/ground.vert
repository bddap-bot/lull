attribute vec3 place;
attribute vec3 normal;
attribute float wood;
varying vec3 Around;
varying vec3 World;
varying vec3 Normal;
varying float Wood;
void main() {
 float a=place.x/R,r=R-place.y;
 vec3 across=vec3(cos(a),sin(a),0.0),up=vec3(-sin(a),cos(a),0.0);
 World=vec3(r*sin(a),R-r*cos(a),place.z);
 Normal=across*normal.x+up*normal.y+vec3(0,0,normal.z);
 Around=place;
 Wood=wood;
 gl_Position=seen(World);
}
