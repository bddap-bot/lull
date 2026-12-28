varying vec2 At;
uniform sampler2D Motif;
uniform vec2 Texel;
// Samples across and up the motif.
uniform vec2 Grid;
// Doubled, so that opposite ways agree, and never blended before that.
vec2 way(vec2 step_) {
 float own=texture2D(Motif,(floor(At*Grid-0.5+0.01)+0.5+step_)/Grid).a*6.2831853;
 return vec2(cos(own),sin(own));
}
float value(vec2 at) { return dot(texture2D(Motif,at).rgb,vec3(0.36,0.46,0.18)); }
void main() {
 vec2 e=Texel*1.5;
 float a=value(At+vec2(-e.x,-e.y)),b=value(At+vec2(0,-e.y)),c=value(At+vec2(e.x,-e.y));
 float d=value(At+vec2(-e.x,0)),f=value(At+vec2(e.x,0));
 float g=value(At+vec2(-e.x,e.y)),h=value(At+vec2(0,e.y)),i=value(At+vec2(e.x,e.y));
 vec2 grad=vec2(c+2.0*f+i-a-2.0*d-g,g+2.0*h+i-a-2.0*b-c)*0.25;
 float edge=length(grad);
 float far=0.0,here=value(At);
 for(int k=0;k<6;k++) {
  float t=float(k)*3.14159265/3.0;
  far=max(far,abs(value(At+vec2(cos(t),sin(t))*Texel*7.0)-here));
 }
 vec2 flow=(way(vec2(0))+way(vec2(1,0))+way(vec2(0,1))+way(vec2(1)))*0.25;
 // Along the edge is across the slope.
 vec2 rim=vec2(grad.y*grad.y-grad.x*grad.x,-2.0*grad.x*grad.y)/max(edge*edge,0.00001);
 flow=mix(flow,rim,smoothstep(0.05,0.16,edge)*0.8);
 flow/=max(length(flow),0.001);
 gl_FragColor=vec4(flow*0.5+0.5,clamp(edge*3.2,0.0,1.0),clamp(far*3.0,0.0,1.0));
}
