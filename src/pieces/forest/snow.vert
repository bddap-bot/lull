attribute vec3 position;
attribute vec3 normal;
attribute vec4 cover;
attribute vec4 trail;
uniform mat4 mvp;
varying vec3 world;
varying vec3 up;
varying vec4 kind;
varying vec4 path;
varying vec2 moonward;
void main(){
 gl_Position=mvp*vec4(position,1.0);
 world=position;
 up=normal;
 kind=cover;
 path=trail;
 moonward=(FROM_MOON*vec4(position,1.0)).xy*0.5+0.5;
}
