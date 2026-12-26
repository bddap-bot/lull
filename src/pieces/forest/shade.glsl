uniform sampler2D Shadow;
varying vec4 moonward;
// The spot of the shadow map now over this point: a crown's shadow swings, a trunk's foot stays.
vec2 shaded(){
 vec4 held=texture2D(Shadow,moonward.xy,3.5);
 return moonward.xy-moonward.zw*clamp((1.0-held.g)/(1.03-held.r),0.0,1.0);
}
