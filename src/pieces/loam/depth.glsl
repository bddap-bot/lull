// How far off a thing is, as a picture keeps it: sums and half floats tell it finely near by.
float kept(float far) { return far/(far+20.0); }
float unkept(float kept) { return 20.0*kept/max(1.0-kept,0.02); }
// How wide in pixels the lens blurs what is so far off, on a picture so many high.
float blur(float far,vec4 lens,float tall) { return lens.z*abs(far-lens.w)/lens.w/far/lens.y*0.5*tall; }
