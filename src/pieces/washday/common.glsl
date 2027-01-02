// Metres. x to the right along the yard, y up, z away from the eye.
uniform mat4 View;
uniform vec3 Eye;
// Toward the mirrors, and their light where nothing is in its way.
uniform vec3 Sun;
uniform vec3 Gold;
// What the sky sheds, and what the lit land overhead does, from the right.
uniform vec3 Blue;
uniform vec3 Arch;
// How a sheet hangs, from left to right: how high its hem, how far that is behind its line, and how
// much farther the cloth goes for each metre up from there. The near one, but where a shadow is thrown.
uniform vec4 Hem;
uniform vec4 Swing;
uniform vec4 Slant;
const float TAU=6.2831853;

float across(vec4 of,float at) {
 at=clamp(at,0.0,1.0)*3.0;
 return at<1.0?mix(of.x,of.y,at):at<2.0?mix(of.y,of.z,at-1.0):mix(of.z,of.w,at-2.0);
}
// How far behind its line the cloth is, at a height and so far along.
float swung(float high,float at) { return across(Swing,at)+across(Slant,at)*(high-across(Hem,at)); }
// How much of the light the near sheet takes from a place on this side of it.
float shaded(vec3 p) {
 float to=LINE.x+LINE.y*p.x-p.z,nears=Sun.z-LINE.y*Sun.x;
 // Where the light comes through is known once it is known how far the cloth has swung there.
 float at=(p.x+Sun.x*to/nears-SPAN.x)/SPAN.y;
 float t=(to+swung(p.y,at))/(nears-across(Slant,at)*Sun.y);
 vec3 h=p+Sun*t;
 float u=h.x-SPAN.x;
 float soft=0.05+0.03*max(t,0.0);
 return smoothstep(-0.03,0.05,t)*smoothstep(-soft,soft,h.y-across(Hem,u/SPAN.y))*(1.0-smoothstep(SPAN.z-soft,SPAN.z+soft,h.y))
  *smoothstep(-soft,soft,u)*smoothstep(-soft,soft,SPAN.y-u);
}
// A film's answer to light: a shoulder for the bright, a toe for the dark.
vec3 film(vec3 c) {
 c=max(c,0.0)*0.62;
 c=clamp(c*(2.51*c+0.03)/(c*(2.43*c+0.59)+0.14),0.0,1.0);
 return pow(c,vec3(1.0/2.2));
}
// Where the lit land overhead is, and how a face is turned to it.
const vec3 ARCHED=vec3(0.713,0.575,-0.402);
float arched(vec3 n) { return max(dot(n,ARCHED),0.0); }
// Far things go over into the air before them.
vec3 hazed(vec3 c,vec3 v,float far) {
 vec3 air=Blue*0.50+Gold*0.13*(0.4+pow(max(dot(v,Sun),0.0),6.0));
 return mix(c,air,1.0-exp(-max(far-20.0,0.0)*0.0012));
}
