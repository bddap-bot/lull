// How much of the sun reaches what each spot of a picture shows, in what the creek leaves of its canvas.
varying vec2 At;
uniform vec4 Lens;
uniform vec3 Eye;
uniform vec3 Right;
uniform vec3 Up;
uniform vec3 Ahead;
uniform vec4 Sway;
uniform highp sampler2D Lit;
void main() {
 vec2 on=(At*2.0-1.0)*Lens.xy;
 float far=unkept(texture2D(Lit,At).a);
 // Far away a little error in depth is as wide as the shadow of a twig.
 gl_FragColor=vec4(0,0,0,dappled(Eye+normalize(Ahead+Right*on.x+Up*on.y)*far,Sway,smoothstep(17.0,40.0,far)));
}
