#version 100
precision highp float;
uniform vec2 Resolution;
varying vec2 ScreenPosition;
uniform vec3 Center;
uniform mat4 Rotation;
uniform vec4 Planes[20];
uniform int FaceCount;
uniform vec4 FaceAxes[20];
uniform vec4 ChamberMirrors;
uniform float EdgeScale;
uniform float Time;
uniform vec3 Tint;
uniform float WorldHeight;
uniform float Radius;

// The intersection has already selected a face coset. Its chart and the
// face stabilizer's mirrors fold the hit into one Coxeter flag chamber.
vec2 edgeCoordinates(vec3 p, vec3 normal, vec4 axis) {
    vec2 q=vec2(dot(p,axis.xyz),dot(p,cross(normal,axis.xyz)));
    q.y=abs(q.y);
    q-=2.0*min(0.0,dot(q,ChamberMirrors.xy))*ChamberMirrors.xy;
    q.y=abs(q.y);
    q-=2.0*min(0.0,dot(q,ChamberMirrors.zw))*ChamberMirrors.zw;
    q.y=abs(q.y);
    return vec2(q.y,max(0.0,(axis.w-q.x)*EdgeScale))/Radius;
}
float engraving(vec2 uv) {
    float cell=fract(uv.x*7.0)-0.5;
    float band=(uv.y-0.025)*36.0;
    float petal=abs(length(vec2(cell*1.9,band))-0.62);
    float vine=abs(band-0.42*sin(uv.x*43.9823));
    float outline=1.0-smoothstep(0.045,0.12,min(petal,vine));
    float veins=1.0-smoothstep(0.025,0.065,abs(band-0.52*sin(uv.x*87.9646)));
    float inside=1.0-smoothstep(0.46,0.58,length(vec2(cell*1.9,band)));
    return max(outline,veins*inside*0.5);
}
vec3 edgeLight(vec3 p, vec3 normal, vec4 axis, float blur) {
    vec2 uv=edgeCoordinates(p,normal,axis);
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
    vec3 frontNormal=vec3(0.0);
    vec4 frontAxis=vec4(0.0);
    for(int j=0;j<20;j++) {
        if(j<FaceCount) {
            float denom=dot(Planes[j].xyz,ray);
            float gap=Planes[j].w-dot(Planes[j].xyz,origin);
            if(abs(denom)<0.00001) { if(gap<0.0) discard; }
            else {
                float t=gap/denom;
                if(denom<0.0) { if(t>nearT) { nearT=t; frontNormal=Planes[j].xyz; frontAxis=FaceAxes[j]; } }
                else farT=min(farT,t);
            }
        }
    }
    if(nearT>farT || farT<0.0) discard;
    vec3 p=origin+ray*nearT;
    vec3 front=p;
    vec3 light=edgeLight(p,frontNormal,frontAxis,0.0)*0.3;
    p+=ray*0.0002;
    // Cubic mirror rooms form an exact rectangular lattice. Follow a straight
    // ray there, then triangle-wave fold each wall crossing back into the die.
    float halfWidth=Planes[0].w;
    vec3 cubeStart=p;
    vec3 cubeNext=(vec3(halfWidth)-sign(ray)*p)/max(abs(ray),vec3(0.0000001));
    vec3 cubeStride=vec3(2.0*halfWidth)/max(abs(ray),vec3(0.0000001));
    float cubeLast=0.0;
    float weight=0.95;
    float distance=0.0;
    for(int bounce=0;bounce<12;bounce++) {
        float hit=100.0;
        vec3 normal=vec3(0.0);
        vec4 axis=vec4(0.0);
        if(FaceCount==6) {
            vec3 wall=vec3(0.0);
            float crossing;
            if(cubeNext.x<=cubeNext.y && cubeNext.x<=cubeNext.z) {
                crossing=cubeNext.x; cubeNext.x+=cubeStride.x; wall.x=1.0;
                axis=vec4(0.0,1.0,0.0,halfWidth);
            } else if(cubeNext.y<=cubeNext.z) {
                crossing=cubeNext.y; cubeNext.y+=cubeStride.y; wall.y=1.0;
                axis=vec4(1.0,0.0,0.0,halfWidth);
            } else {
                crossing=cubeNext.z; cubeNext.z+=cubeStride.z; wall.z=1.0;
                axis=vec4(1.0,0.0,0.0,halfWidth);
            }
            p=vec3(halfWidth)-abs(mod(cubeStart+ray*crossing+halfWidth,4.0*halfWidth)-2.0*halfWidth);
            normal=wall*sign(p);
            hit=crossing-cubeLast;
            cubeLast=crossing;
        } else {
            for(int j=0;j<20;j++) {
                if(j<FaceCount) {
                    float denom=dot(Planes[j].xyz,ray);
                    if(denom>0.00001) {
                        float t=(Planes[j].w-dot(Planes[j].xyz,p))/denom;
                        if(t<hit) { hit=t; normal=Planes[j].xyz; axis=FaceAxes[j]; }
                    }
                }
            }
            p+=ray*hit;
        }
        distance+=hit/Radius;
        light+=weight*exp(-distance*0.07)*edgeLight(p,normal,axis,float(bounce)*0.0007);
        light+=weight*Tint*0.025*(0.35+0.65*abs(normal.y))*(1.0-exp(-hit*2.0));
        if(FaceCount!=6) {
            ray=reflect(ray,normal);
            p+=ray*0.0002;
        }
        weight*=0.66;
    }
    vec3 color=vec3(1.0)-exp(-light*1.45);
    vec2 uv=edgeCoordinates(front,frontNormal,frontAxis);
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
