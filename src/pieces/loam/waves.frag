// Long waves on shallow running water: its height, how fast that rises, and the foam it carries.
varying vec2 At;
uniform sampler2D State;
uniform sampler2D Flow;
uniform sampler2D Grain;
uniform vec4 Drops;
uniform vec4 Drops1;
uniform vec4 Drops2;
uniform vec4 Drops3;
uniform vec4 Jump;
uniform float Wide;

// Between cells without the softening that taking the mean of two would bring at every step.
vec4 sharp(vec2 at) {
 vec2 p=at*CELLS-0.5,i=floor(p),f=p-i;
 vec2 a=f*(-0.5+f*(1.0-0.5*f)),b=1.0+f*f*(-2.5+1.5*f),c=f*(0.5+f*(2.0-1.5*f)),d=f*f*(-0.5+0.5*f);
 vec2 m=b+c; vec2 lo=(i-0.5)/CELLS,mid=(i+0.5+c/m)/CELLS,hi=(i+2.5)/CELLS;
 vec4 sum=texture2D(State,vec2(mid.x,lo.y))*m.x*a.y+texture2D(State,vec2(lo.x,mid.y))*a.x*m.y
  +texture2D(State,mid)*m.x*m.y+texture2D(State,vec2(hi.x,mid.y))*d.x*m.y+texture2D(State,vec2(mid.x,hi.y))*m.x*d.y;
 return sum/(m.x*a.y+a.x*m.y+m.x*m.y+d.x*m.y+m.x*d.y);
}
float struck(vec4 drop) {
 vec2 r=(At-drop.xy)*vec2(Wide,LONG); float d=dot(r,r)/0.0040;
 return -drop.z*(1.0-d)*exp(-d);
}
void main() {
 vec4 flow=texture2D(Flow,At);
 vec2 cell=vec2(Wide,LONG)/CELLS,e=1.0/CELLS;
 float wet=smoothstep(-0.03,0.02,flow.z)*smoothstep(0.0,0.01,At.y)*(1.0-smoothstep(0.99,1.0,At.y));
 if(Jump.z>0.5) {
  // The water carries its waves on, in a turn of its own: what pushes a cell has to be told from
  // neighbors that have come as far as it has, or waves feed on the difference until all is one step.
  vec2 back=At-vec2(flow.x,-flow.y)/60.0/vec2(Wide,LONG);
  vec4 s=sharp(back);
  s.y+=struck(Drops)+struck(Drops1)+struck(Drops2)+struck(Drops3);
  gl_FragColor=vec4(s.xy*wet,texture2D(State,back).z*wet,1);
  return;
 }
 vec4 s=texture2D(State,At);
 float deep=max(flow.z,0.0);
 // Waves no faster than the cells can carry.
 float sum=0.0,rub=0.0;
 vec2 o=vec2(1,0);
 for(int k=0;k<4;k++) {
  vec2 at=At+o*e;
  float d=max(texture2D(Flow,at).z,0.0);
  float c=GRAVITY*0.5*(d+deep)*step(0.001,min(d,deep));
  float size=o.x!=0.0?cell.x:cell.y;
  vec2 there=texture2D(State,at).xy;
  sum+=min(c,10.0)*(there.x-s.x)/(size*size); rub+=(there.y-s.y)/(size*size);
  o=vec2(-o.y,o.x);
 }
 s.y+=(sum+0.012*rub)*STEP;
 vec4 g=texture2D(Grain,At*CELLS/vec2(256.0)*0.42+Jump.xy);
 vec4 h=texture2D(Grain,At*CELLS/vec2(256.0)*0.17+Jump.yx+0.5);
 s.y+=flow.w*flow.w*(g.x+h.z-1.0)*4.0;
 // Its skin smooths the shortest waves; the banks and the bed take the rest.
 s.y*=1.0-STEP*(0.7+2.0*(1.0-smoothstep(0.0,0.12,deep)));
 s.x+=s.y*STEP;
 s.x*=1.0-STEP*0.25;
 s.x=clamp(s.x,-0.12,0.12);
 s.z+=STEP*(smoothstep(0.45,1.0,flow.w)*(1.5+3.0*g.y)-s.z*(0.9+1.2*g.w));
 s.z=clamp(s.z,0.0,1.5);
 gl_FragColor=vec4(s.xy*wet,s.z*wet,1);
}
