// mesure.mjs <dossier de la variante> <foret|zoom> : saccades et scintillement près du sol, tout chargé d'abord.
import { createRequire } from 'node:module'; import { readFileSync, existsSync, writeFileSync, mkdirSync } from 'node:fs'; import { resolve } from 'node:path';
const { chromium } = createRequire(process.env.HOME + '/outils/pw/')('playwright');
const m = await import(resolve('out/j2e/monde-v4/cairn.js')); await m.default({ module_or_path: readFileSync('out/j2e/monde-v4/cairn_bg.wasm') });
const terrain = new m.Terrain('1845444836', readFileSync('out/globe/monde/climat.bin')), CACHE = 'out/j2e/scint/cache/'; mkdirSync(CACHE, { recursive: true }); let neuves = 0;
const [dos, sc] = process.argv.slice(2);
const b = await chromium.launch({ args: ['--no-sandbox', '--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] });
const p = await b.newPage({ viewport: { width: 384, height: 692 } });
p.on('pageerror', e => console.log('ERREUR', e.message)); p.on('console', m => { if (m.type() === 'error' || m.text().startsWith('#')) console.log('console', m.text().slice(0, 300)); });
await p.route('**/globe/*.js', r => {
  const f = `${dos}/${new URL(r.request().url()).pathname.split('/').pop()}`; let s = readFileSync(f, 'utf8');
  if (f.endsWith('/globe.js')) { const a = s.length; s = s.replace('window.globe = {', 'window.__t = { dessiner, altitude, tuiles, gl, canvas, cam: () => cam, boucle, banc: VUES, RKM, fils: () => fils };\nwindow.globe = {').replace('compte = { tuiles: liste.length', 'window.__liste = liste; compte = { tuiles: liste.length'); if (s.length === a) throw 1; }
  r.fulfill({ body: s, contentType: 'text/javascript' });
});
// Le fil de fond lit un cache de tuiles, remplies ici à la demande ; 30 ms par tuile, comme un appareil rapide.
await p.route('**/globe/ouvrier.js', r => r.fulfill({ contentType: 'text/javascript', body: `onmessage = async ({ data: m }) => { if (m.graine) return postMessage({ pret: true });
  const o = m.planche ? await fetch('/globe/cache/planche').then(r => r.arrayBuffer()) : (await Promise.all([fetch('/globe/cache/' + (m.objets ? 'o' : 't') + [m.f, m.l, m.i, m.j].join('_')).then(r => r.arrayBuffer()), new Promise(r => setTimeout(r, 30))]))[0];
  postMessage({ cle: m.cle, brut: o }, [o]); };` }));
await p.route('**/globe/cache/*', r => {
  const c = r.request().url().split('/').pop(), f = CACHE + c; let o;
  if (c === 'planche') o = readFileSync('out/j2e/planche.bin'); else if (existsSync(f)) o = readFileSync(f); else { const a = c.slice(1).split('_').map(Number); o = Buffer.from(c[0] === 'o' ? terrain.objets(...a) : terrain.tuile(...a)); writeFileSync(f, o); neuves++; }
  r.fulfill({ body: o, contentType: 'application/octet-stream' });
});
await p.addInitScript(() => {
  for (const f of ['drawElements', 'drawArrays', 'drawArraysInstanced']) { const v = WebGL2RenderingContext.prototype[f]; WebGL2RenderingContext.prototype[f] = function (...a) { if (window.__dessine && !(window.__sol && f === 'drawArraysInstanced')) v.apply(this, a); }; }
});
await p.goto('http://100.81.241.91:8090/globe/?px=1');
const r = await p.evaluate(async ([sc, chauffe, vite]) => {
  const pause = ms => new Promise(r => setTimeout(r, ms));
  while (!window.globe || !__t.fils()) await pause(100);
  const E = globe.etat, R = __t.RKM, rad = Math.PI / 180;
  const pose = sc === 'foret' ? t => { E.D = .15 / R; E.la = -21.6 * rad; E.lo = (-154.25 + t * .002) * rad; E.lacet = t * .3; E.heure = 21.5; }
    : t => { E.D = Math.exp(Math.log(1.2) + (Math.log(.05) - Math.log(1.2)) * t / 8) / R; E.la = -21.6 * rad; E.lo = -154.25 * rad; E.lacet = 1; E.heure = 21.5; };
  const T0 = performance.now(), charge = async t => { let calme = 0; while (calme < 4 && performance.now() - T0 < (chauffe ? 150000 : 25000)) { pose(t); globe.redessiner(); await pause(120); calme = globe.compte().attente ? 0 : calme + 1; } };
  await charge(0); const init = Math.round(performance.now() - T0);
  console.log('# chargé', init, JSON.stringify(globe.compte()));
  if (chauffe) { for (const t of [1, 2.5, 4]) await charge(t); window.__img = 'x,'; return { chauffe: Math.round(performance.now() - T0), ...globe.compte() }; }
  // 1. Le mouvement seul, sans dessiner : la caméra et le niveau de détail.
  window.requestAnimationFrame = () => 0; await pause(50);
  let saut = 0, sauts = 0, recul = 0, imgs = 0, h1 = null, h2 = null, tri = 0, cout = [];
  for (let k = 0; k < (vite ? 3 : 240); k++) {
    pose(k / 60); globe.redessiner(); const a = performance.now(); __t.boucle(a); cout.push(performance.now() - a);
    const c = __t.cam(), h = (Math.hypot(...c.o) - 1) * R * 1000, D = E.D * R * 1000; tri = Math.max(tri, globe.compte().triangles);
    if (h2 !== null) { const j = Math.abs(h - 2 * h1 + h2) / D; saut = Math.max(saut, j); if (j > .002) sauts++; } h2 = h1; h1 = h;
    let pire = 0; for (const x of __liste) { const t = x.t || x; if (x.q === undefined || x.q < 0) for (let q = 0; q < 4; q++) { const e = __t.tuiles.get(`${t.l + 1}_${t.f}_${2 * t.i + (q & 1)}_${2 * t.j + (q >> 1)}`); if (e && e.etat === 3 && e.vue === t.vue) pire++; } }
    if (pire) { recul += pire; imgs++; }
    await pause(8);
  }
  const out = { init, saut: +(saut * 100).toFixed(2), sauts, imagesEnRecul: imgs, tuilesEnRecul: recul, triangles: tri, msLogique: +cout.sort((a, b) => a - b)[Math.floor(cout.length * .95)].toFixed(1), profondeur: __t.gl.getParameter(__t.gl.DEPTH_BITS) };
  console.log('# mouvement', Math.round(performance.now() - T0), JSON.stringify(out));
  // 2. Le scintillement : un point qui change puis revient, sur trois images qui se suivent.
  window.__dessine = true; const g = __t.gl, W = 384, H = 692, lire = () => { const x = new Uint8Array(W * H * 4); g.readPixels(0, 0, W, H, g.RGBA, g.UNSIGNED_BYTE, x); return x; };
  const S = []; for (const t0 of [1, 3.5]) {
    pose(t0); for (let k = 0; k < 25; k++) { globe.redessiner(); window.__dessine = false; __t.boucle(performance.now()); await pause(40); } window.__dessine = true;
    for (const quoi of ['tout']) { window.__sol = quoi === 'sol';
    const f = []; for (let k = 0; k < 3; k++) { pose(t0 + k / 600); __t.dessiner(); f.push(lire()); }
    let n = 0; for (let i = 0; i < f[0].length; i += 4) { const d = (a, b) => Math.abs(a[i] - b[i]) + Math.abs(a[i + 1] - b[i + 1]) + Math.abs(a[i + 2] - b[i + 2]); if (d(f[0], f[2]) < 12 && d(f[0], f[1]) > 45) n++; } S.push(quoi + ' ' + (100 * n / W / H).toFixed(2)); if (quoi === 'tout') window.__img = __t.canvas.toDataURL(); }
    console.log('# scintille', t0, S.at(-1), Math.round(performance.now() - T0));
  }
  out.scintille = S; out.total = Math.round(performance.now() - T0); return out;
}, [sc, !!process.env.CHAUFFE, !!process.env.VITE]);
console.log(dos.split('/').pop(), sc, 'tuiles neuves', neuves, JSON.stringify(r));
writeFileSync(`${dos}/${sc}.png`, Buffer.from((await p.evaluate(() => window.__img)).split(',')[1], 'base64'));
await b.close();
