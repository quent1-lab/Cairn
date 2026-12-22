// Le globe vu de l'espace (J2-e, docs/domaines/interface/chantiers/J2-e.md).
// Un maillage de tuiles sur les six faces du cube-sphère, la plus fine là où un point de tuile dépasse la taille d'un
// pixel. Les positions se calculent en double précision et passent à la carte graphique relativement au centre de leur
// tuile, l'œil à l'origine : la même géométrie servira jusqu'au sol. Unité : le rayon du globe.
// Les tuiles viennent de crates/client/src/tuiles.rs (format décrit là-bas).
import { NIVEAU, objets } from './objets.js';
(async () => {
const $ = id => document.getElementById(id);
const dire = t => { $('message').textContent = t; };
const Q = new URLSearchParams(location.search);
const canvas = $('scene');
const gl = canvas.getContext('webgl2', { antialias: false, alpha: false, powerPreference: 'high-performance' });
if (!gl) return dire('WebGL2 est indisponible sur ce navigateur.');
const BASE = '/globe/monde/';
let M;
try { const r = await fetch(BASE + 'monde.json'); if (!r.ok) throw 0; M = await r.json(); }
catch { return dire("Aucun globe n'est préparé sur ce serveur."); }
const RKM = M.rayon_km, COTE = M.cote, N = COTE + 3, RAD = Math.PI / 180, METRE = 1 / (RKM * 1000);
$('monde').textContent = `graine ${M.seed}`;

// ---------- Vecteurs ----------
const plus = (a, b, k = 1) => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k];
const scal = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const vect = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const fois = (a, k) => [a[0] * k, a[1] * k, a[2] * k];
const unit = a => fois(a, 1 / Math.hypot(a[0], a[1], a[2]));
const point = (la, lo) => [Math.cos(la) * Math.cos(lo), Math.cos(la) * Math.sin(lo), Math.sin(la)];
const lisse = (a, b, x) => { x = Math.min(1, Math.max(0, (x - a) / (b - a))); return x * x * (3 - 2 * x); };
const direction = (f, u, v) => { const [c, eu, ev] = M.faces[f]; return unit(plus(plus(c, eu, Math.tan((u - .5) * Math.PI / 2)), ev, Math.tan((v - .5) * Math.PI / 2))); };
function surFace(p) { // la face et ses parts (u, v) d'une direction
  let f = 0, m = -2;
  M.faces.forEach((x, i) => { const s = scal(p, x[0]); if (s > m) { m = s; f = i; } });
  const [, eu, ev] = M.faces[f];
  return [f, Math.atan(scal(p, eu) / m) / (Math.PI / 2) + .5, Math.atan(scal(p, ev) / m) / (Math.PI / 2) + .5];
}

// ---------- Dessin ----------
const TEINTE = `vec3 teinte(float e){vec3 k[6]=vec3[6](vec3(58,70,112),vec3(84,88,138),vec3(196,132,128),vec3(252,176,128),vec3(255,226,196),vec3(255));float a[6]=float[6](-12.,-6.,-1.,3.,10.,20.);vec3 c=k[0];for(int i=0;i<5;i++)c=mix(c,k[i+1],clamp((e-a[i])/(a[i+1]-a[i]),0.,1.));return c/255.;}`;
const COMMUN = `#version 300 es
precision highp float;
uniform vec3 uSoleil;uniform float uTrame,uSeuil;
float bayer(ivec2 p){int m[16]=int[16](0,8,2,10,12,4,14,6,3,11,1,9,15,7,13,5);return float(m[(p.y&3)*4+(p.x&3)])/16.;}
float h31(vec3 p){p=fract(p*vec3(.1031,.1030,.0973));p+=dot(p,p.yzx+33.33);return fract((p.x+p.y)*p.z);}
// La teinte de la lumière selon la hauteur du soleil (degrés) : les points de crates/client/src/lumiere.rs.
${TEINTE}
// La trame du style pixel, vue de loin seulement : fixe à l'écran, elle fait un quadrillage sur un sol uni vu de près.
vec4 sortie(vec3 c,vec2 q){c=clamp(c,0.,1.);return vec4(mix(c,floor(c*30.+bayer(ivec2(q)))/30.,uTrame),1.);}
`;
const CIEL_FS = COMMUN + `uniform vec3 uCam,uF,uD,uU;uniform vec2 uT;uniform float uTan;out vec4 o;
void main(){
  vec2 s=(gl_FragCoord.xy/uT*2.-1.)*vec2(uT.x/uT.y,1.)*uTan;vec3 d=normalize(uF+uD*s.x+uU*s.y);
  vec3 c=vec3(.071,.082,.110),g=floor(d*260.);if(h31(g)>.9975&&(length(uCam)>1.2||dot(normalize(uCam),uSoleil)<-.1))c=vec3(.35+.5*h31(g+7.));
  // Le point du regard le plus proche du sol ; l'œil lui-même quand on regarde vers le haut.
  float b=max(-dot(uCam,d),0.);
  {vec3 p=uCam+d*b;float e=asin(clamp(dot(normalize(p),uSoleil),-1.,1.))*57.29578,f=exp(-max(length(p)-1.,0.)/mix(.02,.035,clamp(length(uCam)-1.,0.,1.)));
    c=mix(c,mix(vec3(.38,.6,.85),vec3(.8,.55,.45),1.-smoothstep(-2.,14.,e))*max(teinte(e),.12),(f*.75*smoothstep(-16.,4.,e)+f*.05)*mix(1.,.6,clamp(dot(d,normalize(uCam)),0.,1.)));}
  o=sortie(c,gl_FragCoord.xy);
}`;
const SOL_VS = `#version 300 es
precision highp float;
layout(location=0) in vec3 aPos;layout(location=1) in vec3 aHaut;layout(location=2) in vec4 aReste; // altitude, jupe, u, v
uniform mat4 uVP;uniform vec3 uOrig;uniform float uEx;out vec3 vVue;out vec3 vP;out vec2 vUV;
void main(){vVue=uOrig+aPos+aHaut*(aReste.x*uEx-aReste.y);vP=aHaut;vUV=aReste.zw;gl_Position=uVP*vec4(vVue,1.);}`;
const SOL_FS = COMMUN + `in vec3 vVue;in vec3 vP;in vec2 vUV;uniform sampler2D uPente,uCoul;uniform vec3 uAxe;uniform float uOmbre,uPixel,uRayon;out vec4 o;
float vn(vec3 p){vec3 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(mix(h31(i),h31(i+vec3(1,0,0)),f.x),mix(h31(i+vec3(0,1,0)),h31(i+vec3(1,1,0)),f.x),f.y),mix(mix(h31(i+vec3(0,0,1)),h31(i+vec3(1,0,1)),f.x),mix(h31(i+vec3(0,1,1)),h31(i+vec3(1,1,1)),f.x),f.y),f.z);}
void main(){
  vec3 p=normalize(vP);vec4 r=texture(uPente,vUV);float h=r.z,d=length(vVue),e=asin(clamp(dot(p,uSoleil),-1.,1.))*57.29578;vec3 c;
  if(h<=0.){
    // Sans trame : fixe à l'écran, elle semblerait glisser sur l'eau unie dès que la vue bouge.
    c=mix(vec3(.36,.58,.72),vec3(.11,.22,.42),clamp(-h/60.,0.,1.));c=mix(c,vec3(.08,.16,.32),clamp((-h-60.)/110.,0.,1.));
    if(h>-3.)c=mix(c,vec3(.62,.74,.78),.3);
    float s=max(dot(reflect(-uSoleil,p),-vVue/d),0.);
    // Le reflet du soleil : une lueur large, sans bord, plus chaude quand il est bas.
    c+=pow(s,9.)*smoothstep(0.,12.,e)*mix(vec3(.24,.13,.05),vec3(.14,.14,.11),smoothstep(5.,40.,e));
  }else{
    vec3 t1=normalize(uAxe-p*dot(p,uAxe)),t2=cross(p,t1),n=normalize(p-(t1*r.x+t2*r.y)*uOmbre);
    vec4 k=texture(uCoul,vUV);c=k.rgb;float q=d*uPixel*uRayon;
    for(int i=0;i<5;i++){float L=i==0?6.:i==1?1.2:i==2?.25:i==3?.05:.01,w=clamp(L/q/3.-1.,0.,1.);if(w>0.)c*=1.+w*.13*(vn(p*uRayon/L)-.5);}
    // Le grain des houppiers est accroché au terrain : sa maille ne prend que des tailles fixes, doublées d'un palier à
    // l'autre et fondues entre deux. Une maille qui suivrait la distance ferait glisser le motif à chaque mouvement.
    float pal=max(0.,log2(q*3./.012)),bas=floor(pal),fr=pal-bas,L=.012*exp2(bas);
    float f=.5+(mix(vn(p*uRayon/L),vn(p*uRayon/(2.*L)+17.),fr)-.5)/sqrt(fr*fr+(1.-fr)*(1.-fr));
    // Près de l'œil, les arbres sont posés pour de vrai : le grain s'efface.
    float pr=uSeuil>0.?smoothstep(uSeuil*.75,uSeuil*1.15,d*uRayon*1000.):1.,ka=k.a*pr;if(ka>.05&&f<ka*.62)c*=f<ka*.35?.74:.86;
    // Le jour, le relief suit le soleil ; la nuit et au ras de l'horizon, une lumière fixe le garde lisible.
    vec3 no=normalize(vec3(0,0,1)-p*p.z+vec3(1e-5,0,0)),es=cross(no,p),fixe=normalize(p*1.2+no*.6-es*.6);
    float l=mix(clamp(dot(n,fixe)/max(dot(p,fixe),.2),0.,1.8),clamp(dot(n,uSoleil)/max(dot(p,uSoleil),.25),0.,1.8),smoothstep(4.,18.,e)*.65);c*=.5+.5*l;
  }
  c*=teinte(e);
  if(d<1.)c=mix(c,vec3(.42,.52,.62)*teinte(e),(1.-exp(-d*uRayon/260.))*.45*(1.-smoothstep(.4,1.,d)));
  o=h<=0.?vec4(clamp(c,0.,1.),1.):sortie(c,gl_FragCoord.xy);
}`;
function programme(vs, fs) {
  const p = gl.createProgram();
  for (const [t, s] of [[gl.VERTEX_SHADER, vs], [gl.FRAGMENT_SHADER, fs]]) {
    const x = gl.createShader(t); gl.shaderSource(x, s); gl.compileShader(x);
    if (!gl.getShaderParameter(x, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(x));
    gl.attachShader(p, x);
  }
  gl.linkProgram(p); if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p));
  const u = {}; for (let i = 0, n = gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS); i < n; i++) { const a = gl.getActiveUniform(p, i).name; u[a] = gl.getUniformLocation(p, a); }
  return { p, u };
}
const ciel = programme('#version 300 es\nvoid main(){vec2 p=vec2((gl_VertexID<<1)&2,gl_VertexID&2);gl_Position=vec4(p*2.-1.,0,1);}', CIEL_FS);
const sol = programme(SOL_VS, SOL_FS);
const vide = gl.createVertexArray();

// ---------- Tuiles ----------
// Un sommet tous les deux points, plus une jupe qui descend sous le bord et bouche les fentes entre niveaux.
const S = COTE / 2 + 1;
const indices = (() => {
  const t = [], q = (a, b, c, d) => t.push(a, b, c, b, d, c);
  for (let j = 0; j < S - 1; j++) for (let i = 0; i < S - 1; i++) { const a = j * S + i; q(a, a + S, a + 1, a + S + 1); }
  const bord = [k => k, k => (S - 1) * S + k, k => k * S, k => k * S + S - 1];
  bord.forEach((f, b) => { for (let k = 0; k < S - 1; k++) { const j = S * S + b * S + k; q(f(k), f(k + 1), j, j + 1); } });
  // Puis chaque quart seul, avec une jupe sur ses quatre bords : il tient la place d'une fille qui n'est pas encore là.
  const M2 = (S - 1) / 2; bord.push(k => M2 * S + k, k => k * S + M2);
  for (let c = 0; c < 4; c++) {
    const x = (c & 1) * M2, y = (c >> 1) * M2;
    for (let j = y; j < y + M2; j++) for (let i = x; i < x + M2; i++) { const a = j * S + i; q(a, a + S, a + 1, a + S + 1); }
    for (const [b, d] of [[c >> 1 ? 1 : 0, x], [c & 1 ? 3 : 2, y], [4, x], [5, y]]) for (let k = d; k < d + M2; k++) { const j = S * S + b * S + k, f = bord[b]; q(f(k), f(k + 1), j, j + 1); }
  }
  return new Uint16Array(t);
})();
const PLEINE = 6 * ((S - 1) ** 2 + 4 * (S - 1)), QUART = 6 * (((S - 1) / 2) ** 2 + 2 * (S - 1));
const tIndices = gl.createBuffer(); gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, tIndices); gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, indices, gl.STATIC_DRAW);
const BIOMES = [[24,48,96],[56,108,160],[232,238,244],[150,158,144],[92,118,92],[168,152,122],[190,174,104],[132,170,88],[96,140,78],[228,198,132],[204,182,92],[60,120,64]];
const texture = (int, type, donnees) => {
  const t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t);
  gl.texImage2D(gl.TEXTURE_2D, 0, int, N, N, 0, gl.RGBA, type, donnees);
  for (const f of [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER]) gl.texParameteri(gl.TEXTURE_2D, f, gl.LINEAR);
  for (const f of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D, f, gl.CLAMP_TO_EDGE);
  return t;
};
const tuiles = new Map(), attente = [];
let encours = 0, image = 0, sale = true, fin = M.fin;
const CIME = 8849; // l'altitude que le générateur ne dépasse pas (m)
const FIN = 11; // un point tous les 1,8 m environ (la tuile du monde en fait 2), quand les fils de fond font le terrain
function decrire(l, f, i, j) {
  const n = 1 << l, c = direction(f, (i + .5) / n, (j + .5) / n);
  // Avant d'être chargée, une tuile prend les altitudes de sa mère.
  const mere = l ? tuiles.get(`${l - 1}_${f}_${i >> 1}_${j >> 1}`) : null, bas = mere ? mere.bas : 0, haut = mere ? mere.haut : CIME;
  let r = 0; for (const [a, b] of [[0, 0], [1, 0], [0, 1], [1, 1]]) r = Math.max(r, Math.acos(Math.min(1, scal(c, direction(f, (i + a) / n, (j + b) / n)))));
  return { l, f, i, j, c, r, cle: `${l}_${f}_${i}_${j}`, bas, haut, vao: null, etat: 0, vue: 0 };
}
const obtenir = (l, f, i, j) => { const k = `${l}_${f}_${i}_${j}`; let t = tuiles.get(k); if (!t) tuiles.set(k, t = decrire(l, f, i, j)); return t; };
const racines = M.faces.map((_, f) => obtenir(0, f, 0, 0));
function demander(t) { if (t.etat === 0) { t.etat = 1; attente.push(t); } }
// Les fils de fond : ils engendrent les tuiles plus fines que celles du serveur. S'ils échouent, la vue garde ces dernières.
const libres = []; let fils = 0;
async function ouvrir() {
  const r = await fetch(BASE + 'climat.bin'); if (!r.ok) return; const climat = await r.arrayBuffer();
  for (let k = Math.max(1, Math.min(3, (navigator.hardwareConcurrency || 2) - 1)); k > 0; k--) {
    const w = new Worker('/globe/ouvrier.js', { type: 'module' });
    w.onmessage = ({ data: m }) => {
      if (m.pret) { fils++; fin = FIN; sale = true; if (fils === 1) { w.tache = { planche: true }; w.debut = performance.now(); w.postMessage({ cle: 'planche', planche: true }); } else libres.push(w); return; }
      if (!m.cle) return console.error('terrain fin indisponible :', m.erreur);
      const t = w.tache; libres.push(w); sale = true;
      if (m.erreur) { t.etat = -1; console.error(m.erreur); } else if (t.planche) OBJ.planche(m.brut); else { t.brut = m.brut; t.etat = 2; }
      duree.push(performance.now() - w.debut);
      engendrer(); // la tâche suivante part sans attendre l'image
    };
    w.onerror = e => console.error('terrain fin indisponible :', e.message);
    w.postMessage({ graine: M.seed, climat });
  }
}
const duree = [];
// Les objets posés, par tuiles d'un seul niveau, près de l'œil seulement.
const OBJ = objets(gl, programme, TEINTE), semis = new Map(); let proches = [];
function semer(o, seuil) { // o : l'œil, en rayons ; seuil : la distance (m) où s'efface un arbre de 14 m
  const n = 1 << NIVEAU, r = Math.hypot(...o), p = fois(o, 1 / r), portee = seuil * 1.9, haut = (r - 1 - altitude(p) * METRE) / METRE, vues = new Set();
  if (haut < portee) {
    const e = unit(vect([.123, .456, .881], p)), m = vect(p, e), l = Math.sqrt(portee * portee - Math.max(0, haut) ** 2), pas = 150, k = Math.ceil(l / pas);
    for (let a = -k; a <= k; a++) for (let b = -k; b <= k; b++) if (a * a + b * b <= (k + .5) ** 2) {
      const [f, u, v] = surFace(unit(plus(plus(p, e, a * pas * METRE), m, b * pas * METRE))), i = Math.min(n - 1, Math.floor(u * n)), j = Math.min(n - 1, Math.floor(v * n)), c = `${f}_${i}_${j}`;
      if (vues.has(c)) continue; vues.add(c);
      let t = semis.get(c); if (!t) semis.set(c, t = { objets: true, cle: 'o' + c, f, l: NIVEAU, i, j, etat: 0 });
      t.vue = image; t.ecart = Math.min(t.vueE === image ? t.ecart : 1e9, a * a + b * b); t.vueE = image;
    }
  }
  proches = [...semis.values()].filter(t => t.vue === image);
  if (semis.size > 160) for (const [c, t] of semis) if (t.vue < image - 60 && t.etat !== 1) { if (t.etat === 3) OBJ.jeter(t); semis.delete(c); }
  return proches.filter(t => t.etat === 3);
}
function engendrer() {
  // Une tuile sortie de l'image ne se fait plus : la demande revient si on y repasse.
  for (let k = attente.length - 1; k >= 0; k--) if (attente[k].l > M.fin && attente[k].vue < image) { attente[k].etat = 0; attente.splice(k, 1); }
  while (libres.length) {
    let k = -1; attente.forEach((t, q) => { if (t.l > M.fin && (k < 0 || t.l < attente[k].l || t.l === attente[k].l && t.ecart < attente[k].ecart)) k = q; });
    // Le terrain d'abord, jusqu'à ses deux derniers niveaux ; puis les objets, du plus proche au plus lointain.
    let t = k >= 0 ? attente[k] : null; const x = OBJ.pret() ? proches.filter(t => t.etat === 0).sort((a, b) => a.ecart - b.ecart)[0] : null;
    if (x && (!t || t.l > FIN - 2)) { t = x; t.etat = 1; } else if (t) attente.splice(k, 1); else return;
    const w = libres.pop(); w.tache = t; w.debut = performance.now();
    w.postMessage({ cle: t.cle, objets: !!t.objets, f: t.f, l: t.l, i: t.i, j: t.j });
  }
}
function pomper() {
  engendrer();
  while (encours < 6) {
    // À niveau égal, la plus récente demande d'abord : les tuiles grossières passent avant les fines.
    let k = -1; attente.forEach((t, q) => { if (t.l <= M.fin && (k < 0 || t.l < attente[k].l || t.l === attente[k].l && t.vue > attente[k].vue)) k = q; });
    if (k < 0) return;
    const [t] = attente.splice(k, 1); encours++;
    fetch(BASE + t.cle + '.bin').then(r => { if (!r.ok) throw new Error(t.cle); return r.arrayBuffer(); })
      .then(b => { t.brut = b; t.etat = 2; }, () => { t.etat = -1; }).finally(() => { encours--; sale = true; });
  }
}
function batir(t) {
  const v = new DataView(t.brut), min = v.getFloat32(0, true), pas = v.getFloat32(4, true);
  const q = new Uint16Array(t.brut, 8, N * N), bio = new Uint8Array(t.brut, 8 + 2 * N * N, N * N), can = new Uint8Array(t.brut, 8 + 3 * N * N, N * N);
  const n = (1 << t.l) * COTE, [C, eu, ev] = M.faces[t.f];
  // Les directions de tous les points de la tuile, bordure comprise.
  const P = new Float64Array(3 * N * N), H = new Float32Array(N * N), ta = [], tb = [];
  for (let k = 0; k < N; k++) { ta.push(Math.tan(((t.i * COTE + k - 1) / n - .5) * Math.PI / 2)); tb.push(Math.tan(((t.j * COTE + k - 1) / n - .5) * Math.PI / 2)); }
  for (let j = 0, m = 0; j < N; j++) for (let i = 0; i < N; i++, m++) {
    const x = C[0] + ta[i] * eu[0] + tb[j] * ev[0], y = C[1] + ta[i] * eu[1] + tb[j] * ev[1], z = C[2] + ta[i] * eu[2] + tb[j] * ev[2], s = 1 / Math.sqrt(x * x + y * y + z * z);
    P[3 * m] = x * s; P[3 * m + 1] = y * s; P[3 * m + 2] = z * s; H[m] = min + pas * q[m];
  }
  // La pente, dans le repère du plan tangent que refait le shader : t1 = l'axe u de la face, projeté ; t2 = p × t1.
  const pente = new Float32Array(4 * N * N), coul = new Uint8Array(4 * N * N);
  for (let j = 0, m = 0; j < N; j++) for (let i = 0; i < N; i++, m++) {
    const a = m - (i > 0), b = m + (i < N - 1), c = m - (j > 0 ? N : 0), d = m + (j < N - 1 ? N : 0);
    const px = P[3 * m], py = P[3 * m + 1], pz = P[3 * m + 2], k = px * eu[0] + py * eu[1] + pz * eu[2];
    let x = eu[0] - px * k, y = eu[1] - py * k, z = eu[2] - pz * k; const s = 1 / Math.sqrt(x * x + y * y + z * z); x *= s; y *= s; z *= s;
    const X = py * z - pz * y, Y = pz * x - px * z, Z = px * y - py * x;
    const ux = P[3 * b] - P[3 * a], uy = P[3 * b + 1] - P[3 * a + 1], uz = P[3 * b + 2] - P[3 * a + 2], wx = P[3 * d] - P[3 * c], wy = P[3 * d + 1] - P[3 * c + 1], wz = P[3 * d + 2] - P[3 * c + 2];
    const u1 = ux * x + uy * y + uz * z, u2 = ux * X + uy * Y + uz * Z, w1 = wx * x + wy * y + wz * z, w2 = wx * X + wy * Y + wz * Z, det = u1 * w2 - u2 * w1;
    const hu = (Math.max(H[b], 0) - Math.max(H[a], 0)) * METRE, hw = (Math.max(H[d], 0) - Math.max(H[c], 0)) * METRE;
    pente[4 * m] = (hu * w2 - hw * u2) / det; pente[4 * m + 1] = (hw * u1 - hu * w1) / det; pente[4 * m + 2] = H[m];
    const g = BIOMES[bio[m]]; coul[4 * m] = g[0]; coul[4 * m + 1] = g[1]; coul[4 * m + 2] = g[2]; coul[4 * m + 3] = can[m];
  }
  const A = new Float32Array(10 * (S * S + 6 * S)), jupe = t.r * .03; let o = 0;
  const sommet = (i, j, bas) => { const m = (2 * j + 1) * N + 2 * i + 1; for (let k = 0; k < 3; k++) { A[o + k] = P[3 * m + k] - t.c[k]; A[o + 3 + k] = P[3 * m + k]; } A[o + 6] = Math.max(H[m], 0) * METRE; A[o + 7] = bas; A[o + 8] = (2 * i + 1.5) / N; A[o + 9] = (2 * j + 1.5) / N; o += 10; };
  for (let j = 0; j < S; j++) for (let i = 0; i < S; i++) sommet(i, j, 0);
  for (let k = 0; k < S; k++) sommet(k, 0, jupe); for (let k = 0; k < S; k++) sommet(k, S - 1, jupe);
  for (let k = 0; k < S; k++) sommet(0, k, jupe); for (let k = 0; k < S; k++) sommet(S - 1, k, jupe);
  for (let k = 0; k < S; k++) sommet(k, (S - 1) / 2, jupe); for (let k = 0; k < S; k++) sommet((S - 1) / 2, k, jupe);
  t.vao = gl.createVertexArray(); gl.bindVertexArray(t.vao); t.tampon = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, t.tampon); gl.bufferData(gl.ARRAY_BUFFER, A, gl.STATIC_DRAW);
  for (const [k, n, d] of [[0, 3, 0], [1, 3, 12], [2, 4, 24]]) { gl.enableVertexAttribArray(k); gl.vertexAttribPointer(k, n, gl.FLOAT, false, 40, d); }
  gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, tIndices); gl.bindVertexArray(null);
  t.pente = texture(gl.RGBA16F, gl.FLOAT, pente); t.coul = texture(gl.RGBA8, gl.UNSIGNED_BYTE, coul);
  t.H = H; t.brut = null; t.etat = 3;
  t.bas = Math.max(0, min); t.haut = Math.max(0, min + 65535 * pas);
}
function oublier() { // au plus 260 tuiles sur la carte graphique ; les racines restent
  const l = [...tuiles.values()].filter(t => t.etat === 3 && t.l > 0 && t.vue < image - 60);
  let trop = [...tuiles.values()].filter(t => t.etat === 3).length - 260;
  for (const t of l.sort((a, b) => a.vue - b.vue)) { if (trop-- <= 0) break; gl.deleteVertexArray(t.vao); gl.deleteBuffer(t.tampon); gl.deleteTexture(t.pente); gl.deleteTexture(t.coul); tuiles.delete(t.cle); }
}
function altitude(p) { // la plus fine des tuiles chargées
  const [f, u, v] = surFace(p);
  for (let l = fin; l >= 0; l--) {
    const n = 1 << l, i = Math.min(n - 1, Math.floor(u * n)), j = Math.min(n - 1, Math.floor(v * n)), t = tuiles.get(`${l}_${f}_${i}_${j}`);
    if (t && t.H) { // entre les quatre points voisins : au point le plus proche, la caméra avancerait par marches
      const x = (u * n - i) * COTE + 1, y = (v * n - j) * COTE + 1, a = Math.floor(x), b = Math.floor(y), k = b * N + a, H = t.H, fx = x - a, fy = y - b;
      return (H[k] * (1 - fx) + H[k + 1] * fx) * (1 - fy) + (H[k + N] * (1 - fx) + H[k + N + 1] * fx) * fy;
    }
  }
  return 0;
}

// ---------- Caméra ----------
// L'altitude que suit la caméra : quand une tuile plus fine arrive, elle la rejoint en un quart de seconde au lieu de sauter.
// Jamais à plus du dixième de la distance `D` (en rayons) de la vraie.
const suivies = {};
function suivre(nom, z, D) {
  const s = suivies[nom] ||= { z, t: 0 }, t = performance.now(), e = z - s.z, max = .1 * D / METRE;
  let r = e * Math.exp(-Math.min(100, t - s.t) / 90); s.t = t; r = Math.max(-max, Math.min(max, r));
  if (Math.abs(r) * METRE < 2e-4 * D) r = 0; else sale = true;
  return s.z = z - r;
}
const TAN = Math.tan(21 * RAD), LOIN = 2.75, pres = () => (fin > M.fin ? .04 : 120) / RKM, EX = 3;
// Un pixel de l'image fait deux points d'écran vu de loin, un seul près du sol, où les arbres demandent de la finesse.
const PX = Math.max(0, +Q.get('px') || 0), FINESSE = 4 / RKM; let fine = false;
// Deux seuils, pour ne pas basculer sans cesse quand on s'arrête à la limite.
const pix = () => PX || ((fine = E.D < FINESSE * (fine ? 1.15 : .87)) ? 1 : 2);
const E = { la: -.25, lo: 2.75, D: LOIN, lacet: 0, sel: null, jour: 172, heure: 0, jeu: false };
const recul = () => innerHeight > innerWidth && E.D > 1 ? 1.95 : 1;
const soleil = () => point(-23.44 * RAD * Math.cos(2 * Math.PI * (E.jour - 1) / 365), (12 - E.heure) * 15 * RAD);
function camera() {
  const D = E.D * recul(), p = point(E.la, E.lo), e = [-Math.sin(E.lo), Math.cos(E.lo), 0], n = vect(p, e);
  const bas = 1 - lisse(Math.log(12 / RKM), Math.log(1.2), Math.log(D)), ti = (bas * 62 + 16 * (1 - lisse(Math.log(.4 / RKM), Math.log(5 / RKM), Math.log(D))) - 10 * (1 - lisse(Math.log(.08 / RKM), Math.log(.6 / RKM), Math.log(D)))) * RAD, ex = 1 + (EX - 1) * (1 - bas);
  const av = plus(fois(n, Math.cos(E.lacet)), e, Math.sin(E.lacet)), cible = fois(p, 1 + suivre('cible', Math.max(altitude(p), 0), D) * METRE * ex);
  let o = plus(plus(cible, p, D * Math.cos(ti)), av, -D * Math.sin(ti));
  // L'œil ne passe pas sous le relief : au moins 15 % de sa distance au-dessus du sol où il se trouve.
  const ro = Math.hypot(...o), sous = 1 + suivre('oeil', Math.max(altitude(fois(o, 1 / ro)), 0), D) * METRE * ex + .15 * D; if (ti > .05 && ro < sous) o = fois(o, sous / ro);
  const F = unit(plus(cible, o, -1));
  const R = unit(vect(F, ti < .05 ? av : p)); return { o, F, R, U: vect(R, F), ex, D, cible, p };
}
let compte = { tuiles: 0, triangles: 0 }, cam;
function dessiner() {
  const W = Math.ceil(innerWidth / pix()), Ha = Math.ceil(innerHeight / pix());
  if (canvas.width !== W || canvas.height !== Ha) { canvas.width = W; canvas.height = Ha; }
  image++; cam = camera();
  const { o, F, R, U, ex } = cam, so = soleil(), dist = Math.hypot(...o), pixel = 2 * TAN / Ha, asp = W / Ha;
  gl.viewport(0, 0, W, Ha); gl.disable(gl.DEPTH_TEST); gl.disable(gl.CULL_FACE);
  gl.useProgram(ciel.p); gl.bindVertexArray(vide);
  const trame = lisse(Math.log(20 / RKM), Math.log(120 / RKM), Math.log(cam.D));
  gl.uniform1f(ciel.u.uTrame, trame); gl.uniform3fv(ciel.u.uSoleil, so); gl.uniform3fv(ciel.u.uCam, o); gl.uniform3fv(ciel.u.uF, F); gl.uniform3fv(ciel.u.uD, R); gl.uniform3fv(ciel.u.uU, U); gl.uniform2f(ciel.u.uT, W, Ha); gl.uniform1f(ciel.u.uTan, TAN);
  gl.drawArrays(gl.TRIANGLES, 0, 3);
  // Les tuiles à dessiner : ni sous l'horizon, ni hors du cadre ; on descend tant qu'un point dépasse un pixel.
  const horizon = h => Math.acos(Math.min(1, 1 / dist)) + Math.acos(1 / (1 + h)), od = fois(o, 1 / dist);
  const kx = Math.hypot(1, TAN * asp), ky = Math.hypot(1, TAN), liste = [];
  const visible = t => {
    // La sphère qui enferme la tuile, relief compris (une marge couvre ce que sa mère n'a pas vu).
    const m = 30 + .1 * (t.haut - t.bas), h1 = Math.max(0, t.bas - m) * METRE * ex, h2 = (t.haut + m) * METRE * ex;
    if (Math.acos(Math.max(-1, Math.min(1, scal(od, t.c)))) - t.r > horizon(h2)) return false;
    const v = plus(fois(t.c, 1 + (h1 + h2) / 2), o, -1), r = Math.hypot(2 * Math.sin(t.r / 2) * (1 + h2), (h2 - h1) / 2), z = scal(v, F), x = Math.abs(scal(v, R)), y = Math.abs(scal(v, U));
    t.ecart = Math.max(Math.hypot(v[0], v[1], v[2]) - r, dist - 1 - h2, 1e-7);
    return z > -r && x - z * TAN * asp < r * kx && y - z * TAN < r * ky;
  };
  // La finesse du terrain ne suit pas celle de l'image près du sol : quatre fois plus de triangles pour rien de visible.
  const maille = Math.max(pixel, 4 * TAN / innerHeight);
  const visiter = t => {
    if (!visible(t)) return; t.vue = image;
    const d = t.ecart, point = Math.PI / 2 / (COTE << t.l);
    if (t.l < fin && point > 1.1 * d * maille) {
      const f = [0, 1, 2, 3].map(k => obtenir(t.l + 1, t.f, 2 * t.i + (k & 1), 2 * t.j + (k >> 1))), vus = f.map(visible);
      f.forEach((x, k) => { if (vus[k]) { x.vue = image; demander(x); } });
      // Une fille manquante est remplacée par le quart de sa mère : ses sœurs déjà là restent fines.
      if (t.etat === 3 || f.every((x, k) => !vus[k] || x.etat === 3)) return f.forEach((x, k) => { if (vus[k]) { if (x.etat === 3) visiter(x); else liste.push({ t, q: k }); } });
    }
    if (t.etat === 3) liste.push({ t, q: -1 }); else demander(t);
  };
  racines.forEach(visiter);
  const z0 = Math.max((cam.D < .1 ? cam.D * .3 : dist - 1) * .05, 1e-6), z1 = Math.sqrt(dist * dist - 1) + Math.sqrt((1 + CIME * METRE * ex) ** 2 - 1), s = 1 / TAN, a = (z1 + z0) / (z0 - z1), b = 2 * z1 * z0 / (z0 - z1);
  // Projection × rotation : l'œil est à l'origine, les tuiles sont déjà relatives à lui.
  const vp = new Float32Array(16); for (let k = 0; k < 3; k++) { vp[4 * k] = R[k] * s / asp; vp[4 * k + 1] = U[k] * s; vp[4 * k + 2] = -F[k] * a; vp[4 * k + 3] = F[k]; } vp[14] = b;
  // La distance (m) où un arbre de 14 m ne fait plus que 14 pixels : au-delà, le grain du sol le remplace.
  const seuil = 14 / pixel / Math.max(7, 14 / pix()), poses = OBJ.pret() && cam.D * RKM < 12 && banc?.k !== 5 ? semer(o, seuil) : (proches = []);
  gl.enable(gl.DEPTH_TEST); gl.clear(gl.DEPTH_BUFFER_BIT); gl.useProgram(sol.p); const u = sol.u;
  gl.uniform1f(u.uSeuil, poses.length ? seuil : 0);
  gl.uniformMatrix4fv(u.uVP, false, vp); gl.uniform3fv(u.uSoleil, so); gl.uniform1f(u.uTrame, trame); gl.uniform1f(u.uEx, ex); gl.uniform1f(u.uPixel, pixel); gl.uniform1f(u.uRayon, RKM);
  gl.uniform1f(u.uOmbre, Math.max(ex, 1 + 8 * lisse(Math.log(30 / RKM), 0, Math.log(cam.D)))); gl.uniform1i(u.uPente, 0); gl.uniform1i(u.uCoul, 1);
  let nTri = 0;
  for (const { t, q } of liste) {
    const nb = q < 0 ? PLEINE : QUART; nTri += nb / 3;
    gl.uniform3fv(u.uOrig, plus(t.c, o, -1)); gl.uniform3fv(u.uAxe, M.faces[t.f][1]);
    gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, t.pente); gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, t.coul);
    gl.bindVertexArray(t.vao); gl.drawElements(gl.TRIANGLES, nb, gl.UNSIGNED_SHORT, q < 0 ? 0 : 2 * (PLEINE + q * QUART));
  }
  gl.bindVertexArray(null); compte = { tuiles: liste.length, triangles: nTri };
  if (poses.length) {
    // La lumière : celle du soleil le jour ; la nuit et au ras de l'horizon, une direction fixe garde les formes lisibles.
    const z = cam.p, e = Math.asin(Math.max(-1, Math.min(1, scal(z, so)))) / RAD, no = unit(plus([0, 0, 1], z, -z[2])), es = vect(no, z);
    const fixe = unit(plus(plus(fois(z, 1.2), no, .6), es, -.6)), lum = unit(plus(fois(fixe, 1 - lisse(4, 18, e)), so, lisse(4, 18, e)));
    compte.triangles += OBJ.dessiner(poses, { oeil: fois(o, 1 / METRE), F, R, U, tx: TAN * asp, ty: TAN, seuil, metre: METRE, vp, zenith: z, soleil: so, lumiere: lum, dresse: unit(plus(z, U, .45)), cible: fois(plus(cam.cible, o, -1), 1 / METRE) });
    compte.poses = poses.length;
  }
  // Le repère du lieu choisi.
  const rep = $('repere'); let cache = true;
  if (E.sel) { const p = point(...E.sel), v = plus(fois(p, 1 + Math.max(altitude(p), 0) * METRE * ex), o, -1), z = scal(v, F); if (z > 0 && scal(p, v) < 0) { cache = false; rep.style.left = (scal(v, R) / z / TAN / asp * .5 + .5) * innerWidth + 'px'; rep.style.top = (.5 - scal(v, U) / z / TAN * .5) * innerHeight + 'px'; } }
  rep.hidden = cache; infos(); pomper();
}

// ---------- Panneaux ----------
const fr = (x, n = 0) => x.toLocaleString('fr-FR', { minimumFractionDigits: n, maximumFractionDigits: n });
const heures = x => { const m = Math.round((((x % 24) + 24) % 24) * 60) % 1440; return `${Math.floor(m / 60)} h ${String(m % 60).padStart(2, '0')}`; };
const ecrire = (id, t) => { const e = $(id); if (e.textContent !== t) e.textContent = t; };
function infos() {
  const [la, lo] = E.sel || [E.la, E.lo], p = point(la, lo), so = soleil(), d = Math.asin(so[2]);
  const j = 2 * Math.acos(Math.min(1, Math.max(-1, -Math.tan(la) * Math.tan(d)))) / RAD / 15, e = Math.asin(Math.max(-1, Math.min(1, scal(p, so)))) / RAD, z = altitude(p);
  ecrire('iLat', `${fr(Math.abs(la / RAD), 1)}° ${la < 0 ? 'S' : 'N'}`); ecrire('iAlt', z > 0 ? `${fr(z)} m` : 'mer'); ecrire('iH', heures(E.heure + lo / RAD / 15));
  ecrire('iJ', j > 23.99 ? 'jour polaire' : j < .01 ? 'nuit polaire' : heures(j)); ecrire('iS', `${e < 0 ? '−' : ''}${fr(Math.abs(e))}°`); ecrire('iD', cam.D * RKM < 1 ? `${fr(cam.D * RKM * 1000)} m` : `${fr(cam.D * RKM, cam.D * RKM < 20 ? 1 : 0)} km`);
  ecrire('tJ', `${E.jour} · ${E.jour < 81 || E.jour >= 355 ? 'hiver' : E.jour < 172 ? 'printemps' : E.jour < 264 ? 'été' : 'automne'} au nord`); ecrire('tH', heures(E.heure)); $('rJ').value = E.jour; $('rH').value = E.heure;
}
$('rJ').oninput = e => { E.jour = +e.target.value; sale = true; }; $('rH').oninput = e => { E.heure = +e.target.value; sale = true; };
$('bJeu').onclick = () => { E.jeu = !E.jeu; $('bJeu').setAttribute('aria-pressed', E.jeu); $('bJeu').textContent = E.jeu ? 'Pause' : 'Lecture'; };

// ---------- Gestes ----------
const doigts = new Map(); let bouge = 0, ecart = 0, angle = 0;
const zoom = f => { E.D = Math.min(LOIN * 1.5, Math.max(pres(), E.D * f)); sale = true; };
canvas.addEventListener('pointerdown', e => { try { canvas.setPointerCapture(e.pointerId); } catch { /* pointeur simulé */ } doigts.set(e.pointerId, [e.clientX, e.clientY]); bouge = doigts.size === 1 ? 0 : 99; });
canvas.addEventListener('pointermove', e => {
  const p = doigts.get(e.pointerId); if (!p) return;
  const dx = e.clientX - p[0], dy = e.clientY - p[1]; p[0] = e.clientX; p[1] = e.clientY; bouge += Math.abs(dx) + Math.abs(dy); sale = true;
  if (doigts.size === 2) { const [a, b] = [...doigts.values()], n = Math.hypot(a[0] - b[0], a[1] - b[1]), t = Math.atan2(b[1] - a[1], b[0] - a[0]); if (ecart && n) { zoom(ecart / n); E.lacet -= Math.atan2(Math.sin(t - angle), Math.cos(t - angle)); } ecart = n; angle = t; return; }
  if (e.buttons === 2 || e.shiftKey) { E.lacet -= dx * .006; return; }
  const k = Math.min(2 * TAN * E.D * recul(), 2.8) / innerHeight, c = Math.cos(E.lacet), s = Math.sin(E.lacet);
  E.la = Math.max(-1.5, Math.min(1.5, E.la + (dx * s + dy * c) * k)); E.lo += (-dx * c + dy * s) * k / Math.max(.15, Math.cos(E.la));
});
const lacher = e => {
  if (doigts.delete(e.pointerId) && !doigts.size && bouge < 6 && e.type === 'pointerup' && e.button === 0) {
    const x = (e.clientX / innerWidth * 2 - 1) * TAN * innerWidth / innerHeight, y = (1 - e.clientY / innerHeight * 2) * TAN;
    const d = unit(plus(plus(cam.F, cam.R, x), cam.U, y)), b = scal(cam.o, d), r = b * b - scal(cam.o, cam.o) + 1;
    if (r > 0) { const p = plus(cam.o, d, -b - Math.sqrt(r)); E.sel = [Math.asin(p[2]), Math.atan2(p[1], p[0])]; } else E.sel = null; sale = true;
  }
  if (doigts.size < 2) ecart = 0;
};
canvas.addEventListener('pointerup', lacher); canvas.addEventListener('pointercancel', lacher); canvas.addEventListener('contextmenu', e => e.preventDefault());
canvas.addEventListener('wheel', e => { e.preventDefault(); zoom(Math.exp(e.deltaY * .0012)); }, { passive: false });
addEventListener('resize', () => { sale = true; });

// ---------- Banc (?banc) ----------
$('banc').hidden = !Q.has('banc'); let banc = null;
const VUES = [['orbite', t => { E.D = LOIN; E.lo = 2.75 + t * .25; }], ['survol', t => { E.D = 240 / RKM; E.lo = 2.75 + t * .04; }], ['rasant', t => { E.D = Math.max(20 / RKM, pres()); E.lo = 2.75 + t * .004; E.lacet = t * .3; }], ['descente', t => { E.D = Math.exp(Math.log(LOIN) + (Math.log(pres()) - Math.log(LOIN)) * lisse(0, 7, t)); E.lo = 2.75; }], ['forêt', t => { E.D = .15 / RKM; E.la = -21.6 * RAD; E.lo = (-154.25 + t * .002) * RAD; E.lacet = t * .3; E.heure = 21.5; }]];
VUES.push(['sans arbre', VUES[4][1]]); // la même vue, pour savoir ce que coûtent les objets
$('bBanc').onclick = () => { banc = { k: 0, t0: 0, dt: [], tri: 0, sorties: [], avant: { ...E } }; $('bBanc').disabled = true; $('bCopie').hidden = true; };
document.addEventListener('visibilitychange', () => { if (banc && document.hidden) { Object.assign(E, banc.avant); banc = null; $('bBanc').disabled = false; $('resultat').textContent = 'Interrompu : la page est passée en arrière-plan.'; } });
function pasDeBanc(t, dt) {
  if (!banc.t0) { banc.t0 = t; E.lacet = 0; E.la = -.25; } else banc.dt.push(dt);
  VUES[banc.k][1]((t - banc.t0) / 1000); if (banc.dt.length > 1) banc.tri = Math.max(banc.tri, compte.triangles); sale = true; // pas l'image de la vue d'avant
  if (t - banc.t0 < 8000) return;
  const d = banc.dt.sort((a, b) => a - b), q = x => d[Math.min(d.length - 1, Math.floor(d.length * x))];
  banc.sorties.push(`${VUES[banc.k][0].padEnd(10)} ${fr(1000 / q(.5)).padStart(4)} images/s · pire 5 % ${fr(q(.95), 1)} ms · ${fr(banc.tri / 1000)} k triangles`);
  $('resultat').textContent = banc.sorties.join('\n'); banc.t0 = 0; banc.dt = []; banc.tri = 0;
  if (++banc.k < VUES.length) return;
  const x = gl.getExtension('WEBGL_debug_renderer_info');
  $('resultat').textContent += `\n${x ? gl.getParameter(x.UNMASKED_RENDERER_WEBGL) : 'carte inconnue'}\nécran ${innerWidth} × ${innerHeight}, dpr ${devicePixelRatio}, pixel × ${PX || '1 près, 2 loin'}`;
  Object.assign(E, banc.avant); banc = null; $('bBanc').disabled = false; $('bCopie').hidden = false;
}
$('bCopie').onclick = async () => {
  const texte = $('resultat').textContent; let ok = false;
  try { await navigator.clipboard.writeText(texte); ok = true; } catch {
    // Sans https, le navigateur n'ouvre pas le presse-papiers : on passe par une zone de texte sélectionnée.
    const z = document.createElement('textarea'); z.value = texte; z.readOnly = true; z.style.cssText = 'position:fixed;top:0;left:0;opacity:0;font-size:16px';
    document.body.append(z); z.focus(); z.select(); z.setSelectionRange(0, texte.length); try { ok = document.execCommand('copy'); } catch { /* refusé */ } z.remove();
  }
  if (!ok) getSelection().selectAllChildren($('resultat'));
  $('bCopie').textContent = ok ? 'Copié' : 'Texte sélectionné : à copier à la main'; setTimeout(() => { $('bCopie').textContent = 'Copier le résultat'; }, 2500);
};

// ---------- Boucle ----------
let avant = performance.now(), pret = false;
function boucle(t) {
  const dt = t - avant; avant = t;
  if (banc) pasDeBanc(t, dt);
  if (E.jeu) { E.heure += Math.min(.1, dt / 1000) * 1.6; if (E.heure >= 24) { E.heure -= 24; E.jour = E.jour % 365 + 1; } sale = true; }
  // Deux tuiles bâties au plus par image, pour ne pas la retarder.
  let n = 0; for (const x of tuiles.values()) if (x.etat === 2) { batir(x); sale = true; if (++n >= 2) break; }
  for (const x of proches) if (n < 2 && x.etat === 2) { OBJ.batir(x); sale = true; n++; }
  if (sale) { sale = false; dessiner(); if (image % 60 === 0) oublier(); }
  if (!pret) { if (racines.some(r => r.etat === -1)) dire('Les tuiles du globe sont introuvables.'); else if (racines.every(r => r.etat === 3 || !r.vue)) { pret = true; dire(''); } }
  requestAnimationFrame(boucle);
}
window.globe = { etat: E, redessiner: () => { sale = true; }, compte: () => ({ ...compte, attente: attente.length + encours + fils - libres.length + proches.filter(t => t.etat === 0).length, image, fils, fin, duree: [...duree].sort((a, b) => a - b)[duree.length >> 1] }) };
requestAnimationFrame(boucle);
ouvrir().catch(e => console.error(e));
})().catch(e => { document.getElementById('message').textContent = 'Erreur : ' + e.message; console.error(e); });
