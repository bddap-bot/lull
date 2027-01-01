attribute vec2 position;
uniform mat4 Back;
uniform vec3 Eye;
varying vec3 Ray;
void main() {
 vec4 far=Back*vec4(position,1.0,1.0);
 Ray=far.xyz/far.w-Eye;
 gl_Position=vec4(position,1.0,1.0);
}
