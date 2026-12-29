// The low clouds, which drift, and which the land below and the picture above both ask about.
uniform vec2 Wind;
const float LOW=2.1;
const float HIGH=3.5;
// Pictures of the clouds are wider than the window by so much, for the wind to carry them.
const float ROOM=1.16;
vec4 round_(vec2 p) {
 vec2 i=floor(p),f=fract(p);
 return grain(i+f*f*(3.0-2.0*f)+0.5);
}
// Turned, so that no two sizes share the grid they are strewn on, nor it the view.
vec2 turned(vec2 q,float a) { float s=sin(a),c=cos(a); return vec2(c*q.x-s*q.y,s*q.x+c*q.y); }
float cover(vec2 q) {
 q-=Wind;
 // Streets of cumulus, and wide gaps between them.
 float street=round_(q*0.12+90.0).x;
 float c=round_(turned(q,0.6)*0.62+30.0).x*0.58+round_(turned(q,1.1)*1.43+20.0).y*0.28+round_(turned(q,2.0)*3.3+50.0).z*0.14;
 return clamp((c+0.42*(street-0.5)-0.635)*3.3,0.0,1.0);
}
