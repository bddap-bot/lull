attribute vec3 position;
// Height above the ground, and how readily mist gathers there.
attribute vec2 lie;
uniform mat4 mvp;
varying vec3 world;
varying vec2 rise;
varying vec4 drift;
varying vec4 moonward;
void main(){
 world=position;
 rise=lie;
 float along=position.x*WIND.x+position.z*WIND.y;
 vec2 at=vec2(along-0.55*gusted(),lie.x*2.6+position.z*0.37);
 // Two sizes of the same clouds, the smaller slowly passing the larger.
 drift=vec4(at/vec2(26.0,22.0)-vec2(turns(0.90/26.0,Eye.w),0.0),at/vec2(9.0,11.0)-vec2(turns(1.05/9.0,Eye.w),turns(0.02/11.0,Eye.w)));
 moonward=moonlit(position);
 gl_Position=mvp*vec4(position,1.0);
}
