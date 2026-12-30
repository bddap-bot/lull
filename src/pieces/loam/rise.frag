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
uniform vec2 Which; // Which it is, and how much nearer it is than on its picture.
uniform sampler2D Sky;
uniform highp sampler2D Lit;
uniform highp sampler2D Order;
uniform sampler2D Sunny; // How much sun there is on its picture, where its colors are.
uniform highp sampler2D Bare; // The ground it comes out of.
void main() {
 if(From.x<0.0||From.y<0.0||From.x>1.0||From.y>1.0) discard;
 vec2 texel=(floor(From*Size)+0.5)/Size;
 float own=0.0;
 for(int y=-1;y<=1;y++) for(int x=-1;x<=1;x++) own+=1.0-step(0.5,abs(texture2D(Order,texel+vec2(x,y)/Size).a-Which.x));
 own=smoothstep(2.0,7.0,own);
 float far=unkept(texture2D(Lit,texel).a)-Which.y;
 // How far off what is seen is, where this is drawn.
 own*=smoothstep(far-0.8,far-0.7,unkept(texture2D(Bare,To).a));
 if(own<=0.0) discard;
 float sun=0.0;
 for(int k=0;k<5;k++) sun+=texture2D(Sunny,From+(vec2(mod(float(k),3.0),mod(float(k)*2.0,5.0)*0.5)-1.0)*2.5/Size).a;
 gl_FragColor=vec4(texture2D(Sky,From).rgb+texture2D(Lit,From).rgb*sun/5.0,1)*own;
}
