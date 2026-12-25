#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec3 light;
uniform mat4 mvp;
varying vec2 uv;
varying vec4 lit;
void main(){
 gl_Position=mvp*vec4(position,1.0);
 uv=texcoord;
 lit=vec4(light,1.0-exp(-pow(abs(position.z-12.0)/64.0,2.0)));
}
