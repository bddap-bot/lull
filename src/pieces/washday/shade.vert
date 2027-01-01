// The sheet as the light sees it, laid flat on the plane it hangs in.
attribute vec3 position;
void main() { gl_Position=vec4(plate(falls(position).xy)*2.0-1.0,0.0,1.0); }
