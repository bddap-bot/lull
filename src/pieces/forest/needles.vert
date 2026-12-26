attribute vec3 position;
attribute vec2 texcoord;
attribute vec3 light;
// How far the crown reaches here and the turns an hour it swings, then the same of the bough.
attribute vec4 sway;
uniform mat4 mvp;
varying vec2 uv;
varying vec4 lit;
varying float reach;
void main(){
 vec3 p=position;
 float wind=gust(p.xz);
 p.xz+=sway.x*swing(wind,turning(sway.y));
 float turn=turning(sway.w);
 // Heavy with snow, a bough answers half a second after its trunk.
 wind=gust(position.xz+0.5*PACE*WIND);
 p.xz+=sway.z*WIND*(0.8*wind*wind+0.3*wind*sin(turn+0.9));
 p.y+=sway.z*(0.48*wind*sin(turn)-0.25*wind*wind);
 gl_Position=mvp*vec4(p,1.0);
 uv=texcoord;
 reach=sway.x;
 lit=vec4(light,haze(position.z));
}
