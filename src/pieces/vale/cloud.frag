varying vec2 At;
// Lumps with creases between them.
float lumps(vec3 p,float size) {
 // Leaning, so that no layer of the noise lies level.
 vec3 a=vec3(p.x,p.y+0.55*p.x-0.40*p.z,p.z)/size;
 float k=floor(a.y),f=fract(a.y);
 vec4 low=round_(a.xz+k*37.0),high=round_(a.xz+k*37.0+37.0);
 return abs(2.0*mix(low.x,high.x,f*f*(3.0-2.0*f))-1.0);
}
// How far inside the body of a cloud, before it is worn; and in w the height within it.
float dome(vec3 p,out float h) {
 h=(above(p)-LOW)/(HIGH-LOW);
 if(h<0.0||h>1.0) return 0.0;
 vec2 q=around(p);
 float c=cover(q);
 if(c<0.01) return 0.0;
 // Nearly flat beneath, and a dome above the warmest air.
 h-=(0.13*round_((q-Wind)*2.1+11.0).z+0.09*round_((q-Wind)*5.3+61.0).x)*(1.0-h);
 return h<0.0?0.0:max(0.0,c*1.25-h*h*1.05-0.10*h);
}
float thick(vec3 p) {
 float h,body=dome(p,h);
 if(body<=0.0) return 0.0;
 vec2 q=around(p);
 vec3 a=vec3(q.x-Wind.x*0.92,h*(HIGH-LOW),q.y-Wind.y*0.92);
 float worn=1.0-(lumps(vec3(turned(a.xz,0.4),a.y).xzy,0.36)*0.40+lumps(vec3(turned(a.xz,1.3),a.y).xzy+5.0,0.155)*0.29+lumps(a+9.0,0.067)*0.19+lumps(a+3.0,0.029)*0.12)*1.6;
 return clamp(body*1.6-worn*(0.62+0.30*(1.0-h)*(1.0-h)),0.0,1.0)*smoothstep(0.0,0.05,h)*60.0;
}
void main() {
 vec3 rd=look((At-0.5)*ROOM+0.5),from=vec3(0,Eye.y,Eye.z);
 float near=(LOW-Eye.y)/max(rd.y,0.0001),far=min((HIGH-Eye.y)/max(rd.y,0.0001),near+16.0);
 vec3 sum=vec3(0);
 float clear=1.0;
 if(rd.y>0.012&&near<110.0) {
  float cosine=dot(rd,LIGHT);
  float glow=0.0796*(0.75*0.51/pow(1.49-1.4*cosine,1.5)+0.25*0.91/pow(1.09+0.6*cosine,1.5));
  float stride=(far-near)/80.0,width=stride;
  float t=near+width*grain(gl_FragCoord.xy+0.5).x;
  float empty=0.0;
  for(int i=0;i<300;i++) {
   if(t>far||clear<0.01) break;
   vec3 p=from+rd*t;
   float h;
   if(dome(p,h)<=0.0) {
    empty+=1.0;
    if(empty>8.0) width=stride;
    t+=width;
    continue;
   }
   empty=0.0;
   // Close steps from where the body begins, or thin edges would be hit or missed by chance.
   if(width==stride) { width=min(stride*0.2,0.03);t-=stride*0.9;continue; }
   float d=thick(p);
   if(d<=0.0) { t+=width;continue; }
   float before=0.0,step_=0.05;
   vec3 l=p;
   for(int k=0;k<6;k++) { l+=LIGHT*step_;before+=thick(l)*step_;step_*=1.6; }
   // Light that has been scattered many times goes farther than what comes straight.
   float direct=exp(-before)*glow+0.042*exp(-before*0.17)*(1.0-0.75*exp(-d*0.12));
   vec3 lit=vec3(1.0,0.95,0.87)*direct*2.6+vec3(0.20,0.27,0.38)*(0.30+0.70*h)*0.14+vec3(0.16,0.17,0.13)*(1.0-h)*0.07;
   float gone=exp(-d*width);
   sum+=clear*(1.0-gone)*lit*20.0;
   clear*=gone;
   t+=width;
  }
 }
 sum=sqrt(sum/(1.0+sum))+(grain(gl_FragCoord.xy+77.5).xyz-0.5)/255.0;
 gl_FragColor=vec4(sum,1.0-clear);
}
