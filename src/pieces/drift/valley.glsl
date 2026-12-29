#version 100
precision highp float;
varying vec2 pixel;
uniform vec3 View;
uniform sampler2D Cloud;

float cloud(vec2 p) {
    return texture2D(Cloud, fract(p)).r - .5;
}

vec3 balloon(vec3 sky, vec2 q, float radius, float phase) {
    q /= radius;
    if (abs(q.x)>1.1 || abs(q.y) > 2.) return sky;
    float aa = 1. / (View.y * radius);
    float width = 1. - .46 * max(q.y, 0.);
    vec2 hull = vec2(q.x/width, q.y * .79);
    float r = length(hull);
    float arc = asin(clamp(hull.x / sqrt(max(.001,1.-hull.y*hull.y)), -1., 1.));
    float panel = cos(arc * 12.);
    float stripe = smoothstep(-.12,.12,cos(arc*6.+phase));
    vec3 silk = mix(vec3(.79,.19,.11),vec3(1.,.73,.42),stripe);
    float light = .66 - .32*hull.x - .17*hull.y + .06*panel;
    float glow = pow(max(0.,cos(View.z*.37+phase)),18.);
    silk = silk*light + vec3(.88,.34,.09)*glow*smoothstep(-.6,1.2,q.y);
    float d = max(abs(q.x)-.13,abs(q.y-1.56)-.11);
    float wire = max(abs(abs(q.x)-.13)-.018,abs(q.y-1.34)-.18);
    d = min(d,wire);
    vec3 air = sky;
    sky = mix(sky,vec3(.19,.12,.19),1.-smoothstep(-aa,aa,d));
    vec3 fabric = mix(sky,silk,1.-smoothstep(1.-aa,1.+aa,r-.012*panel));
    return mix(air,fabric,.56+.44*smoothstep(.009,.033,radius));
}

void main() {
    vec2 p = (pixel-.5*View.xy)/View.y;
    float span = min(1.,View.x/View.y*.6);
    float t = View.z;
    vec2 sun = vec2(-.29*span,-.065);
    float d = length(p-sun);
    float haze = exp(-3.3*d);
    vec3 peach = vec3(1.,.73,.57);
    vec3 c = mix(vec3(.14,.22,.415),vec3(.95,.65,.63),smoothstep(-.59,.01,p.y));
    float veil = cloud(p*vec2(.24,2.6)-vec2(.001*t,0.));
    c += vec3(.36,.19,.055)*(haze+.45*veil);
    c = mix(c,vec3(1.,.95,.76),1.-smoothstep(.034,.036,d));
    c += vec3(.19,.12,.08)*exp(-18.*d);

    // Each ridge sinks into a separate bank of rolling vapour.
    for (int i=0;i<6;i++) {
        float k = float(i);
        float side = mod(k,2.)*2.-1.;
        float x = p.x + .13*span;
        float slope = max(0.,side*x+.12);
        float rock = cloud(vec2(.61*p.x,.157*k+.07));
        float crest = .056+.086*k - slope*(.21+.036*k) + .16*rock;
        float below = p.y-crest;
        vec3 stone = mix(vec3(.61,.48,.59),vec3(.045,.089,.18),k*.2);
        stone += vec3(.33,.18,.09)*haze;
        float facet = cloud(vec2(.75*p.x+.42*p.y,.4*p.y+.157*k+.07));
        stone += vec3(.105,.084,.085)*(facet-rock);
        c = mix(c,stone,smoothstep(-.001,.001,below));
        vec2 flow = vec2(.52*p.x-.0025*t,2.1*p.y+.29*k);
        float billow = cloud(flow) + .33*cloud(3.1*flow+vec2(.004*t,0.));
        float fog = smoothstep(-.08,.09,p.y-.061-.081*k+.147*billow+.033*sin(.029*t+1.7*k));
        vec3 mist = mix(vec3(.85,.68,.70),vec3(.39,.49,.67),k*.2);
        c = mix(c,mist+.14*billow+peach*.36*haze,fog*.94);
    }
    c = balloon(c,p-vec2(.07*span+.036*sin(.023*t),-.106+.012*cos(.073*t)),.011,4.);
    c = balloon(c,p-vec2(.34*span+.045*sin(.019*t),-.163+.016*sin(.076*t)),.018,2.);
    c = balloon(c,p-vec2(.225*span+.059*sin(.031*t),-.253+.026*cos(.095*t)),.038,.3);
    float grain = fract(52.982*fract(dot(pixel,vec2(.06711,.00584))));
    gl_FragColor = vec4(c+.021*(grain-.5),1.);
}
