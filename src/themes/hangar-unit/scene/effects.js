// The live effects on the picture: a giant machine standing in its dock at night. Nothing travels; the eyes
// wake, beacons turn, steam leaves the vents, haze hangs in the lamps, a welder works far behind.
// Everything is placed in picture units: x and y both divided by the picture's width, y down.
export const IMG = { w: 1672, h: 941 }
const X = (v) => v / IMG.w, V = (x, y) => `vec2(${X(x).toFixed(4)},${X(y).toFixed(4)})`
export const UNIT = { head: X(872), top: X(172), eyes: X(276) }
const BEACONS = [[224, 279, 0], [1465, 279, 1.9]], VENTS = [[803, 571, 1], [1101, 588, 2]], LAMPS = [[505, 4], [1185, 2]]
// welding, far behind on the gantries
const WELDS = [[232, 812, 1], [1452, 790, 2]]
export const fragment = `
precision highp float; varying vec2 vUv;
uniform sampler2D photo, mask; uniform vec2 size, off; uniform float scale, t, eyes, flare, steam, alert, weld;
const float A = ${(IMG.w / IMG.h).toFixed(5)}; const vec2 EL = ${V(810, 281)}, ER = ${V(882, 270)}; const vec3 CYAN = vec3(.10,.86,1.), AMBER = vec3(1.,.50,.10), SKY = vec3(.24,.55,.85);
float sq(float v){return v*v;} // pow() of a negative number is undefined in GLSL
float h2(vec2 p){return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5);}
float noise(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h2(i),h2(i+vec2(1,0)),f.x),mix(h2(i+vec2(0,1)),h2(i+vec2(1,1)),f.x),f.y);}
float fbm(vec2 p){float a=.5,s=0.;for(int i=0;i<4;i++){s+=a*noise(p);p=p*2.03+vec2(17.3,9.1);a*=.5;}return s;}
// the cut-out ends at the waist: below it the machine fills the middle of the picture
float cut(vec2 u){float m=(u.x>0.&&u.x<1.&&u.y>0.&&u.y*A<1.)?texture2D(mask,vec2(u.x,1.-u.y*A)).r:0.;return max(m,smoothstep(.43,.47,u.y)*smoothstep(.17,.24,u.x)*smoothstep(.86,.79,u.x));}
// slow dust in a lamp's light: each mote hangs, drifts a little and fades
float dust(vec2 u,float f,float seed){vec2 g=u*f+vec2(sin(t*.05+seed)*.6,-t*.05),c=floor(g),o=.3+.4*vec2(h2(c+seed),h2(c+seed+4.));float l=length(fract(g)-o);return exp(-l*l*900.)*step(.62,h2(c+seed+9.))*(.5+.5*sin(t*(.4+h2(c))+h2(c+2.)*6.3));}
void main(){
  vec2 u=(vec2(vUv.x,1.-vUv.y)*size-off)/scale; vec3 c=texture2D(photo,vec2(u.x,1.-u.y*A)).rgb; float car=cut(u), back=1.-car, lum=dot(c,vec3(.3,.6,.1));
  // the eyes: the photo's own cyan is dimmed to embers and comes up with power; then they spill onto the face
  float face=smoothstep(.075,.05,length(u-(EL+ER)*.5)), cy=smoothstep(.12,.42,c.b-c.r)*face; vec3 off_=c*vec3(.10,.13,.16)+vec3(0.,.02,.03);
  float e1=length((u-EL)*mat2(.985,-.17,.17,.985)*vec2(.55,1.6)), e2=length((u-ER)*mat2(.985,-.17,.17,.985)*vec2(.55,1.6));
  c=mix(c,mix(off_,c*(1.+.9*flare)+flare*.35*cy,eyes),cy);
  float E=eyes*(1.+1.6*flare); c+=CYAN*E*(.34*(exp(-e1*150.)+exp(-e2*150.))+.085*(exp(-length(u-EL)*24.)+exp(-length(u-ER)*24.)))*(.35+lum*1.6+.4*flare);
  vec2 m=u-(EL+ER)*.5; float ax=m.y+m.x*.152; c+=CYAN*flare*eyes*(.95*exp(-abs(ax)*900.)*exp(-abs(m.x)*6.5)+.25*exp(-abs(ax)*170.)*exp(-abs(m.x)*9.));
  // the work lamps high above breathe light into the haze
  float hz=fbm(vec2(u.x*3.6+.5*sin(t*.06),u.y*5.-t*.028)+1.3*fbm(u*2.7+vec2(t*.024,-t*.018)));
  ${LAMPS.map(([x, y]) => `{vec2 q=u-${V(x, y)};float s=q.x/(.022+max(q.y,0.)*.42);c+=SKY*exp(-s*s*1.6)*exp(-max(q.y,0.)*4.6)*(.10+.46*hz*hz)*mix(1.,.45,car);c+=SKY*.22*exp(-length(q)*16.);}`).join('\n  ')}
  // the beacons turn: a lit side comes round, throws amber on the walls, and passes over the armour
  ${BEACONS.map(([x, y, p]) => `{vec2 q=u-${V(x, y)};float a=t*(2.1+1.5*alert)+${p.toFixed(1)},f=pow(max(0.,cos(a)),5.),r=length(q);float d=atan(q.y,q.x),sw=pow(max(0.,cos(d-(sin(a)>0.?0.:3.1416)+.5*cos(a))),22.)*(1.-abs(cos(a)))*1.2;
  c+=AMBER*((.25+1.5*f)*exp(-r*r*16000.)+(.05+.42*f)*exp(-r*34.)+(.02+.12*f)*exp(-r*8.)*(.5+hz))*(1.+.4*alert);c+=AMBER*sw*exp(-r*5.)*smoothstep(0.,.02,r)*(.12+.50*hz*hz)*mix(1.,.5,car)*(1.+.6*alert);c+=AMBER*c*f*exp(-r*5.)*1.1;}`).join('\n  ')}
  // haze low in the dock, warm from the lamps behind the legs
  float lowH=fbm(vec2(u.x*4.4-.5*sin(t*.05),u.y*9.+t*.03)+1.4*fbm(u*3.4-t*.022)); c=mix(c,vec3(.55,.29,.12)*.55,clamp(back*smoothstep(.36,.56,u.y)*smoothstep(.36,.82,lowH)*.50,0.,.6)); c=mix(c,vec3(.07,.15,.24),clamp(back*exp(-sq((u.y-.20)/.09))*smoothstep(.36,.8,hz)*.42,0.,.5));
  // steam from the two chest vents and from the neck: it leaves, opens and thins out where it stands
  ${VENTS.map(([x, y, id]) => `{vec2 q=u-${V(x, y)};float up=-q.y,w=.021+max(up,0.)*.42,n=fbm(vec2(q.x*26.+${id * 7}.,q.y*20.+t*1.25)+1.1*fbm(q*17.+vec2(0.,t*.7)));float s=exp(-sq((q.x${id === 1 ? '+' : '-'}up*.38)/w))*smoothstep(-.022,.012,up)*exp(-max(up,0.)*4.2)*smoothstep(.27,.66,n);c=mix(c,vec3(.62,.72,.80)*(.55+.45*eyes),clamp(s*steam*1.05,0.,.86));float g=exp(-pow(length(q*vec2(1.,.95))/.024,4.));c+=AMBER*g*(.10+.16*(.5+.5*sin(t*1.4+${id}.)))*eyes*(.5+lum*3.);}`).join('\n  ')}
  // welding far behind: short bursts of blue-white, with a few embers that die where they fall
  ${WELDS.map(([x, y, id]) => `{vec2 q=u-${V(x, y)};float on=weld*step(.35,noise(vec2(t*.7,${id * 5}.)))*(.45+.55*step(.4,noise(vec2(t*23.,${id}.)))),r=length(q);c+=vec3(.62,.80,1.)*on*(1.5*exp(-r*r*60000.)+.30*exp(-r*46.)+.07*exp(-r*11.))*back;
  for(int i=0;i<9;i++){float k=float(i),l=fract(t*(.9+.5*h2(vec2(k,${id}.)))+h2(vec2(k,3.))),v=(h2(vec2(k,floor(t*.9+k)))-.5);vec2 s=q-vec2(v*.055*l,-.012*l+.052*l*l);c+=vec3(1.,.66,.28)*on*(1.-l)*exp(-dot(s,s)*900000.)*1.6*back;}}`).join('\n  ')}
  // light creeps along the wet paint; dust hangs in the lamps
  float gl=pow(max(0.,1.-abs(fract(u.x*.9+u.y*.55-t*.021)-.5)*5.),3.); c+=c*gl*car*smoothstep(.22,.6,lum)*.40;
  c+=(SKY*1.1+.25)*(dust(u,26.,1.)+.7*dust(u*1.3+.4,34.,2.)+.5*dust(u*.8+.7,17.,3.))*(.25+.9*hz)*mix(.55,.35,car);
  float vg=smoothstep(1.3,.4,length((vUv-.5)*vec2(1.15,1.05))); gl_FragColor=vec4(c*mix(.68,1.,vg),1.);
}`
