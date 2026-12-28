attribute vec3 position;
attribute float shade;
uniform mat4 mvp;
varying vec3 world;
varying float dark;
varying vec4 moonward;
void main(){
 gl_Position=mvp*vec4(position,1.0);
 world=position;
 dark=shade;
 moonward=moonlit(position);
}
