precision highp float;
varying vec2 At;
uniform sampler2D Motif;
uniform vec2 Texel;
void main() {
 vec3 sum=vec3(0);float total=0.0;
 for(int y=-2;y<=2;y++) for(int x=-2;x<=2;x++) {
  vec2 k=vec2(float(x),float(y));
  float w=exp(-dot(k,k)*0.3);
  sum+=w*texture2D(Motif,At+k*Texel*0.75).rgb;total+=w;
 }
 gl_FragColor=vec4(sum/total,1);
}
