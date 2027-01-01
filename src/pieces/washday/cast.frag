varying vec3 Shape;
void main() {
 float aside=abs(Shape.x),half_=Shape.y,blur=Shape.z;
 float dark=clamp((half_+blur-aside)/(2.0*blur),0.0,1.0)*min(1.0,half_/blur*1.15);
 gl_FragColor=vec4(0.0,dark*0.9,0.0,0.0);
}
