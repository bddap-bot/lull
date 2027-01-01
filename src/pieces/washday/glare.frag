// What a lens makes of the mirrors, and far more of it when nothing is in front of them.
varying vec3 Ray;
void main() {
 float d=distance(normalize(Ray),Sun),seen=1.0-0.75*shaded(Eye);
 gl_FragColor=vec4(Gold*seen*(0.16*exp(-d*5.0)+0.10*exp(-d*1.6)),1.0);
}
