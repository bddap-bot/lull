uniform sampler2D Ripples;
uniform sampler2D Shadow;
uniform sampler2D Mirror;
uniform vec4 Eye;
uniform vec4 MoonSeen;
varying vec3 world;
varying vec4 run;
varying vec4 heading;
varying vec3 wake;
varying vec2 moonward;
float bell(float x){return exp(-x*x);}
// The clock starts over every hour, so whatever moves turns a whole number of times in one.
float turns(float rate){return floor(rate*3600.0+0.5)/3600.0*Eye.w;}
float swing(float rate,float phase){return sin(6.2831853*turns(rate)+phase);}
// The ripple texture carried along by the water, at metres a second across and down the current.
vec4 carried(vec2 p,vec2 speed,vec2 size,float sharp){
 speed/=size;
 return texture2D(Ripples,p/size-vec2(turns(speed.x),turns(speed.y)),sharp);
}
// Ripples standing against a rock and trailing off either side of it, as slopes across and down the
// current, then the churned water behind it and the seams where its wake parts.
vec4 trailing(){
 vec2 at=wake.yx;
 float away=length(at);
 float behind=max(at.y,0.0);
 float ahead=1.0-smoothstep(-0.6,0.5,at.y);
 vec2 slope=at/max(away,0.01)*sin(17.0*(away-1.0)-0.6*swing(0.21,0.0))*exp(-2.6*max(away-1.0,0.0))*ahead*0.34;
 float arm=abs(at.x)-0.95-0.30*behind;
 float trail=smoothstep(-0.6,0.4,at.y)*exp(-0.30*behind);
 slope+=vec2(sign(at.x)*0.9,0.3)*sin(9.0*arm-0.5*swing(0.27,at.y))*bell(arm*1.7)*trail*0.20;
 float churn=bell(at.x/(0.9+0.14*behind))*smoothstep(0.4,1.2,at.y)*exp(-0.22*behind);
 return vec4(slope,churn,bell(arm*3.6)*trail)*wake.z;
}
vec3 skylight(vec3 way){
 float high=0.5+0.5*way.y/length(way.xz)/HALF_VIEW;
 return mix(vec3(0.085,0.139,0.211),vec3(0.008,0.021,0.048),smoothstep(0.3,1.0,high));
}
void main(){
 vec3 toEye=Eye.xyz-world;
 float far=length(toEye);
 toEye/=far;
 vec2 at=run.xy;
 float distant=smoothstep(13.0,34.0,far);
 float moonlit=texture2D(Shadow,moonward,0.5).r*heading.z;
 float light=0.40+0.60*moonlit;
 vec3 tint=mix(vec3(0.27,0.38,0.49),vec3(1.0),moonlit);

 vec4 cells=texture2D(Ripples,at/1.7);
 vec4 grain=texture2D(Ripples,at/0.55);
 float frost=grain.a;
 float inside=run.w+0.16*(cells.b-0.5)+0.05*(grain.b-0.5);
 float crisp=0.012+0.0012*far;
 float ice=smoothstep(-crisp,crisp,inside);

 vec4 stirred=trailing();
 float quick=1.0-smoothstep(-0.45,0.02,run.w);
 // Slicks and foam drawn out along the current.
 vec2 wander=vec2(0.05*sin(at.y*0.7),0.0);
 float slick=carried(at-wander,vec2(0.0,0.27),vec2(1.3,8.0),0.0).b;
 float strand=carried(at-wander,vec2(0.0,0.36),vec2(0.55,4.6),0.0).b;
 vec4 broad=carried(at,vec2(0.0,0.33),vec2(3.1),-0.5);
 vec4 middle=carried(vec2(0.94*at.x+0.34*at.y,0.94*at.y-0.34*at.x),vec2(0.15,0.39),vec2(1.35),0.0);
 vec4 small=carried(vec2(0.98*at.x-0.2*at.y,0.98*at.y+0.2*at.x),vec2(-0.09,0.45),vec2(0.47),0.7);
 float rough=(0.11+0.12*quick+0.5*stirred.z)*(0.35+1.25*mix(slick,0.5,0.7*distant))*(1.0-0.45*distant);
 vec2 slope=((broad.xy-0.5)*1.24+(middle.xy-0.5)*0.60+(small.xy-0.5)*0.20)*rough+stirred.xy;
 vec2 down=heading.xy;
 vec2 across=vec2(down.y,-down.x);
 vec2 tilt=across*slope.x+down*slope.y;
 vec3 n=normalize(vec3(-tilt.x,1.0,-tilt.y));

 vec3 bounced=reflect(-toEye,n);
 bounced.y=abs(bounced.y)+0.01;
 // Ripples too fine to draw blur the picture and run the moon's image together into a column.
 vec3 calmer=reflect(-toEye,normalize(vec3(-0.4*tilt.x,1.0,-0.4*tilt.y)));
 calmer.y=abs(calmer.y);
 vec4 seen=MIRROR*vec4(world+calmer*22.0,1.0);
 vec2 spotted=seen.xy/max(seen.w,0.1);
 // Steep ripples see over the top of the picture, to nothing but sky.
 vec4 shore=texture2D(Mirror,spotted*0.5+0.5,1.5)*(1.0-smoothstep(0.7,1.0,spotted.y));
 float open=1.0-shore.a;
 vec3 aside=normalize(bounced)-MoonSeen.xyz;
 // Low light glances off ripples a long way to either side.
 aside.x*=1.0-0.55*distant;
 float off=length(aside);
 float glint=bell(off/(0.10+0.0075*far))*open;
 vec3 column=calmer-MoonSeen.xyz;
 float path=bell(column.x/0.12)*bell(column.y/0.50)*open;
 vec3 mirrored=(skylight(bounced)+vec3(0.22,0.31,0.40)*exp(-off*4.0))*open+shore.rgb;
 float bend=1.0-max(dot(n,toEye),0.0);
 float fresnel=0.07+0.93*bend*bend*bend*bend;

 float murk=1.0-exp(-(0.75+2.5*distant)*run.z/max(toEye.y,0.35));
 vec3 water=vec3(0.028,0.080,0.112)*(0.55+0.45*light)*murk*(1.0-fresnel)+mirrored*fresnel;
 // The moon's path, soft between its sparks.
 water+=vec3(0.80,0.90,0.95)*(0.37*glint+0.19*path)+vec3(0.22,0.30,0.36)*open*bell(off/0.28)*(0.4+0.6*light)*(1.0-0.3*distant);
 // Faces turned to the moon stand out from the dark ones.
 vec2 toMoon=normalize(MOON.xz);
 float facing=0.85*max(-dot(stirred.xy,vec2(dot(across,toMoon),dot(down,toMoon))),0.0)+0.34*(1.0-0.85*distant)*max(-dot(tilt,toMoon),0.0);
 water+=vec3(0.30,0.40,0.47)*light*facing;
 float foam=smoothstep(0.58,0.74,0.75*strand+0.25*middle.a+0.10*stirred.z+0.16*stirred.w)*(0.15*quick+0.65*stirred.z+0.35*stirred.w)*smoothstep(0.10,0.45,small.a);
 water+=vec3(0.19,0.25,0.29)*foam*light;
 float cover=max(1.0-(1.0-murk)*(1.0-fresnel),max(0.8*glint+0.2*path,0.6*foam));
 // Water stands up a little against a rock, catching light over a dark line.
 float brink=length(wake.xy)-1.0+0.10*(middle.b-0.5);
 water*=1.0-wake.z*(0.45*bell(brink/0.09)+0.35*bell(brink/0.32));
 water+=vec3(0.22,0.30,0.36)*(0.35+0.65*light)*wake.z*bell((brink-0.10)/0.06)*(0.3+1.1*smoothstep(0.35,0.65,small.a));
 // The edge of the ice shades the water beside it.
 water*=1.0-0.45*(1.0-ice)*smoothstep(-0.07,0.0,inside);

 // Small floes, in cells that repeat as the clock does.
 vec2 afloat=at*vec2(1.9,0.9)-vec2(0.06*sin(at.y),turns(0.324));
 vec2 cell=floor(afloat);
 vec2 key=vec2(cell.x,mod(cell.y,1166.0));
 float pick=hash(key);
 vec2 spot=(fract(afloat)-0.5-0.35*(vec2(hash(key+3.0),hash(key+5.0))-0.5))/vec2(1.9,0.9);
 float turn=atan(spot.y,spot.x)+0.8*swing(0.02,pick*40.0);
 float size=(0.018+0.045*hash(key+9.0))*(0.85+0.18*sin(turn*3.0+pick*40.0)+0.10*sin(turn*5.0+pick*90.0));
 float reach=length(spot);
 float floe=step(0.64,pick)*(1.0-smoothstep(size-crisp,size+crisp,reach))*(1.0-smoothstep(-0.10,-0.02,inside))*(1.0-smoothstep(14.0,30.0,far));
 float brim=smoothstep(size*0.55,size,reach);

 float thick=smoothstep(0.02,0.42,inside);
 vec2 swell=(cells.rg-0.5)*0.10+(frost-0.5)*0.05;
 vec3 glance=reflect(-toEye,normalize(vec3(-swell.x,1.0,-swell.y)));
 float sheen=bell(length(glance-MoonSeen.xyz)/0.20)*moonlit;
 float seam=(1.0-smoothstep(0.0,0.030,abs(cells.b-0.52)))*smoothstep(0.03,0.10,inside);
 float bubbles=smoothstep(0.64,0.74,grain.b)*(1.0-thick);
 vec3 plate=mix(vec3(0.135,0.235,0.335),vec3(0.35,0.50,0.635),clamp(0.85*thick+0.7*(frost-0.5)+0.10,0.0,1.0));
 plate+=vec3(0.13,0.16,0.18)*bubbles+vec3(0.07,0.085,0.09)*seam;
 float fringe=1.0-smoothstep(0.012,0.055,inside);
 plate=mix(plate,vec3(0.50,0.63,0.74),fringe*clamp(2.0*frost-0.65,0.0,0.65));
 // Snow has blown onto it from the bank.
 plate=mix(plate,vec3(0.47,0.60,0.74)*(0.8+0.4*frost),smoothstep(0.26,0.46,inside+0.25*(cells.a-0.5)));
 plate=plate*tint+vec3(0.20,0.27,0.31)*sheen;
 // What light reaches beneath the lip comes blue, through the snow.
 plate=mix(plate,vec3(0.030,0.058,0.085)*(0.7+0.6*frost),smoothstep(-0.15,0.7,heading.w));
 float solid=mix(0.55,0.96,max(thick,0.5*fringe));

 vec3 col=mix(water,plate*solid,ice);
 cover=mix(cover,solid,ice);
 float dense=mix(0.65,0.95,brim);
 col=mix(col,mix(vec3(0.40,0.52,0.62),vec3(0.52,0.64,0.73),brim)*tint*dense,floe);
 cover=mix(cover,dense,floe);
 gl_FragColor=vec4(mix(col,HAZE*cover,haze(world.z)),cover);
}
