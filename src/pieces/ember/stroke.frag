precision highp float;
uniform sampler2D Bristles;
uniform sampler2D Weave;
varying vec2 Along;
varying vec3 Paint;
varying float Hair;
varying float Load;
varying float Wide;
void main() {
 vec4 hairs=texture2D(Bristles,vec2(Along.x*0.42+Hair*0.55,Along.y*Wide+fract(Hair*61.0)));
 float hair=Hair<0.25?hairs.x:(Hair<0.5?hairs.y:(Hair<0.75?hairs.z:hairs.w));
 float side=1.0-abs(Along.y*2.0-1.0);
 float round_=(1.0-side)*(1.0-side);
 float ends=smoothstep(0.0,0.10,Along.x-0.10*round_-0.10*(hair-0.3))*smoothstep(1.0,0.76,Along.x+0.16*round_+0.22*(hair-0.3));
 float body=smoothstep(0.0,0.34,side+0.30*(hair-0.5))*ends;
 // Paint runs out along the stroke, and then only the threads that stand up take any.
 float left=body*(1.25-0.85*Along.x*Along.x*(1.4-Load))+0.55*(hair-0.5);
 float thread=texture2D(Weave,gl_FragCoord.xy/256.0).x;
 if(left<0.22+0.40*thread) discard;
 float ridge=0.45+0.75*(hair-0.5)+0.32*smoothstep(0.42,0.06,side)*step(0.02,side);
 gl_FragColor=vec4(Paint*(1.0+(hair-0.5)*(0.16+0.9*Wide)),clamp(ridge*Load+0.10*thread,0.0,1.0));
}
