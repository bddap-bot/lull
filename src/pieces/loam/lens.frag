// What the sun does, and how far off. The lens has mixed the colors, so it mixes the sun on them too,
// and with how far off they are the mist before them. Each pixel looks another way, and a mean of three
// by three, which is how this is to be read, has nothing left of that.
varying vec2 At;
uniform vec4 Lens;
uniform vec2 Size;
uniform highp sampler2D Lit;
uniform sampler2D Stream;
void main() {
 vec2 pixel=floor(At*Size)+0.5,way=start(gl_FragCoord.xy);
 vec2 here=vec2(texture2D(Stream,At).a,texture2D(Lit,pixel/Size).a);
 // Its edge is softer than that of a disk.
 float least=1.5*1.4,own=max(1.5*blur(unkept(here.y),Lens,Size.y),least),reach=max(own,Size.y/180.0);
 // What is nearer covers as much as the lens spreads it over this, and what is not is seen past it.
 vec3 past=vec3(here,1)*0.02,near=vec3(0);
 for(int k=0;k<8;k++) {
  way=TURN*way;
  // Closer together in the middle, where all that is spread a little is, and so each counts for less there.
  float part=(float(k)+0.5)/8.0,off=reach*part*sqrt(part); vec2 at=(floor(pixel+way*off)+0.5)/Size;
  vec3 there=vec3(texture2D(Stream,at).a,texture2D(Lit,at).a,1)*part*part;
  float far=there.y/there.z,nearer=step(far,here.y-0.004);
  float wide=mix(own,max(1.5*blur(unkept(far),Lens,Size.y),least),nearer);
  there*=smoothstep(1.15*wide,0.85*wide,off);
  near+=there*nearer*max(reach*reach/(wide*wide),1.0); past+=there*(1.0-nearer);
 }
 const float ALL=2.65625; // What eight looks count for, all told.
 gl_FragColor=vec4(mix(past.xy/past.z,near.xy/max(near.z,1e-4),min(near.z/ALL,1.0)),0,1);
}
