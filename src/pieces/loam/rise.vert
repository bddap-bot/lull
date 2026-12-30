#version 100
attribute vec2 position;
uniform vec4 Rect; // Where the mushroom stands on its picture,
uniform vec4 Foot; // where its foot is, and how wide and tall it has grown.
varying highp vec2 From;
varying highp vec2 To;
void main() {
 From=mix(Rect.xy,Rect.zw,position*0.5+0.5);
 To=Foot.xy+(From-Foot.xy)*Foot.zw;
 gl_Position=vec4(To*2.0-1.0,0,1);
}
