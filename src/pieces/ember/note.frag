precision highp float;
uniform sampler2D Motif;
varying vec2 Along;
varying vec2 At;
varying float Heed;
void main() {
 vec2 q=Along*2.0-1.0;
 if(dot(q,q)>1.0) discard;
 gl_FragColor=vec4(texture2D(Motif,At).rgb,Heed);
}
