varying vec3 world;
varying float dark;
// Snow in the shade of what walks over it, but for where trees already shade it.
void main(){
 float cover=dark*texture2D(Shadow,shaded(),0.5).r;
 gl_FragColor=vec4(mix(vec3(0.085,0.135,0.205),HAZE,haze(world.z))*cover,cover);
}
