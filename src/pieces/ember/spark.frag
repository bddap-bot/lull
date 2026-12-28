varying vec2 On;
varying float Glow;
void main() {
 float there=smoothstep(1.0,0.35,length(On));
 vec3 color=mix(vec3(0.72,0.20,0.06),vec3(1.0,0.80,0.42),Glow);
 gl_FragColor=vec4(color,there*smoothstep(0.02,0.4,Glow));
}
