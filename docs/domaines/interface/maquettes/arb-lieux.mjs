// Maquette ARB : trois morceaux du vrai globe (niveau 10, un point tous les 3,7 m, 1,9 km de côté).
// node docs/domaines/interface/maquettes/arb-lieux.mjs <module (cairn.js)> <monde préparé> <lieux.jsonl> <sortie>
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs'; import { resolve } from 'node:path';
const [mod, monde, lieux, sortie] = process.argv.slice(2).map(p => resolve(p));
const m = await import(`${mod}/cairn.js`); await m.default({ module_or_path: readFileSync(`${mod}/cairn_bg.wasm`) });
const T = new m.Terrain(JSON.parse(readFileSync(`${monde}/monde.json`)).seed, readFileSync(`${monde}/climat.bin`));
const l = 10, C = 128, N = 131, K = 4, S = K * C; mkdirSync(sortie, { recursive: true });
const infos = {};
for (const L of readFileSync(lieux, 'utf8').trim().split('\n').map(x => JSON.parse(x))) {
  const I = Math.round(L.u * (1 << l)) - K / 2, J = Math.round(L.v * (1 << l)) - K / 2, H = new Float32Array(S * S), B = new Uint8Array(S * S);
  for (let a = 0; a < K; a++) for (let b = 0; b < K; b++) {
    const o = T.tuile(L.face, l, I + a, J + b), d = new DataView(o.buffer, o.byteOffset), mi = d.getFloat32(0, true), p = d.getFloat32(4, true);
    for (let j = 0; j < C; j++) for (let i = 0; i < C; i++) { const s = (j + 1) * N + i + 1, t = (b * C + j) * S + a * C + i; H[t] = mi + p * d.getUint16(8 + 2 * s, true); B[t] = o[8 + 2 * N * N + s]; }
  }
  writeFileSync(`${sortie}/${L.nom}.bin`, Buffer.concat([Buffer.from(H.buffer), Buffer.from(B)]));
  const n = {}; B.forEach(x => n[x] = (n[x] || 0) + 1); let mi = 1e9, ma = -1e9; H.forEach(h => { mi = Math.min(mi, h); ma = Math.max(ma, h); });
  infos[L.nom] = { lat: L.lat, lon: L.lon, bas: Math.round(mi), haut: Math.round(ma) }; console.log(L.nom, infos[L.nom], n);
}
writeFileSync(`${sortie}/lieux.json`, JSON.stringify(infos));
