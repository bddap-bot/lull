// How hard a gust blows, by how long its front takes from the near sheet: one second to a number.
uniform mat4 Wind;
// Turns so far of three slow wheels, by which whatever sways keeps time.
uniform vec3 Turns;
float blows(float after) {
 float at=clamp(after+EARLY,0.0,14.999);
 float i=floor(at);
 int a=int(i),b=a+1;
 vec4 one=Wind[a/4],two=Wind[b/4];
 a-=a/4*4;b-=b/4*4;
 float x=a==0?one.x:a==1?one.y:a==2?one.z:one.w;
 float y=b==0?two.x:b==1?two.y:b==2?two.z:two.w;
 return mix(x,y,at-i);
}
// Seconds after the near sheet at which a front comes to a place.
float after(vec3 p) { return (dot(p.xz,WAY)-MET)*SLOW; }
// One stem of grass, bent by the wind as it comes by.
attribute vec2 position;
attribute vec4 root;
attribute vec4 kind;
// root: x, z, tall, wide. kind: which way it leans, how far, its own number, how much of a seed head.
vec3 stem(float t,out vec3 along) {
 float own=kind.z;
 vec3 foot=vec3(root.x,0.0,root.y);
 float wind=blows(after(foot)-0.4*own);
 float nods=sin(TAU*(Turns.x+own*7.0))*0.6+sin(TAU*(Turns.y+own*13.0))*0.4;
 float shivers=sin(TAU*(Turns.z+own*29.0+t*0.35));
 float gives=0.55+0.9*fract(own*17.3);
 float bow=wind*gives*(0.115+0.03*nods+0.034*sin(TAU*(Turns.z-0.9*dot(foot.xz,WAY)+own*0.35)))+0.018*nods;
 vec2 lean=vec2(cos(kind.x),sin(kind.x))*kind.y+WAY*bow+vec2(0.9,-0.4)*shivers*wind*0.010;
 float size=length(lean);
 // However far it is blown, it stays as long as it is.
 float over=atan(size*1.25);
 vec2 to=lean/max(size,1e-4);
 float tall=root.z;
 float b=over*t;
 float way=tall*(over>0.02?(1.0-cos(b))/over:0.0),high=tall*(over>0.02?sin(b)/over:t);
 along=vec3(to.x*sin(b),cos(b),to.y*sin(b));
 return foot+vec3(to.x*way,high,to.y*way);
}
// Half as wide as it is there.
float girth(float t) {
 float w=root.w*0.5;
 float leaf=w*(1.0-pow(t,2.2))*(0.55+0.45*smoothstep(0.0,0.25,t));
 float head=smoothstep(0.70,0.80,t)*(1.0-smoothstep(0.90,1.0,t));
 return mix(leaf,w*(0.34+head*3.6),step(0.01,kind.w));
}
