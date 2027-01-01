// A mushroom cut out of its picture and drawn smaller than it stands there, lit by the sun of now.
varying vec2 From;
varying vec2 To;
uniform vec4 Lens;
uniform vec2 Size;
uniform vec3 Eye;
uniform vec3 Right;
uniform vec3 Up;
uniform vec3 Ahead;
uniform vec4 Sway;
uniform vec2 Which; // Which it is, and how far off it begins.
uniform sampler2D Sky;
uniform highp sampler2D Lit;
uniform highp sampler2D Order;
uniform sampler2D Sunny; // How much sun there is on its picture, where its colors are.
uniform highp sampler2D Bare; // The ground it comes out of.
void main() {
 if(From.x<0.0||From.y<0.0||From.x>1.0||From.y>1.0) discard;
 // As much of it as the lens spreads over this.
 float own=0.0,wide=max(1.5,blur(Which.y,Lens,Size.y)); vec2 way=start(gl_FragCoord.xy);
 for(int k=0;k<16;k++) {
  way=TURN*way;
  own+=1.0-step(0.5,abs(texture2D(Order,(floor(From*Size+way*(sqrt((float(k)+0.5)/16.0)*wide))+0.5)/Size).a-Which.x));
 }
 // And no more where the ground is before it, which is less surely told where it is blurred.
 float slack=0.3+0.25*abs(Which.y-Lens.w);
 own=min(1.0,own/9.0)*smoothstep(-slack,-0.7*slack,unkept(texture2D(Bare,To).a)-Which.y);
 if(own<=0.0) discard;
 float sun=0.0;
 for(int k=0;k<5;k++) sun+=texture2D(Sunny,From+(vec2(mod(float(k),3.0),mod(float(k)*2.0,5.0)*0.5)-1.0)*2.5/Size).a;
 gl_FragColor=vec4(texture2D(Sky,From).rgb+texture2D(Lit,From).rgb*sun/5.0,1)*own;
}
