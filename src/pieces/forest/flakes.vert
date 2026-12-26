attribute vec3 place;
attribute vec2 corner;
// Its own chance, and the size of the space its kind fills.
attribute vec2 kind;
uniform mat4 mvp;
varying vec3 world;
varying vec2 disc;
varying float strength;
varying vec4 moonward;
void main(){
 vec3 space=kind.y*vec3(3.0,1.7,1.0);
 float fall=0.36+0.34*kind.x;
 vec3 breeze=vec3(WIND.x*0.30,-fall,WIND.y*0.30)/space;
 vec3 gone=vec3(turns(breeze.x,Eye.w),turns(breeze.y,Eye.w),turns(breeze.z,Eye.w));
 gone.xz+=WIND*gusted()*1.1/space.xz;
 float turn=turning(floor(500.0+600.0*fract(kind.x*7.0))+kind.x*5.0);
 gone+=vec3(0.12*sin(turn),0.03*sin(2.0*turn+1.0),0.12*cos(turn))/space;
 // It stays where it is in the world as the eye drifts, its space repeating around it.
 vec3 middle=Eye.xyz-vec3(0.0,0.0,0.46*space.z);
 vec3 in01=fract(place+gone-middle/space);
 world=middle+(in01-0.5)*space;
 vec3 brink=0.5-abs(in01-0.5);
 float away=length(world-Eye.xyz);
 float size=0.0055+0.006*fract(kind.x*13.0);
 // Out of focus close by, and never too small to draw.
 float wide=max(size*(1.0+0.9/max(away,0.3)),away*0.0017);
 strength=min(size*size*6.0/(wide*wide),1.0)*(kind.y>NEAREST?smoothstep(MISTED,MISTED+1.0,Eye.z-world.z):smoothstep(0.9,2.4,away))*(1.0-0.4*smoothstep(0.004,0.010,wide/away))*smoothstep(0.0,0.08,min(brink.x,min(brink.y,brink.z)));
 wide*=step(0.02,strength);
 disc=corner;
 moonward=moonlit(world);
 gl_Position=mvp*vec4(world+vec3(corner*wide,0.0),1.0);
}
