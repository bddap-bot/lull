uniform vec4 Eye;
// Toward the moon, and seconds into the loop of gusts.
uniform vec4 MoonSeen;
// How hard it blows at a spot, from still to one, gusts reaching what lies downwind later.
float gust(vec2 at){
 return CALM+dot(STRENGTHS,cos(BEATS*(MoonSeen.w-dot(at-HEARD,WIND)/PACE)+PHASES));
}
// How far gusts have carried the air beyond the steady breeze, in seconds of full wind.
float gusted(){return dot(STRENGTHS/BEATS,sin(BEATS*MoonSeen.w+PHASES));}
// A whole number of turns an hour, since the clock starts over every hour, and a starting phase.
float turning(float turns){return 6.2831853*fract(fract(floor(turns)*Eye.w/3600.0)+turns);}
// The way a crown leans and swings, in shares of its reach. Drag grows as the square of the wind.
vec2 swing(float wind,float turn){
 return WIND*(wind*wind+0.50*wind*sin(turn))+vec2(-WIND.y,WIND.x)*0.20*wind*cos(turn);
}
// Where the moonlight falling on a point is found among the shadows, and how far those of the
// highest crowns have swung from where they were drawn. A shadow cannot tell whose it is, so all
// swing at one rate, a little apart from their neighbours.
vec4 moonlit(vec3 at){
 vec2 swung=FURTHEST*(swing(gust(at.xz),turning(1080.0)+0.3*at.x+0.2*at.z)-WIND*CALM*CALM);
 return vec4((FROM_MOON*vec4(at,1.0)).xy*0.5+0.5,(FROM_MOON*vec4(swung.x,0.0,swung.y,0.0)).xy*0.5);
}
