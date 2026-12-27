// The picture is built from drawn layers, like an anime cut: a painted sky that slides by, the machine hovering
// in front of it, two enemies far away, and hand-drawn frames for the thrusters and the explosion, played at
// twelve drawings a second. Code only moves the layers and adds light. No shape on screen is made by code,
// apart from the thin line of a far shot. Points are in picture units: x and y divided by the picture's width, y down.
export const IMG = { w: 1672, h: 985 }
const X = (v) => v / IMG.w, V = (x, y) => `vec2(${X(x).toFixed(4)},${X(y).toFixed(4)})`
export const UNIT = { head: X(838), top: X(179), hand: X(744) }
export const BOOM = 12 // drawings in the explosion
export const fragment = `
precision highp float; varying vec2 vUv;
uniform sampler2D sky, robot, flame, boom, foes; uniform vec2 size, off; uniform float scale, t, eyes, flare, blade, gleam, shot, hit, burst, foeA, foeB;
const float A = ${(IMG.w / IMG.h).toFixed(5)}, K = ${(1 / IMG.w).toFixed(8)}; const vec2 EL = ${V(795, 336)}, ER = ${V(880, 336)}, B0 = ${V(530, 684)}, B1 = ${V(1690, 98)}, HITP = ${V(1262, 752)}; const vec3 CYAN = vec3(.16,.95,1.), HOT = vec3(1.,.72,.38);
vec3 skyAt(vec2 u,float slide,float zoom){return texture2D(sky,vec2((u.x*zoom+slide)*1.2187,1.-clamp((u.y*zoom+.008)*1.665,.002,.998))).rgb;}
vec4 over(vec3 c,vec4 l){return vec4(mix(c,l.rgb,l.a),1.);}
// one drawing out of a sheet; p runs 0..1 across it, clear outside
vec4 cell(sampler2D s,vec2 p,float n,vec2 grid){vec2 in_=step(vec2(.004),p)*step(p,vec2(.996));vec2 g=vec2(mod(n,grid.x),floor(n/grid.x));vec4 c=texture2D(s,vec2((g.x+p.x)/grid.x,1.-(g.y+p.y)/grid.y));c.a*=in_.x*in_.y;return c;}
// a thruster flame: leaves the nozzle at o, points along a, len long
vec4 jet(vec2 u,vec2 o,vec2 a,float len,float wide,float n){vec2 e=u-o,q=vec2(dot(e,a),dot(e,vec2(-a.y,a.x)));return cell(flame,vec2(q.x/len*.80+.02,.5+q.y/(len*wide)*.5),n,vec2(3.,2.));}
void main(){
  vec2 u=(vec2(vUv.x,1.-vUv.y)*size-off)/scale; float F=floor(t*12.);
  // the sky slides past; the machine hovers on its own, a little slower than the eye expects
  vec3 c=skyAt(u,t*.0042,1.); vec2 mid=${V(850, 520)}, hover=vec2(.0030*sin(t*.53),.0062*sin(t*.81)+.0020*sin(t*1.7)); float turn=.0075*sin(t*.53+.6),cs=cos(turn),sn=sin(turn); vec2 r=mid+mat2(cs,sn,-sn,cs)*(u-mid-hover);
  // two enemies far away: they circle, and leave when hit
  for(int i=0;i<2;i++){float k=float(i),live=i==0?foeA:foeB;vec2 o=(i==0?HITP:${V(1330, 652)})+vec2(.010*sin(t*.37+k*2.),.006*sin(t*.61+k*3.))+vec2(-.16,.07)*(1.-live)*(1.-live);vec2 q=(u-o)/(.082*mix(.55,1.,live)*(1.-.25*k));vec4 f=cell(foes,vec2(q.x+.5,q.y*1.3333+.5),k,vec2(2.,1.));f.a*=smoothstep(.0,.12,live);c=over(c,f).rgb;}
  // the shot: one thin streak from off screen to the enemy
  {vec2 a=normalize(HITP-${V(1010, 1060)}),o=mix(${V(1010, 1060)},HITP,shot);float z=dot(u-o,a),s=abs(dot(u-o,vec2(-a.y,a.x))),on=step(.001,shot)*step(shot,.999),L=step(-.085,z)*step(z,0.);c=mix(c,vec3(1.,.55,.70),on*L*step(s,.0017*(1.+z/.085)));c=mix(c,vec3(1.,.98,.95),on*L*step(s,.0008*(1.+z/.085)));}
  // the explosion: twelve drawings, on twos, where the enemy was
  if(burst>-.5){vec2 q=(u-HITP-vec2(.0,-.0011*burst))/.165;c=over(c,cell(boom,vec2(q.x+.5,q.y*1.126+.5),burst,vec2(4.,3.))).rgb;}
  // the thrusters: six drawings each, the two sides out of step; they sit behind the armour
  float len=1.+.22*flare; vec4 j; vec2 a1=normalize(vec2(-.93,.40)),a2=normalize(vec2(.80,.60));
  float g=exp(-length(r-${V(560, 610)})*26.)+exp(-length(r-${V(1110, 610)})*26.); c+=vec3(.10,.34,.60)*g*(.32+.05*mod(F,2.));
  j=jet(r,${V(668, 556)},a1,.138*len,.40,mod(F,6.));c=over(c,j).rgb; j=jet(r,${V(1052, 548)},a2,.130*len,.42,mod(F+3.,6.));c=over(c,j).rgb;
  // the machine itself
  vec4 m=(r.x>0.&&r.x<1.&&r.y>0.&&r.y*A<1.)?texture2D(robot,vec2(r.x,1.-r.y*A)):vec4(0.); vec3 b=m.rgb; float lum=dot(b,vec3(.3,.6,.1)), white=smoothstep(.45,.62,lum)*step(abs(b.r-b.b),.22);
  vec2 ab=B1-B0,ba=normalize(ab); float d=length(r-B0-ab*clamp(dot(r-B0,ab)/dot(ab,ab),0.,1.)), bz=dot(r-B0,ba), core=smoothstep(.14,.30,b.b-b.r)*smoothstep(.62,.80,b.g)*step(d,.024)*m.a;
  // light on the armour: the explosion from the right, the blade when it surges, a hard gleam now and then
  b+=b*HOT*hit*.55*smoothstep(.30,.80,r.x)*(1.-core); b+=b*CYAN*(1.-core)*exp(-d*17.)*(.10+.55*blade);
  {float s=r.x*.86+r.y*.5,p=mix(.10,1.25,gleam);b=mix(b,vec3(1.,.995,.97),(step(abs(s-p),.030)+step(abs(s-p+.050),.007))*white*step(.001,gleam)*step(gleam,.999)*.75);}
  // the eyes and the blade keep the painter's shapes; they only get brighter and dimmer
  {vec2 e=r-(EL+ER)*.5;float cy=smoothstep(.10,.30,b.b-b.r)*smoothstep(.45,.65,b.g)*step(length(e),.055);b=mix(b,mix(b*vec3(.40,.50,.56),mix(b,vec3(.95,1.,1.),flare*.8),eyes),cy);}
  b=mix(b,mix(b,vec3(.93,1.,1.),.35+.5*blade),core*(.25*step(.5,fract(F*.5))+.75*blade));
  c=mix(c,b,m.a);
  // glow: a steady rim on the blade that ticks with the drawings, a flash of light from the eyes
  float tick=.90+.10*fract(sin(F*12.9)*437.5); c+=CYAN*(.16*exp(-max(0.,d-.012)*60.)+.05*exp(-max(0.,d-.012)*15.))*tick*(1.+2.6*blade)*smoothstep(-.03,.03,bz)*(1.-core);
  {vec2 e1=(r-EL)*vec2(.6,1.4),e2=(r-ER)*vec2(.6,1.4),e=r-(EL+ER)*.5;c+=CYAN*eyes*(.07+.55*flare)*(exp(-length(e1)*70.)+exp(-length(e2)*70.));c+=vec3(.6,1.,1.)*flare*.55*exp(-abs(e.y)*900.)*exp(-abs(e.x)*11.);}
  gl_FragColor=vec4(c+HOT*hit*.05,1.);
}`
