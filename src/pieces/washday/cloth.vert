attribute vec3 position;
attribute vec3 normal;
attribute vec4 place;
varying vec3 P;
varying vec3 N;
varying vec4 Place;
void main() {
 P=position;N=normal;Place=place;
 gl_Position=View*vec4(position,1.0);
}
