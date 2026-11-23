// E3D-R : prépare un vrai relief (Terrarium, cirque de Gavarnie) au format de l'essai 3D.
// Usage : node relief.js <dossier dem> <dossier de sortie>
'use strict';
const fs = require('fs'), zlib = require('zlib'), path = require('path');
const [DEM, OUT] = process.argv.slice(2);
fs.mkdirSync(OUT, { recursive: true });

// Décodeur PNG minimal (8 bits, RGB ou RGBA, non entrelacé).
function png(fich) {
  const b = fs.readFileSync(fich); let o = 8, w, h, ct, idat = [];
  while (o < b.length) { const len = b.readUInt32BE(o), type = b.toString('ascii', o + 4, o + 8), d = b.subarray(o + 8, o + 8 + len);
    if (type === 'IHDR') { w = d.readUInt32BE(0); h = d.readUInt32BE(4); ct = d[9]; if (d[8] !== 8 || d[12]) throw new Error('PNG non géré'); }
    else if (type === 'IDAT') idat.push(d); o += 12 + len; }
  const bpp = ct === 6 ? 4 : ct === 2 ? 3 : (() => { throw new Error('type ' + ct); })();
  const raw = zlib.inflateSync(Buffer.concat(idat)), st = w * bpp, px = Buffer.alloc(h * st);
  for (let y = 0; y < h; y++) { const f = raw[y * (st + 1)], li = raw.subarray(y * (st + 1) + 1, (y + 1) * (st + 1));
    for (let x = 0; x < st; x++) { const a = x >= bpp ? px[y * st + x - bpp] : 0, up = y ? px[(y - 1) * st + x] : 0, c = x >= bpp && y ? px[(y - 1) * st + x - bpp] : 0;
      let v = li[x]; if (f === 1) v += a; else if (f === 2) v += up; else if (f === 3) v += (a + up) >> 1; else if (f === 4) { const p = a + up - c, pa = Math.abs(p - a), pb = Math.abs(p - up), pc = Math.abs(p - c); v += pa <= pb && pa <= pc ? a : pb <= pc ? up : c; }
      px[y * st + x] = v & 255; } }
  const alt = new Float32Array(w * h);
  for (let k = 0; k < w * h; k++) alt[k] = px[k * bpp] * 256 + px[k * bpp + 1] + px[k * bpp + 2] / 256 - 32768;
  return { w, h, alt };
}
function mosaique(dir, xs, ys) {
  const n = 256 * xs.length, alt = new Float32Array(n * n);
  xs.forEach((x, i) => ys.forEach((y, j) => { const t = png(path.join(dir, `${x}_${y}.png`)); for (let r = 0; r < 256; r++) alt.set(t.alt.subarray(r * 256, r * 256 + 256), (j * 256 + r) * n + i * 256); }));
  return { n, alt };
}
// z14 a un trou le long du méridien de Greenwich (tuiles vides) : on prend z13, suréchantillonné ×2.
const LAT = 42.70, M13 = 156543.03 * Math.cos(LAT * Math.PI / 180) / 2 ** 13;   // m par pixel à z13
const pres = mosaique(path.join(DEM, 'z13'), [4095, 4096], [3018, 3019]);
const loinB = mosaique(path.join(DEM, 'z11'), [1022, 1023, 1024, 1025], [753, 754, 755, 756]);
// Grille proche : 1 025 sommets (on répète la dernière ligne) ; lointaine : 1 024 → 501 (un sur deux).
const N = 1025, A = new Float32Array(N * N), m = pres.n;
for (let j = 0; j < N; j++) for (let i = 0; i < N; i++) { const x = Math.min(i / 2, m - 1.001), y = Math.min(j / 2, m - 1.001), ix = Math.floor(x), iy = Math.floor(y), fx = x - ix, fy = y - iy, g = (a, b) => pres.alt[b * m + a];
  A[j * N + i] = (g(ix, iy) * (1 - fx) + g(ix + 1, iy) * fx) * (1 - fy) + (g(ix, iy + 1) * (1 - fx) + g(ix + 1, iy + 1) * fx) * fy; }
const NL = 501, AL = new Float32Array(NL * NL);
for (let j = 0; j < NL; j++) for (let i = 0; i < NL; i++) AL[j * NL + i] = loinB.alt[Math.min(1023, j * 2) * 1024 + Math.min(1023, i * 2)];
const esp = M13 / 2, espL = M13 * 8;   // z11 = 4 × z13, un sur deux
const pente = (G, n, e, i, j) => { const h = (a, b) => G[Math.min(n - 1, Math.max(0, b)) * n + Math.min(n - 1, Math.max(0, a))];
  const gx = (h(i + 1, j) - h(i - 1, j)) / (2 * e), gz = (h(i, j + 1) - h(i, j - 1)) / (2 * e); return Math.atan(Math.hypot(gx, gz)) * 180 / Math.PI; };

// Écoulement (D8) : accumulation, rivières, chutes.
const ordre = Array.from({ length: N * N }, (_, k) => k).sort((a, b) => A[b] - A[a]);
const acc = new Float32Array(N * N).fill(1), aval = new Int32Array(N * N).fill(-1);
for (const k of ordre) { const i = k % N, j = (k / N) | 0; let best = -1, chute = 0;
  for (let dj = -1; dj <= 1; dj++) for (let di = -1; di <= 1; di++) { if (!di && !dj) continue; const a = i + di, b = j + dj; if (a < 0 || b < 0 || a >= N || b >= N) continue;
    const d = (A[k] - A[b * N + a]) / Math.hypot(di, dj); if (d > chute) { chute = d; best = b * N + a; } }
  if (best >= 0) { aval[k] = best; acc[best] += acc[k]; } }
const RIV = 1500;   // ≈ 0,07 km² de bassin

// Biomes (codes de l'essai) et couvert, par sommet : règles de dessin d'après l'altitude et la pente.
const hash = (x, y, s) => { let h = (x * 374761393 + y * 668265263 + s * 2246822519) | 0; h = Math.imul(h ^ (h >>> 13), 1274126177); return ((h ^ (h >>> 16)) >>> 0) / 4294967296; };
const lisse = (x, y, c, s) => { const fx = x / c, fy = y / c, ix = Math.floor(fx), iy = Math.floor(fy), tx = fx - ix, ty = fy - iy, sm = t => t * t * (3 - 2 * t);
  const a = hash(ix, iy, s), b = hash(ix + 1, iy, s), c2 = hash(ix, iy + 1, s), d = hash(ix + 1, iy + 1, s); return (a + (b - a) * sm(tx)) * (1 - sm(ty)) + (c2 + (d - c2) * sm(tx)) * sm(ty); };
function biome(alt, p, riv, x, y) {
  if (riv) return 12;
  const n = (lisse(x, y, 300, 7) - 0.5) * 250;
  if (alt + n > 2850 && p < 35) return 2;            // névé, glacier
  if (alt + n > 2350) return 3;                        // pelouse rase, éboulis
  if (alt + n > 1850) return 7;                        // estive
  if (alt + n > 1350) return 4;                        // sapinière, pins
  return 8;                                            // hêtraie
}
function couvert(b, p, x, y) { if (b !== 4 && b !== 8) return 0; if (p > 38) return 0; const g = lisse(x, y, 60, 3); return Math.max(0, Math.min(1, (g - 0.25) * 1.6)) * (p > 28 ? 0.4 : 1); }
const bio = new Uint8Array(N * N), can = new Uint8Array(N * N), P = new Float32Array(N * N);
for (let j = 0; j < N; j++) for (let i = 0; i < N; i++) { const k = j * N + i, x = i * esp, y = j * esp; P[k] = pente(A, N, esp, i, j); bio[k] = biome(A[k], P[k], acc[k] > RIV, x, y); can[k] = Math.round(couvert(bio[k], P[k], x, y) * 255); }
const bioL = new Uint8Array(NL * NL), canL = new Uint8Array(NL * NL);
for (let j = 0; j < NL; j++) for (let i = 0; i < NL; i++) { const k = j * NL + i, x = i * espL, y = j * espL, p = pente(AL, NL, espL, i, j); bioL[k] = biome(AL[k], p, false, x, y); canL[k] = Math.round(couvert(bioL[k], p, x, y) * 255); }

// Décor : arbres, buissons, rochers, et rideaux d'eau des chutes ; positions en tuiles de 2 m × 16.
const T = 2, nT = Math.floor((N - 1) * esp / T), dec = [];
const at = (G, n, e, x, y) => { const i = Math.min(n - 1, Math.round(x / e)), j = Math.min(n - 1, Math.round(y / e)); return j * n + i; };
// Grottes : au pied des parois, là où le sol redevient doux sous une pente très raide.
const grottes = [];
for (let j = 60; j < N - 60 && grottes.length < 6; j += 3) for (let i = 60; i < N - 60 && grottes.length < 6; i += 3) {
  const k = j * N + i; if (P[k] > 22 || bio[k] === 12 || A[k] > 2300) continue;
  let best = 0, dir = null;
  for (let a = 0; a < 8; a++) { const dx = Math.cos(a * Math.PI / 4), dz = Math.sin(a * Math.PI / 4), q = at(A, N, esp, i * esp + dx * 25, j * esp + dz * 25);
    if (P[q] > 48 && A[q] - A[k] > 12 && P[q] > best) { best = P[q]; dir = [dx, dz]; } }
  if (dir && grottes.every(g => Math.hypot(g[0] - i * esp, g[1] - j * esp) > 1500)) grottes.push([i * esp + dir[0] * 9, j * esp + dir[1] * 9, Math.atan2(-dir[0], -dir[1])]);
}
let nbArb = 0, nbRoc = 0, nbChute = 0;
for (let ty = 0; ty < nT; ty++) for (let tx = 0; tx < nT; tx++) {
  const x = tx * T + T / 2, y = ty * T + T / 2, k = at(A, N, esp, x, y), b = bio[k], p = P[k], r = hash(tx, ty, 11);
  const ox = Math.floor((tx + 0.2 + 0.6 * hash(tx, ty, 12)) * 16), oy = Math.floor((ty + 0.2 + 0.6 * hash(tx, ty, 13)) * 16);
  const c = can[k] / 255;
  if (grottes.some(g => Math.hypot(g[0] - x, g[1] - y) < 30)) continue;   // dégager l'entrée des grottes
  if ((b === 4 || b === 8) && r < 0.11 * c) { dec.push(ox, oy, b === 4 ? 1 : (hash(tx, ty, 14) < 0.12 ? 1 : 0), Math.floor(hash(tx, ty, 15) * 8)); nbArb++; }
  else if ((b === 7 || b === 4 || b === 8) && r > 0.996 - 0.004 * (1 - c) && p < 35) dec.push(ox, oy, 3, Math.floor(hash(tx, ty, 16) * 8));
  else if ((b === 3 || p > 30) && b !== 12 && r > 0.994) { dec.push(ox, oy, 6, Math.floor(hash(tx, ty, 17) * 8)); nbRoc++; }
}
// Chutes : une colonne d'eau par maille là où un torrent tombe de plus de 1,1 m par mètre (≈ 48°).
for (let k = 0; k < N * N; k++) { if (acc[k] <= RIV * 3 || aval[k] < 0) continue; const i = k % N, j = (k / N) | 0, a = aval[k], d = Math.hypot(a % N - i, ((a / N) | 0) - j) * esp;
  // Colonne posée au pied (la maille aval), haute de la chute jusqu'à la maille amont (variante = mètres).
  const chute = A[k] - A[a];
  // Variante : direction de la maille amont (3 bits, D8) et dénivelé / 2 m (5 bits).
  if (chute / d > 1.1) { const ai = a % N, aj = (a / N) | 0, x = ai * esp, y = aj * esp, D8 = [[1, 0], [1, 1], [0, 1], [-1, 1], [-1, 0], [-1, -1], [0, -1], [1, -1]];
    const dir = D8.findIndex(([u, w]) => u === i - ai && w === j - aj);
    dec.push(Math.floor(x / T * 16), Math.floor(y / T * 16), 10, (Math.min(31, Math.round(chute / 2)) << 3) | dir); nbChute++; } }

// Le camp : l'endroit le plus plat sous 1 800 m, plutôt près du centre.
let campK = -1, campS = 1e9;
for (let j = 40; j < N - 40; j += 2) for (let i = 40; i < N - 40; i += 2) { const k = j * N + i; if (A[k] > 1800 || bio[k] === 12) continue;
  let s = 0; for (let dj = -8; dj <= 8; dj += 4) for (let di = -8; di <= 8; di += 4) s += P[(j + dj) * N + i + di] + (acc[(j + dj) * N + i + di] > RIV ? 30 : 0);
  s += Math.hypot(i - N / 2, j - N / 2) * 0.02; if (s < campS) { campS = s; campK = k; } }
const camp = [(campK % N) * esp, ((campK / N) | 0) * esp];

const ecrit = (f, a, b, c) => { const buf = Buffer.concat([Buffer.from(a.buffer), Buffer.from(b), Buffer.from(c)]); fs.writeFileSync(path.join(OUT, f), buf.toString('base64')); };
ecrit('pres.txt', A, bio, can); ecrit('loin.txt', AL, bioL, canL);
const db = Buffer.alloc(dec.length / 4 * 6); for (let k = 0; k < dec.length / 4; k++) { db.writeUInt16LE(dec[k * 4], k * 6); db.writeUInt16LE(dec[k * 4 + 1], k * 6 + 2); db[k * 6 + 4] = dec[k * 4 + 2]; db[k * 6 + 5] = dec[k * 4 + 3]; }
fs.writeFileSync(path.join(OUT, 'decor.txt'), db.toString('base64'));
const offX = (-1792 * M13) / T, offY = (-1536 * M13) / T;   // origine du lointain par rapport au proche, en tuiles
const meta = { source: 'Terrarium (Mapzen, AWS Open Data), cirque de Gavarnie, Pyrénées', tuile_m: T,
  pres: { x0: 0, y0: 0, n: N, pas: esp / T }, loin: { x0: offX, y0: offY, n: NL, pas: espL / T }, decor: db.length / 6, camp, grottes };
fs.writeFileSync(path.join(OUT, 'meta.json'), JSON.stringify(meta));
let mn = 1e9, mx = -1e9; for (const v of A) { mn = Math.min(mn, v); mx = Math.max(mx, v); }
console.log(`proche ${N}² à ${esp.toFixed(2)} m (${((N - 1) * esp / 1000).toFixed(1)} km), altitudes ${mn.toFixed(0)}-${mx.toFixed(0)} m ; arbres ${nbArb}, rochers ${nbRoc}, chutes ${nbChute}, grottes ${grottes.length}, camp ${camp.map(v => v.toFixed(0))} (${A[campK].toFixed(0)} m)`);
let raide = 0; for (const p of P) if (p > 60) raide++; console.log(`sommets à plus de 60° : ${(100 * raide / P.length).toFixed(2)} %`);
