attribute vec3 position;
attribute vec3 normal;
attribute vec3 tint;
uniform mat4 mvp;
varying vec3 world;
varying vec3 up;
varying vec3 fur;
varying vec4 moonward;
void main(){
 gl_Position=mvp*vec4(position,1.0);
 world=position;
 up=normal;
 fur=tint;
 moonward=moonlit(position);
}
