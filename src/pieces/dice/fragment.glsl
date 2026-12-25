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

vec3 edgeLight(vec3 p, int face) {
    float edge = 10.0;
    for (int j = 0; j < 20; j++) {
        if (j < FaceCount && j != face) edge = min(edge, abs(Planes[j].w-dot(Planes[j].xyz,p)));
    }
    float grain = 0.60 + 0.22*sin(dot(p,vec3(51.0,37.0,29.0))+sin(dot(p,vec3(17.0,41.0,13.0))));
    float pulse = 0.86+0.14*sin(Time+dot(p,vec3(8.0,3.0,5.0)));
    float core = exp(-edge*edge/0.000018);
    float glow = exp(-edge*85.0)*0.20;
    return mix(Tint,vec3(1.0),0.35)*grain*pulse*(core*2.1+glow);
}
void main() {
    vec2 xy = (vec2(ScreenPosition.x,Resolution.y-ScreenPosition.y)-Resolution*0.5)/Resolution.y*WorldHeight;
    vec3 origin = (Rotation*vec4(vec3(xy,8.0)-Center,0.0)).xyz;
    vec3 ray = (Rotation*vec4(0.0,0.0,-1.0,0.0)).xyz;
    float nearT = -100.0;
    float farT = 100.0;
    int entrance = 0;
    for (int j=0;j<20;j++) {
        if (j < FaceCount) {
            float denom=dot(Planes[j].xyz,ray);
            float gap=Planes[j].w-dot(Planes[j].xyz,origin);
            if (abs(denom)<0.00001) { if (gap<0.0) discard; }
            else {
                float t=gap/denom;
                if (denom<0.0) { if(t>nearT) { nearT=t; entrance=j; } }
                else farT=min(farT,t);
            }
        }
    }
    if(nearT>farT || farT<0.0) discard;
    vec3 p=origin+ray*nearT;
    vec3 front=p;
    vec3 light=edgeLight(p,entrance)*0.6;
    p+=ray*0.0002;
    float weight=0.76;
    for(int bounce=0;bounce<7;bounce++) {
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
        light+=weight*edgeLight(p,face);
        if(bounce==0) light+=vec3(0.018,0.035,0.058)*(0.6+0.4*abs(normal.y));
        ray=reflect(ray,normal);
        p+=ray*0.0002;
        weight*=0.73;
    }
    vec3 color=vec3(1.0)-exp(-light*1.5);
    float rim=10.0;
    vec3 tangent=vec3(1.0,0.0,0.0);
    vec3 frontNormal=vec3(0.0);
    for(int j=0;j<20;j++) { if(j==entrance) frontNormal=Planes[j].xyz; }
    for(int j=0;j<20;j++) {
        if(j<FaceCount && j!=entrance) {
            float distanceToEdge=abs(Planes[j].w-dot(Planes[j].xyz,front));
            if(distanceToEdge<rim) {
                rim=distanceToEdge;
                tangent=normalize(cross(frontNormal,Planes[j].xyz));
            }
        }
    }
    float along=dot(front,tangent);
    float scroll=sin(along*115.0+2.4*sin(rim*210.0));
    float incision=smoothstep(0.72,0.95,scroll)*0.64;
    float beads=pow(0.5+0.5*cos(along*230.0),6.0)*exp(-pow((rim-0.012)*400.0,2.0));
    float metalLight=0.30+0.55*abs(dot(frontNormal,normalize(vec3(0.3,0.7,1.0))));
    vec3 metal=mix(vec3(0.32,0.26,0.18),Tint*0.48,0.20)*metalLight*(1.0-incision)+beads*0.22;
    color=mix(color,metal,1.0-smoothstep(0.018,0.031,rim));
    gl_FragColor=vec4(pow(color,vec3(0.85)),1.0);
}
