// How far off a thing is, as a picture keeps it: sums and half floats tell it finely near by.
float kept(float far) { return far/(far+20.0); }
float unkept(float kept) { return 20.0*kept/max(1.0-kept,0.02); }
// How wide in pixels the lens blurs what is so far off, on a picture so many high.
float blur(float far,vec4 lens,float tall) { return lens.z*abs(far-lens.w)/lens.w/far/lens.y*0.5*tall; }
// Looks spread evenly over a disk: each goes on from the one before by this turn, and the k-th of so many is
// sqrt((k+0.5)/many) out. Each pixel starts from another, or an edge would be seen as many times as it is looked at.
const mat2 TURN=mat2(-0.7373937,0.6754632,-0.6754632,-0.7373937);
vec2 start(vec2 pixel) {
 float turn=6.283*fract(52.9829189*fract(dot(pixel,vec2(0.06711056,0.00583715))));
 return vec2(cos(turn),sin(turn));
}
