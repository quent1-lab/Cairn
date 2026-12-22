// Les arbres, buissons et rochers du globe, près du sol (ARB). Les plantes sont des dessins tournés vers l'œil, éclairés point
// par point ; les rochers, des volumes à facettes, qui ne tournent pas avec la vue et restent plantés dans la pente.
// Leur place vient de `crates/client/src/objets.rs`, tuile par tuile, par les fils de fond.
import { PLANCHE } from './planche.js';
export const NIVEAU = 10; // la tuile d'objets : 470 m de côté au plus
const BLOCS = 3, OCTETS = 48, ENTETE = 24 + 4 * (2 * BLOCS * BLOCS + 1);

const COMMUN = teinte => `#version 300 es
precision highp float;precision highp int;
uniform mat4 uVP;uniform vec3 uOrig,uZenith,uSoleil,uLum,uDroite,uDresse,uCible;uniform float uSeuil,uMetre;
${teinte}
// La taille d'un objet, de 0 (caché) à 1 : il rapetisse quand il devient trop petit, le sol prenant le relais avec son grain de
// houppiers, et au bord du couloir dégagé entre l'œil et ce qu'on regarde, de près seulement. Jamais d'un coup : un arbre qui
// s'allume et s'éteint scintille. Repère : l'œil à l'origine, en mètres.
float taille(vec3 p,float h,float r){float l=uSeuil*h/14.*(.8+.4*r),t=1.-smoothstep(l*.85,l,length(p));if(t<=0.||h<=3.)return t;
  vec3 e=-uCible+uZenith*dot(uCible,uZenith),w=p-uCible;w-=uZenith*dot(w,uZenith);float D=length(e),s=dot(w,e)/max(D*D,1.);
  if(D>380.)return t;float b=5.+.07*D+h*.25,c=(1.-smoothstep(b*.8,b*1.35,length(w-e*s)))*smoothstep(.05,.2,s)*(1.-smoothstep(1.1,1.25,s))*(1.-smoothstep(260.,380.,D));return t*(1.-c);}
vec3 air(vec3 c,float d){float e=asin(clamp(dot(uZenith,uSoleil),-1.,1.))*57.29578;vec3 t=teinte(e);return mix(c*t,vec3(.42,.52,.62)*t,(1.-exp(-d/260000.))*.45);}
vec3 ton(vec3 c,float l){return mix(c*vec3(.56,.64,.70),c*vec3(1.30,1.25,1.05),clamp(l,0.,1.));}
`;
const ENTREE = `layout(location=1) in vec4 aP;layout(location=2) in vec4 aI;layout(location=3) in vec3 aS;
`;
const COULEURS = `const vec3 FEU[8]=vec3[8](vec3(.29,.50,.27),vec3(.27,.46,.28),vec3(.50,.62,.30),vec3(.23,.45,.24),vec3(.35,.57,.26),vec3(.52,.45,.37),vec3(.32,.52,.29),vec3(.20,.39,.26));
vec3 couleur(int k,int v,float r){vec3 c=k==0?FEU[v]:k==1?mix(vec3(.14,.29,.22),vec3(.19,.35,.24),float(v%4)/3.):k==2?vec3(.24,.50,.25):k==3?(v==6?vec3(.45,.58,.27):v==3?vec3(.24,.40,.22):vec3(.34,.50,.27)):k==5?mix(vec3(.44,.53,.24),vec3(.36,.49,.24),float(v%3)/2.):v%3==0?vec3(.51,.52,.54):v%3==1?vec3(.53,.51,.47):vec3(.46,.50,.46);
  float t=fract(r*3.1)-.5;return c*(.9+.2*fract(r*13.7))*vec3(1.+t*.14,1.,1.-t*.12);}
`;

export function objets(gl, programme, teinte) {
  const commun = COMMUN(teinte);
  const plante = programme(commun + ENTREE + COULEURS + `out vec2 vUV;out vec3 vP,vC;flat out ivec2 vK;flat out vec2 vR;
void main(){vec3 p=uOrig+aP.xyz;float h=aP.w*taille(p,aP.w,aI.z);if(h<.3*aP.w){gl_Position=vec4(2.);return;}
  vK=ivec2(aI.xy);if(vK.x==3)h*=3.;vec2 c=vec2(gl_VertexID&1,gl_VertexID>>1);
  vP=p-uZenith*(.02*h+.1)+uDroite*(c.x-.5)*h*2./3.+uDresse*c.y*h;gl_Position=uVP*vec4(vP*uMetre,1.);
  vR=vec2(aI.z,aI.w<.5?-1.:1.);vUV=(vec2(aI.xy)+clamp(vec2(aI.w<.5?1.-c.x:c.x,1.-c.y),.004,.996))/vec2(6.,8.);vC=couleur(vK.x,vK.y,aI.z);}`,
  commun + `uniform sampler2D uPlanche;in vec2 vUV;in vec3 vP,vC;flat in ivec2 vK;flat in vec2 vR;out vec4 o;
void main(){vec4 t=texture(uPlanche,vUV);if(t.a<.5)discard;
  vec2 n=(t.rg/t.a-.5)*2.;n.x*=vR.y;vec3 N=normalize(uDroite*n.x+uZenith*n.y-normalize(vP)*sqrt(max(.12,1.-dot(n,n))));
  float l=dot(N,uLum)*.5+.5;l=l*l*1.25+.12*n.y;l=mix(l,floor(l*6.+.5)/6.,.75);
  vec3 c=vK.x!=3&&t.b>.5?(vK.x==0&&vK.y==2?vec3(.62,.61,.58):vec3(.38,.29,.20)):vC;
  if(vK.x==3&&t.b>.3)c=vR.x<.35?vec3(.80,.28,.24):vR.x<.7?vec3(.92,.90,.80):vec3(.88,.75,.30);
  o=vec4(air(ton(c,l),length(vP)),1.);}`);
  const rocher = programme(commun + `layout(location=0) in vec3 aV;
` + ENTREE + COULEURS + `out vec3 vP;flat out vec3 vC;flat out float vG;
void main(){vec3 p=uOrig+aP.xyz;float h=aP.w*taille(p,aP.w,aI.z);if(h<.3*aP.w){gl_Position=vec4(2.);return;}
  // Un repère du lieu, tourné au hasard : le rocher garde son orientation dans le monde.
  float a=aI.w*6.2832;vec3 e=normalize(cross(vec3(.123,.456,.881),uZenith)),n=cross(uZenith,e),x=e*cos(a)+n*sin(a),y=n*cos(a)-e*sin(a);
  vec3 f=vec3(.82+.36*fract(aI.z*7.),.8+.5*fract(aI.z*5.),.82+.36*fract(aI.z*11.))*h,v=aV*f;
  vP=p+x*v.x+uZenith*(v.y-.12*h)+y*v.z;vG=aI.z;vC=couleur(4,int(aI.y),aI.z);gl_Position=uVP*vec4(vP*uMetre,1.);}`,
  commun + `in vec3 vP;flat in vec3 vC;flat in float vG;out vec4 o;
void main(){vec3 N=normalize(cross(dFdx(vP),dFdy(vP)));if(dot(N,vP)>0.)N=-N;
  float l=dot(N,uLum)*.5+.5;l=floor(clamp(l*l*1.2+.1*dot(N,uZenith),0.,1.)*7.+.5)/7.;
  // Un peu de mousse sur le dessus de certains.
  vec3 c=fract(vG*17.)<.4&&dot(N,uZenith)>.72?mix(vC,vec3(.34,.44,.24),.6):vC;o=vec4(air(ton(c,l),length(vP)),1.);}`);
  const ombre = programme(commun + ENTREE + `out vec2 q;
void main(){vec3 p=uOrig+aP.xyz;float h=aP.w*taille(p,aP.w,aI.z),z=dot(uSoleil,uZenith);if(z<.03||h<.3*aP.w){gl_Position=vec4(2.);return;}
  q=vec2(gl_VertexID&1,gl_VertexID>>1)*2.-1.;int k=int(aI.x);
  float r=h*(k==0?.3:k==1?.2:k==2?.3:k==3?.5:k==4?.55:.52);vec3 s=uZenith*z-uSoleil;float L=min(h*(k==3||k==4?.5:.75)*length(s)/z,h*1.6);
  // Couchée dans le plan du sol, un peu ramenée vers l'œil pour ne pas s'y enfoncer.
  s-=aS*dot(s,uZenith)/max(dot(aS,uZenith),.3);s-=aS*dot(s,aS);s=length(s)>1e-3?normalize(s):normalize(cross(aS,uDroite));
  vec3 v=p+s*(L*.5+q.x*(L*.5+r*.8))+cross(aS,s)*q.y*r+aS*.1;gl_Position=uVP*vec4(v*(1.-min(.03,.8/length(v)))*uMetre,1.);}`,
  commun + `in vec2 q;out vec4 o;void main(){if(dot(q,q)>1.)discard;o=vec4(.03,.06,.10,.34*clamp(dot(uSoleil,uZenith)*5.,0.,1.));}`);

  // Le rocher : un icosaèdre cabossé, de hauteur 1.
  const F = (1 + Math.sqrt(5)) / 2, S = [[-1, F, 0], [1, F, 0], [-1, -F, 0], [1, -F, 0], [0, -1, F], [0, 1, F], [0, -1, -F], [0, 1, -F], [F, 0, -1], [F, 0, 1], [-F, 0, -1], [-F, 0, 1]]
    .map((p, i) => { const k = (1 + ((i * 37 % 12) / 11 - .5) * .5) / Math.hypot(1, F); return [p[0] * .75 * k, .35 + p[1] * .65 * k, p[2] * .6 * k]; });
  const V = new Float32Array([0, 11, 5, 0, 5, 1, 0, 1, 7, 0, 7, 10, 0, 10, 11, 1, 5, 9, 5, 11, 4, 11, 10, 2, 10, 7, 6, 7, 1, 8, 3, 9, 4, 3, 4, 2, 3, 2, 6, 3, 6, 8, 3, 8, 9, 4, 9, 5, 2, 4, 11, 6, 2, 10, 8, 6, 7, 9, 8, 1].flatMap(i => S[i]));
  const forme = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, forme); gl.bufferData(gl.ARRAY_BUFFER, V, gl.STATIC_DRAW);
  const reseau = volume => {
    const x = gl.createVertexArray(); gl.bindVertexArray(x);
    if (volume) { gl.bindBuffer(gl.ARRAY_BUFFER, forme); gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 12, 0); }
    for (const k of [1, 2, 3]) { gl.enableVertexAttribArray(k); gl.vertexAttribDivisor(k, 1); }
    return x;
  };
  const vPlat = reseau(false), vVolume = reseau(true); gl.bindVertexArray(null);
  const pointer = (t, n) => { gl.bindBuffer(gl.ARRAY_BUFFER, t.tampon); for (const [k, c] of [[1, 4], [2, 4], [3, 3]]) gl.vertexAttribPointer(k, c, gl.FLOAT, false, OCTETS, n * OCTETS + (k - 1) * 16); };
  let planche = null;
  // Dans chaque groupe, les objets visibles de plus loin d'abord : à une distance donnée, on n'en dessine que le début.
  const portee = (v, k) => v[k * 12 + 3] / 14 * (.8 + .4 * v[k * 12 + 6]);
  function ranger(v, t) {
    const out = new Float32Array(v.length); t.portees = new Float32Array(v.length / 12);
    for (let g = 0; g + 1 < t.debuts.length; g++) {
      const a = t.debuts[g], z = t.debuts[g + 1], o = Array.from({ length: z - a }, (_, k) => a + k).sort((x, y) => portee(v, y) - portee(v, x));
      o.forEach((k, q) => { out.set(v.subarray(k * 12, k * 12 + 12), (a + q) * 12); t.portees[a + q] = portee(v, k); });
    }
    return out;
  }
  const jusque = (t, a, z, p) => { while (a < z) { const m = (a + z) >> 1; if (t.portees[m] > p) a = m + 1; else z = m; } return a; };
  return {
    pret: () => !!planche,
    planche(brut) {
      planche = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, planche); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, PLANCHE.l, PLANCHE.h, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(brut)); gl.generateMipmap(gl.TEXTURE_2D);
      for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.NEAREST_MIPMAP_NEAREST], [gl.TEXTURE_MAG_FILTER, gl.NEAREST], [gl.TEXTURE_MAX_LEVEL, 4], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) gl.texParameteri(gl.TEXTURE_2D, k, v);
    },
    /// Une tuile d'objets reçue : ses groupes, la sphère qui enferme chaque bloc (depuis l'origine de la tuile, en mètres).
    batir(t) {
      const d = new DataView(t.brut); t.origine = [0, 8, 16].map(k => d.getFloat64(k, true));
      t.debuts = new Uint32Array(t.brut, 24, 2 * BLOCS * BLOCS + 1).slice(); const v = ranger(new Float32Array(t.brut, ENTETE), t);
      t.tampon = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, t.tampon); gl.bufferData(gl.ARRAY_BUFFER, v, gl.STATIC_DRAW);
      t.blocs = [];
      for (let b = 0; b < BLOCS * BLOCS; b++) {
        const [a, m, z] = [0, 1, 2].map(k => t.debuts[2 * b + k]); if (a === z) continue;
        const lo = [1e9, 1e9, 1e9], hi = [-1e9, -1e9, -1e9]; for (let k = a; k < z; k++) for (let c = 0; c < 3; c++) { const x = v[k * 12 + c]; if (x < lo[c]) lo[c] = x; if (x > hi[c]) hi[c] = x; }
        t.blocs.push({ a, m, z, c: lo.map((x, k) => (x + hi[k]) / 2), r: Math.hypot(...lo.map((x, k) => hi[k] - x)) / 2 + 28 });
      }
      t.brut = null; t.etat = 3;
    },
    jeter(t) { gl.deleteBuffer(t.tampon); },
    /// Dessine les tuiles : `v` porte la caméra (œil en mètres), la lumière et la projection. Rend le nombre de triangles.
    dessiner(tuiles, v) {
      const vus = [];
      for (const t of tuiles) {
        const o = t.origine.map((x, k) => x - v.oeil[k]);
        for (const b of t.blocs) {
          const c = b.c.map((x, k) => x + o[k]), p = a => c[0] * a[0] + c[1] * a[1] + c[2] * a[2], z = p(v.F), d = Math.hypot(...c);
          if (d - b.r > v.seuil * 2.3 || z < -b.r || Math.abs(p(v.R)) > z * v.tx + b.r * Math.hypot(1, v.tx) || Math.abs(p(v.U)) > z * v.ty + b.r * Math.hypot(1, v.ty)) continue;
          const p1 = (d - b.r) / v.seuil, np = jusque(t, b.a, b.m, p1) - b.a, nr = jusque(t, b.m, b.z, p1) - b.m;
          if (np + nr) vus.push({ t, b, o, d, np, nr });
        }
      }
      vus.sort((a, b) => a.d - b.d); let n = 0;
      const poser = (g, reseau, f) => {
        gl.useProgram(g.p); gl.bindVertexArray(reseau); const u = g.u;
        gl.uniformMatrix4fv(u.uVP, false, v.vp); for (const [k, x] of [['uZenith', v.zenith], ['uSoleil', v.soleil], ['uLum', v.lumiere], ['uDroite', v.R], ['uDresse', v.dresse], ['uCible', v.cible]]) if (u[k]) gl.uniform3fv(u[k], x);
        gl.uniform1f(u.uSeuil, v.seuil); gl.uniform1f(u.uMetre, v.metre); if (u.uPlanche) gl.uniform1i(u.uPlanche, 0);
        for (const x of vus) { gl.uniform3fv(u.uOrig, x.o); f(x.t, x.b, x.np, x.nr); }
      };
      gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, planche);
      gl.enable(gl.BLEND); gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA); gl.depthMask(false);
      poser(ombre, vPlat, (t, b, np, nr) => { for (const [a, c] of [[b.a, np], [b.m, nr]]) if (c) { pointer(t, a); gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, c); n += 2 * c; } });
      gl.disable(gl.BLEND); gl.depthMask(true);
      poser(rocher, vVolume, (t, b, np, nr) => { if (nr) { pointer(t, b.m); gl.drawArraysInstanced(gl.TRIANGLES, 0, 60, nr); n += 20 * nr; } });
      poser(plante, vPlat, (t, b, np) => { if (np) { pointer(t, b.a); gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, np); n += 2 * np; } });
      gl.bindVertexArray(null); return n;
    },
  };
}
