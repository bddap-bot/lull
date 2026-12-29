attribute vec2 position;
uniform vec4 Tile;
varying vec2 At;
void main() {
 // Tile: where it begins and how much it covers.
 At=Tile.xy+(position*0.5+0.5)*Tile.zw;
 gl_Position=vec4(At*2.0-1.0,0,1);
}
