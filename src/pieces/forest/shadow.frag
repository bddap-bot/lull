uniform sampler2D Atlas;
varying vec2 uv;
varying vec4 lit;
varying float reach;
// The moonlight that passes, and in green how far what stops it sways.
void main(){
 float a=texture2D(Atlas,uv).a;
 gl_FragColor=vec4(1.0-a,1.0-a*min(reach/FURTHEST,1.0),1.0-a,1.0);
}
