// La planche des plantes du globe (ARB) : à chaque point, l'orientation du feuillage (rouge, vert) et la matière (bleu :
// 0 feuillage, 128 fleur, 255 bois), pour que le soleil l'éclaire. Dessinée une fois, par un fil de fond.
// Colonnes : 0 feuillu, 1 conifère, 2 palmier, 3 buisson, 4 vide (les rochers sont des volumes), 5 acacia ; 8 variantes.
export const PLANCHE = { l: 128 * 6, h: 192 * 8 };
const h2 = (i, j, s) => { let h = Math.imul(i, 374761393) ^ Math.imul(j, 668265263) ^ Math.imul(s, 1274126177); h = Math.imul(h ^ h >>> 13, 1103515245); h ^= h >>> 16; return (h >>> 0) / 4294967296; };
const vn = (x, y, s) => { const i = Math.floor(x), j = Math.floor(y); let u = x - i, v = y - j; u = u * u * (3 - 2 * u); v = v * v * (3 - 2 * v); const a = h2(i, j, s), b = h2(i + 1, j, s), c = h2(i, j + 1, s), d = h2(i + 1, j + 1, s); return a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v; };
// Les masses de feuillage : centre et rayons, dans une case de 24 × 36.
const FEUILLUS = [
  [[12, 11, 9, 8], [7, 15, 5.5, 5], [17, 15, 5.5, 5]], [[12, 8, 4.6, 6.5], [12, 15, 4.6, 6], [12, 21, 3.6, 4]],
  [[12, 10, 6.5, 7], [8, 16, 4.6, 4.6], [16, 15, 4.6, 5]], [[12, 12, 9.5, 9.5], [6.5, 17, 5, 4.6], [17.5, 17, 5, 4.6]],
  [[12, 20, 4.8, 5], [10, 24, 3, 3], [14, 23, 3, 3.4]], [], [[12, 15, 7, 6], [7.5, 18, 4.5, 4], [16.5, 18, 4.5, 4]],
  [[12, 9, 8, 7], [7, 16, 6, 5.4], [17, 16, 6, 5.4], [12, 19, 6, 4.6]]];
const masses = (k, v) => k === 0 ? FEUILLUS[v] : k === 3 ? [[12, 29 - v % 3, 5 + v % 3, 5], [8, 31.5, 3 + v % 2, 3.2], [16, 31.5, 3.2, 3.2]]
  : [[12, 9, 10.5, 2.8], [6.5, 11.5, 5.2, 2.1], [17.5, 12 + v % 2, 5.2, 2.1], [12, 6.6, 6, 2.2]];
const TRONC = [[17, .95], [30, .8], [12, .7], null, null, [11, .7]];
export function dessinerPlanche() {
  const { l, h } = PLANCHE, P = new Uint8Array(l * h * 4);
  for (const k of [0, 1, 2, 3, 5]) for (let v = 0; v < 8; v++) for (let py = 0; py < 192; py++) for (let px = 0; px < 128; px++) {
    const x = (px + .5) / 128 * 24, y = (py + .5) / 192 * 36, g1 = vn(x * 1.5, y * 1.5, 40 + k * 8 + v) - .5, g2 = vn(x * 3.7, y * 3.7, 41 + k * 8 + v) - .5;
    let n = null, bois = false;
    if (k === 1) {
      const et = 4 + v % 3, la = .44 + v % 4 * .05;
      for (let e = 0; e < et; e++) { const haut = 30 / et + 3, t = (y - 2 - v % 3 - e * 26 / et) / haut, w = t * haut * (la + e * .045) * (1 + .5 * g2) + .25; if (t >= 0 && t <= 1 && Math.abs(x - 12) <= w) n = [(x - 12) / w * .85 + g1 * .7, .62 - t * .75 + g2 * .6]; }
    } else if (k === 2) {
      for (let a = 0; a < 9; a++) { const an = a * .698 + v * .31, ux = Math.cos(an), m = (x - 12) / ux / (8.6 + v % 3 * .6); if (m >= 0 && m <= 1 && Math.abs(y - 9 + Math.sin(an) * 2.6 * m + 4.4 * m - 8.5 * m * m) < 1.35 * (1 - m * .75)) n = [ux * .5 * m + g1 * .3, .75 - m * .9 + g2 * .4]; }
    } else for (const [bx, by, rx, ry] of masses(k, v)) {
      const dx = (x - bx) / rx, dy = (y - by) / ry;
      if (Math.hypot(dx, dy) + g1 * .42 + g2 * .29 < 1) { const c = g2 * .9 - dy; if (!n || c > n[1] - .25) n = [dx + g1 * .9, c]; }
    }
    if (!n && TRONC[k]) {
      const sec = k === 0 && v === 5, w = TRONC[k][1] * (k === 0 && v === 4 ? .85 : 1), tx = k === 2 ? 12 + Math.sin((35 - y) / 9) * (1 + v % 3) * .6 : k === 5 && y < 22 ? 12 + Math.sign(x - 12) * (22 - y) * .22 : 12;
      if (sec) for (const [by, sg] of [[13, -1], [11, 1], [18, -1], [16, 1], [23, -1]]) { const t = (x - 12) * sg; if (t > 0 && t < 7 && Math.abs(y - by + t * .7) < .5) n = [0, .5]; }
      if (y >= (sec ? 7 : TRONC[k][0]) && y < 35.6 && Math.abs(x - tx) < w + Math.max(0, y - 33) * .25) n = [(x - tx) / w * .8, .1];
      bois = !!n;
    }
    if (!n) continue;
    const o = ((v * 192 + py) * l + k * 128 + px) * 4, oct = z => Math.max(0, Math.min(255, 127.5 + z * 127));
    P[o] = oct(n[0]); P[o + 1] = oct(n[1]); P[o + 2] = bois ? 255 : k === 3 && [1, 2, 4, 5, 7].includes(v) && h2(x * 1.7 | 0, y * 1.7 | 0, v) > .86 ? 128 : 0; P[o + 3] = 255;
  }
  return P;
}
