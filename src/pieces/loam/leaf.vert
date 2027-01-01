#version 100
attribute vec3 position;
attribute vec3 normal;
attribute vec2 on;
uniform vec4 Lens;
uniform vec2 Size;
uniform vec3 Eye;
uniform vec3 Right;
uniform vec3 Up;
uniform vec3 Ahead;
uniform mat4 Placed;
uniform vec4 Seed;
varying highp vec3 At;
varying highp vec3 Faces;
varying highp vec2 On;
void main() {
 vec4 p=Placed*vec4(position,1);
 At=p.xyz; Faces=mat3(Placed[0].xyz,Placed[1].xyz,Placed[2].xyz)*normal; On=on;
 vec3 q=p.xyz-Eye; float far=dot(q,Ahead);
 // The lens blurs what is before or behind where it is sharp.
 vec2 aside=Seed.zw*2.0*Lens.z*(far-Lens.w)/Lens.w;
 gl_Position=vec4((dot(q,Right)+aside.x)/Lens.x,(dot(q,Up)+aside.y)/Lens.y,0.0,far);
 gl_Position.xy+=Seed.zw*3.4*max(1.0,Size.y/1100.0)/Size*gl_Position.w;
}
