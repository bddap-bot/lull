attribute vec3 position;
attribute vec3 normal;
attribute vec4 stand;
attribute vec3 kind;
varying vec3 Around;
varying vec3 World;
varying vec3 Normal;
varying float Wood;
void main() {
 // kind: height, seed, burnt.
 float turn=kind.y*40.0,s=sin(turn),c=cos(turn);
 vec3 p=vec3(position.x*c-position.z*s,position.y,position.x*s+position.z*c)*kind.x;
 vec3 n=vec3(normal.x*c-normal.z*s,normal.y,normal.x*s+normal.z*c);
 p.x+=p.y*p.y/kind.x*0.05*(sin(kind.y*91.0)+0.35*sin(Flow.w*6.2831853/256.0*40.0+kind.y*30.0));
 float a=stand.x/R;
 vec3 across=vec3(cos(a),sin(a),0.0),up=vec3(-sin(a),cos(a),0.0);
 float r=R-stand.y;
 World=vec3(r*sin(a),R-r*cos(a),stand.z)+across*p.x+up*p.y+vec3(0,0,p.z);
 Normal=across*n.x+up*n.y+vec3(0,0,n.z);
 Around=vec3(stand.x+p.x,p.y/kind.x,stand.z+p.z);
 Wood=2.0+kind.y*0.5+kind.z;
 gl_Position=seen(World);
}
