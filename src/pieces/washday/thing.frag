varying vec3 P;
varying vec3 N;
varying vec3 Tint;
void main() {
 vec3 n=normalize(N),v=normalize(P-Eye);
 float edge=pow(1.0-abs(dot(n,v)),3.0);
 vec3 light=Gold*(0.55*max(dot(n,Sun),0.0)+0.8*edge*max(dot(v,Sun),0.0))+Blue*(0.35+0.35*n.y)+Arch*arched(n);
 gl_FragColor=vec4(film(Tint*light),1.0);
}
