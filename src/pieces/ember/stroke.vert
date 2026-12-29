precision highp float;
attribute vec2 position;
attribute vec4 place;
attribute float brush;
uniform sampler2D Motif;
uniform sampler2D Guide;
uniform sampler2D Before;
uniform sampler2D Soft;
uniform sampler2D Noted;
uniform vec2 Shape;
uniform float Fresh;
varying vec2 Along;
varying vec3 Paint;
varying float Hair;
varying float Load;
varying float Wide;
varying vec2 At;
varying float Heed;
void main() {
 // brush: length in picture heights.
 vec4 want=texture2DLod(Motif,place.xy,0.0);
 // Noted: how this place looked when last painted, and how much heed it still gets.
 vec4 noted=texture2DLod(Noted,place.xy,0.0);
 float moved=smoothstep(0.05,0.16,distance(want.rgb,noted.rgb));
 // Heed runs out stroke by stroke, or a place that no brush gets right would never rest.
 Heed=moved>0.0||Fresh>0.0?1.0:max(noted.a-0.125,0.0);
 want.rgb=mix(want.rgb,texture2DLod(Soft,place.xy,0.0).rgb,smoothstep(0.018,0.05,brush));
 vec4 guide=texture2DLod(Guide,place.xy,0.0);
 vec3 before=texture2DLod(Before,place.xy,0.0).rgb;
 vec3 off=want.rgb-before;
 float wrong=sqrt(dot(off,off))*2.2;
 float long_=brush;
 float broad=smoothstep(0.012,0.07,long_);
 // Broad brushes keep out of busy places and small ones out of empty ones.
 float busy=max(guide.b,guide.a);
 float fits=mix(smoothstep(mix(0.14,0.03,smoothstep(0.004,0.02,long_)),mix(0.42,0.24,smoothstep(0.004,0.010,long_)),busy+wrong*0.5),1.0-smoothstep(0.10,0.42,busy),broad);
 float value=dot(want.rgb,vec3(0.36,0.46,0.18));
 vec2 turn=guide.rg*2.0-1.0;
 float angle=0.5*atan(turn.y,turn.x)+(place.z-0.5)*mix(0.34,0.75,broad);
 float s=sin(angle),c=cos(angle);
 float size=long_*(0.65+0.8*place.w)*mix(1.0,0.72,smoothstep(0.35,0.8,busy));
 float slim=mix(0.27,0.36,broad);
 vec2 p=vec2(position.x,position.y*slim)*size;
 // A wrist turns as it goes.
 p.y+=position.x*position.x*size*0.10*(place.z-0.5);
 p=vec2(c*p.x-s*p.y,s*p.x+c*p.y);
 gl_Position=vec4(place.xy*2.0-1.0+p*Shape*2.0,0,1);
 // Where it would run over something else, a finer brush is wanted.
 vec2 along=vec2(c,s)*size*0.42*Shape,across=vec2(-s,c)*size*slim*0.45*Shape;
 float over=0.0;
 for(int i=0;i<8;i++) {
  vec2 at=place.xy+(i==0?along:(i==1?-along:(i==2?across:(i==3?-across:(i==4?along+across:(i==5?along-across:(i==6?across-along:-along-across)))))));
  vec3 there=texture2DLod(Motif,at,0.0).rgb-want.rgb;
  over=max(over,dot(there,there));
 }
 fits*=1.0-smoothstep(mix(0.002,0.0006,broad),mix(0.012,0.005,broad),over)*smoothstep(0.004,0.016,long_);
 float keep=(wrong*wrong*9.0*max(moved,noted.a)*(1.0-step(0.06,brush))+Fresh)*fits;
 if(fract(place.w*7.13+place.z)>keep) gl_Position=vec4(3,3,0,1);
 At=gl_Position.xy*0.5+0.5;
 Wide=size*slim*8.5;
 Along=position*0.5+0.5;
 Hair=place.z;
 // Lights are laid on thick and darks thin; some of what was there comes up on the brush.
 Load=mix(0.30,1.0,smoothstep(0.12,0.75,value));
 float tint=place.z-0.5;
 vec3 color=mix(want.rgb,before,0.12*step(Fresh,0.0));
 color*=1.0+0.13*tint;
 color+=vec3(0.020,-0.002,-0.020)*(fract(place.z*7.0)-0.5)*(0.4+value*1.6);
 Paint=color;
}
