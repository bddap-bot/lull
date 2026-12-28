uniform vec4 Eye;
varying vec3 world;
varying vec3 up;
varying vec3 fur;
void main(){
 vec3 n=normalize(up);
 float moon=texture2D(Shadow,shaded(),1.0).r;
 float facing=max(dot(n,MOON),0.0);
 // The moon behind it lights the tips of the coat along its outline.
 float edge=pow(1.0-abs(dot(n,normalize(Eye.xyz-world))),2.0);
 vec3 col=fur*(vec3(0.42,0.52,0.66)*(0.65+0.35*n.y)+moon*vec3(1.5,1.5,1.4)*facing);
 col+=vec3(0.10,0.12,0.14)*moon*facing*edge;
 gl_FragColor=vec4(mix(col,HAZE,haze(world.z)),1.0);
}
