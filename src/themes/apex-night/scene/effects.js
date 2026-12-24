// The live effects on the picture: a parked car, whole, seen from its front corner at a standing person's eye level, engine on, in the rain. Nothing travels; the light
// breathes, fog turns over where it lies, rain falls and rings the puddles, the neon hums.
// Everything is placed in picture units: x and y both divided by the picture's width, y down, so the
// points below are simply "where it is in the photo".
export const IMG = { w: 1672, h: 941 }
const X = (v) => v / IMG.w, V = (x, y) => `vec2(${X(x).toFixed(4)},${X(y).toFixed(4)})`
// the near lamp (it leads the picture), and where the wet road starts
export const CAR = { lamp: X(891), road: X(700) }
// the neon tubes that glow: from, to, red or blue, and a number of its own
const TUBES = [[117, 0, 122, 44, 1, 1], [241, 8, 241, 108, 1, 4], [629, 0, 629, 84, 1, 2], [368, 58, 420, 42, 1, 3], [275, 92, 309, 84, 1, 5], [493, 50, 543, 38, 0, 6], [1376, 32, 1553, 10, 0, 7], [1208, 50, 1278, 44, 0, 8], [1152, 56, 1172, 55, 0, 9]]
// where chrome catches the light now and then
const GLINTS = [[452, 216, 1], [1046, 208, 2], [522, 118, 3], [800, 532, 4], [1482, 480, 5], [612, 520, 6], [690, 610, 7], [262, 362, 8], [1180, 384, 9]]

export const fragment = `
precision highp float; varying vec2 vUv;
uniform sampler2D photo, mask; uniform vec2 size, off; uniform float scale, t, beam, hum;
const float A = ${(IMG.w / IMG.h).toFixed(5)}; const vec2 HL = ${V(891, 462)}, HR = ${V(1420, 421)}; const vec3 WARM = vec3(1.,.83,.58), RED = vec3(1.,.09,.16), BLUE = vec3(.16,.62,1.);
float sq(float v){return v*v;} // pow() of a negative number is undefined in GLSL
float h2(vec2 p){return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5);} float h1(float n){return fract(sin(n*91.345)*47453.5);}
float noise(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h2(i),h2(i+vec2(1,0)),f.x),mix(h2(i+vec2(0,1)),h2(i+vec2(1,1)),f.x),f.y);}
float fbm(vec2 p){float a=.5,s=0.;for(int i=0;i<4;i++){s+=a*noise(p);p=p*2.03+vec2(17.3,9.1);a*=.5;}return s;}
vec3 pic(vec2 u){return texture2D(photo,vec2(u.x,1.-u.y*A)).rgb;}
float cut(vec2 u){return (u.x>0.&&u.x<1.&&u.y>0.&&u.y*A<1.)?texture2D(mask,vec2(u.x,1.-u.y*A)).r:0.;}
float line(vec2 p,vec2 a,vec2 b){vec2 q=p-a,d=b-a;return length(q-d*clamp(dot(q,d)/dot(d,d),0.,1.));}
// a tube's level: steady with a faint hum; one tube at a time stutters when the power dips
float tube(float id){float s=.97+.03*sin(t*(9.+id)+id*4.);float bad=step(.5,hum)*step(abs(id-4.),.5)+.6*step(.5,hum)*step(abs(id-6.),.5);return s*mix(1.,.18+.82*step(.42,noise(vec2(t*17.,id))),min(1.,bad));}
// thin rain, falling almost straight
float rainAt(vec2 u,float f,float seed,float v){float x=(u.x+u.y*.07)*f,c=floor(x),h=h2(vec2(c,seed)),y=fract(u.y*(1.3+h*.6)-t*v*(.8+.4*h)+h*9.);return smoothstep(.13,0.,abs(fract(x)-.5+(h-.5)*.6))*smoothstep(.72,.98,y)*smoothstep(1.,.985,y)*step(.5,h);}
// rings where drops meet the wet road, laid flat in the road's own perspective
vec3 rings(vec2 g,float k){vec2 c=floor(g),f=fract(g)-.5;float a=h2(c+k),n=floor(t*.9+a*7.),p=fract(t*.9+a*7.);vec2 o=(vec2(h2(c+n+k),h2(c+n+k+3.))-.5)*.5;vec2 e=f-o;float r=length(e),w=sin((r-p*.42)*70.)*exp(-abs(r-p*.42)*26.)*(1.-p)*step(.35,h2(c+n+9.));return vec3(e/max(r,.001)*w,w);}
void main(){
  vec2 u=(vec2(vUv.x,1.-vUv.y)*size-off)/scale;
  // a few drops on the lens
  float drop=0.,shine=0.; {vec2 g=u*15.,c=floor(g);float a=h2(c+3.),life=fract(t*.045+a*5.),n=floor(t*.045+a*5.);vec2 o=.25+.5*vec2(h2(c+n),h2(c+n+7.));o.y+=.2*life*life;vec2 e=(fract(g)-o)*vec2(1.,.86);float r=(.05+.09*pow(h2(c+n+2.),2.))*smoothstep(0.,.03,life)*smoothstep(1.,.85,life)*step(.66,h2(c+n+11.)),l=length(e);if(r>.001&&l<r){float k=l/r;drop=smoothstep(1.,.7,k);u-=e/15.*(1.5-.9*k);shine=pow(max(0.,1.-length(e/r-vec2(-.32,-.38))*2.2),2.);}}
  float car=cut(u), back=1.-car, d=max(u.y-.085,.004), edge=.132+.052*smoothstep(.60,.80,u.x), road=smoothstep(edge,edge+.03,u.y)*back;
  // the wet road: rings and a slow shiver in every reflection
  vec2 flat_=vec2((u.x-.55)/d,1./d); vec3 r1=rings(flat_*vec2(5.,4.6),1.)+.7*rings(flat_*vec2(8.,7.4)+5.,2.); float sh=noise(vec2(flat_.x*13.,flat_.y*9.+t*.55))-.5;
  vec2 q=u+road*(vec2(.0016*sh,.0055*sh)*min(1.,d*6.)+r1.xy*.0036*smoothstep(.08,.30,d));
  vec3 c=pow(pic(q),vec3(mix(1.,.80,back*(1.-road)))); /* the street behind, a little more visible */ float lum=dot(c,vec3(.3,.6,.1)), hi=max(c.r,max(c.g,c.b)), lo=min(c.r,min(c.g,c.b)), sat=(hi-lo)/max(hi,.02);
  float red=sat*smoothstep(.0,.25,c.r-c.b)*step(c.g*1.6,c.r), blue=sat*smoothstep(.0,.2,c.b-c.r), warm=smoothstep(.02,.16,c.r-c.b)*(1.-red)*smoothstep(.35,.7,lum/max(hi,.01));
  // the neon and its reflection move together: the big red tube on the right is the one that stutters
  float mid=smoothstep(.100,.118,u.x)*smoothstep(.178,.160,u.x); c*=1.+(red*(mix(tube(1.),tube(4.),mid)-1.)+blue*(tube(6.)-1.))*back;
  c+=c*road*r1.z*2.2+vec3(.10,.12,.16)*road*max(r1.z,0.)*smoothstep(.08,.32,d)*.50;
  // the lamps: glass, halo, a soft lens streak, and what they throw on the road
  float L=1.+beam*.8+.018*sin(t*13.); float rN=length((u-HL)*vec2(1.,.93)), rF=length((u-HR)*vec2(1.25,1.)), glass=max(smoothstep(.0295,.0255,rN),smoothstep(.0290,.0250,rF)); c*=1.-glass*.16*(1.-beam); c+=WARM*glass*(.30*beam)*(.4+1.0*lum); c*=1.+warm*road*(L-1.)*.75;
  // chrome and bonnet around the lamps pick the light up
  c*=1.+car*(1.-glass)*(L-.72)*.9*(exp(-max(0.,rN-.028)*22.)+exp(-max(0.,rF-.027)*24.));
  float fogN=fbm(vec2(u.x*3.4+.5*sin(t*.11),u.y*6.-t*.05)+fbm(u*2.8+t*.04));
  for(int i=0;i<2;i++){vec2 e=u-(i==0?HL:HR);float k=(i==0?1.:.85)*L,g=i==0?.8:.7,r=length(e);c+=WARM*k*((.07+.12*beam)*exp(-r*20./g)+.06*exp(-r*7.));c+=mix(WARM,vec3(1.),.4)*k*g*.12*exp(-abs(e.y+e.x*.01)*420.)*exp(-abs(e.x)*5.);
    // the beam: a wide cone towards us and past the camera, seen only where fog and rain catch it
    vec2 a=normalize(i==0?vec2(.50,.60):vec2(.62,.50));float z=dot(e,a),s=dot(e,vec2(-a.y,a.x)),w=(i==0?.026:.024)+max(z,0.)*.42;c+=WARM*k*smoothstep(.02,.10,z)*exp(-sq(s/w)*1.4)*exp(-z*3.6)*(.03+.40*fogN*fogN)*(.45+.75*beam);}
  // the parking lamps under the bumper breathe with the engine
  {float pk=.5+.5*sin(t*1.7);vec2 e1=u-${V(891, 598)}, e2=u-${V(1413, 540)};c+=vec3(1.,.55,.18)*(.10+.10*pk)*(exp(-dot(e1*vec2(1.,1.9),e1*vec2(1.,1.9))*900.)+.7*exp(-dot(e2,e2)*3200.));}
  // the tubes glow into the wet air
  vec3 G=vec3(0.); ${TUBES.map(([a, b, x, y, r, id]) => `{float z=line(u,${V(a, b)},${V(x, y)});G+=${r ? 'RED' : 'BLUE'}*tube(${id}.)*(.26*exp(-z*70.)+.10*exp(-z*15.));}`).join('')} c+=G*mix(1.,.35,car);
  // fog that stays where it lies and slowly turns over: far down the street, around the wheels, thin in front
  float f1=fbm(vec2(u.x*4.2+.6*sin(t*.07),u.y*11.-t*.035)+1.4*fbm(u*3.+vec2(t*.03,-t*.02))), f2=fbm(vec2(u.x*6.5-.5*sin(t*.09)+3.,u.y*17.+t*.05)+1.2*fbm(u*5.-t*.035));
  float far=exp(-sq((u.y-.128-.03*smoothstep(.6,.85,u.x))/.045)), foot=mix(mix(.300,.415,smoothstep(.15,.39,u.x)),.372,smoothstep(.45,.84,u.x)), low=exp(-sq((u.y-foot)/.034))*smoothstep(.04,.16,u.x)*smoothstep(.98,.86,u.x); vec3 tint=mix(vec3(.46,.13,.20),vec3(.18,.36,.50),smoothstep(.30,.68,u.x))+WARM*.34*L*(exp(-length((u-HL)*vec2(1.,1.))*6.)+exp(-length((u-HR)*vec2(1.,1.))*7.));
  c=mix(c,tint*.85,clamp(back*far*smoothstep(.34,.80,f1)*.55+low*smoothstep(.36,.84,f2)*mix(.55,.22,car),0.,.7));
  // the engine idles: exhaust curls up behind the tail
  {vec2 ex=u-${V(176, 420)};ex.x+=max(0.,-ex.y)*.35;float pf=exp(-sq(ex.x/(.040+.35*max(0.,-ex.y))))*smoothstep(-.115,-.03,ex.y)*smoothstep(.025,-.01,ex.y)*smoothstep(.34,.76,fbm(vec2(ex.x*20.+t*.10,ex.y*20.+t*.50)+fbm(u*9.-t*.1)));c+=vec3(.40,.26,.29)*pf*.55*back;}
  // beads on the paint, and chrome that winks
  vec2 bc=floor(u*vec2(300.,280.)), bf=fract(u*vec2(300.,280.))-.5-.5*(vec2(h2(bc),h2(bc+5.))-.5); c+=mix(vec3(1.),c/max(hi,.05),.4)*car*smoothstep(.10,.34,lum)*exp(-dot(bf,bf)*30.)*pow(max(0.,sin(t*(.8+1.6*h2(bc))+60.*h2(bc+9.))),16.)*.75;
  ${GLINTS.map(([x, y, id]) => `{vec2 e=u-${V(x, y)};float k=pow(max(0.,sin(t*${(0.31 + id * 0.043).toFixed(3)}+${id * 2}.)),26.);c+=k*vec3(1.,.96,.9)*(.9*exp(-length(e)*420.)+.55*exp(-abs(e.x)*1500.)*exp(-abs(e.y)*130.)+.55*exp(-abs(e.y)*1500.)*exp(-abs(e.x)*130.));}`).join('\n  ')}
  // rain, brighter where light finds it
  vec3 li=vec3(.13,.16,.20)+WARM*L*(.95*exp(-length(u-HL)*6.)+.6*exp(-length(u-HR)*8.))+G*1.6; c+=li*(.42*rainAt(u,95.,1.,1.5)+.30*rainAt(u*1.2+.3,150.,2.,1.25)*(1.-.5*car)+.20*rainAt(u*1.4+.7,230.,3.,1.05)*back);
  c=mix(c,c*1.05,drop)+vec3(.8,.88,1.)*shine*drop*.28;
  float vg=smoothstep(1.3,.4,length((vUv-.5)*vec2(1.15,1.05))); gl_FragColor=vec4(c*mix(.66,1.,vg),1.);
}`
