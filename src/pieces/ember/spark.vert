attribute vec2 position;
attribute vec4 spark;
varying vec2 On;
varying float Glow;
void main() {
 vec3 d=spark.xyz-Eye;
 float far=dot(d,Ahead);
 float size=0.85+0.5*spark.w;
 vec2 at=vec2(dot(d,Right)+position.x*size,dot(d,Up)+position.y*size);
 gl_Position=vec4(at*Lens,0.0,far);
 On=position;
 Glow=spark.w;
}
