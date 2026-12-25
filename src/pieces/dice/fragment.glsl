#version 100
precision highp float;
uniform vec2 Resolution;
varying vec2 ScreenPosition;
uniform vec3 Center;
uniform mat4 Rotation;
uniform vec4 Planes[20];
uniform int FaceCount;
uniform float Time;
uniform vec3 Tint;
uniform float WorldHeight;
uniform float Radius;

vec3 faceNormal(int face) {
    vec3 n=vec3(0.0);
    for(int j=0;j<20;j++) { if(j==face) n=Planes[j].xyz; }
    return n;
}
vec2 edgeCoordinates(vec3 p, int face) {
    float edge=10.0;
    vec3 tangent=vec3(1.0,0.0,0.0);
    vec3 n=faceNormal(face);
    for(int j=0;j<20;j++) {
        if(j<FaceCount && j!=face) {
            float d=abs(Planes[j].w-dot(Planes[j].xyz,p));
            if(d<edge) { edge=d; tangent=normalize(cross(n,Planes[j].xyz)); }
        }
    }
    return vec2(dot(p,tangent),edge)/Radius;
}
float engraving(vec2 uv) {
    float cell=fract(uv.x*7.0)-0.5;
    float band=(uv.y-0.025)*36.0;
    float petal=abs(length(vec2(cell*1.9,band))-0.62);
    float vine=abs(band-0.42*sin(uv.x*43.9823));
    return 1.0-smoothstep(0.045,0.12,min(petal,vine));
}
vec3 edgeLight(vec3 p, int face, float blur) {
    vec2 uv=edgeCoordinates(p,face);
    float grain=0.74+0.18*sin(dot(p,vec3(31.0,23.0,19.0))+sin(dot(p,vec3(17.0,41.0,13.0))));
    float pulse=0.92+0.08*sin(Time+dot(p,vec3(8.0,3.0,5.0)));
    float core=exp(-pow((uv.y-0.012)/(0.0035+blur),2.0));
    float glow=exp(-uv.y*32.0)*0.35;
    float frame=(1.0-smoothstep(0.035,0.055,uv.y))*(0.16+engraving(uv)*0.12);
    return mix(Tint,vec3(1.0),0.3)*grain*pulse*(core*1.9+glow)+Tint*frame;
}
void main() {
    vec2 xy=(vec2(ScreenPosition.x,Resolution.y-ScreenPosition.y)-Resolution*0.5)/Resolution.y*WorldHeight;
    vec3 origin=(Rotation*vec4(vec3(0.0,0.0,6.0)-Center,0.0)).xyz;
    vec3 ray=(Rotation*vec4(normalize(vec3(xy,-6.0)),0.0)).xyz;
    float nearT=-100.0;
    float farT=100.0;
    int entrance=0;
    for(int j=0;j<20;j++) {
        if(j<FaceCount) {
            float denom=dot(Planes[j].xyz,ray);
            float gap=Planes[j].w-dot(Planes[j].xyz,origin);
            if(abs(denom)<0.00001) { if(gap<0.0) discard; }
            else {
                float t=gap/denom;
                if(denom<0.0) { if(t>nearT) { nearT=t; entrance=j; } }
                else farT=min(farT,t);
            }
        }
    }
    if(nearT>farT || farT<0.0) discard;
    vec3 p=origin+ray*nearT;
    vec3 front=p;
    vec3 light=edgeLight(p,entrance,0.0)*0.3;
    p+=ray*0.0002;
    float weight=0.95;
    float distance=0.0;
    for(int bounce=0;bounce<8;bounce++) {
        float hit=100.0;
        vec3 normal=vec3(0.0);
        int face=0;
        for(int j=0;j<20;j++) {
            if(j<FaceCount) {
                float denom=dot(Planes[j].xyz,ray);
                if(denom>0.00001) {
                    float t=(Planes[j].w-dot(Planes[j].xyz,p))/denom;
                    if(t<hit) { hit=t; normal=Planes[j].xyz; face=j; }
                }
            }
        }
        p+=ray*hit;
        distance+=hit/Radius;
        light+=weight*exp(-distance*0.07)*edgeLight(p,face,float(bounce)*0.0007);
        light+=weight*Tint*0.025*(0.35+0.65*abs(normal.y))*(1.0-exp(-hit*2.0));
        ray=reflect(ray,normal);
        p+=ray*0.0002;
        weight*=0.66;
    }
    vec3 color=vec3(1.0)-exp(-light*1.45);
    vec2 uv=edgeCoordinates(front,entrance);
    vec3 frontNormal=faceNormal(entrance);
    vec3 lamp=normalize((Rotation*vec4(0.3,0.7,1.0,0.0)).xyz);
    float metalLight=0.34+0.66*abs(dot(frontNormal,lamp));
    float cut=engraving(uv);
    float rails=exp(-pow((uv.y-0.006)*500.0,2.0))+exp(-pow((uv.y-0.045)*500.0,2.0));
    float bevel=0.5+0.5*cos(clamp(uv.y/0.055,0.0,1.0)*3.14159);
    vec3 gold=mix(vec3(0.60,0.41,0.20),Tint*0.64,0.2);
    vec3 metal=gold*metalLight*(0.65+0.35*bevel)*(1.0-0.78*cut)+rails*vec3(0.42,0.32,0.19);
    color=mix(color,metal,1.0-smoothstep(0.047,0.057,uv.y));
    gl_FragColor=vec4(pow(color,vec3(0.85)),1.0);
}
