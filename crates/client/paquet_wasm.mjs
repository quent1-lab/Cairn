// J2-e, e2 : le paquet de climat écrit en natif et relu en WASM donne-t-il les mêmes tuiles ? Et à quel coût ?
// node crates/client/paquet_wasm.mjs <dossier du module (cairn.js)> <dossier du monde préparé>
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
const [mod, monde] = process.argv.slice(2).map(p => resolve(p));
const { default: init, Terrain } = await import(`${mod}/cairn.js`);
await init({ module_or_path: readFileSync(`${mod}/cairn_bg.wasm`) });
const M = JSON.parse(readFileSync(`${monde}/monde.json`)), climat = readFileSync(`${monde}/climat.bin`);
let t = performance.now(); const T = new Terrain(M.seed, climat);
console.log(`paquet de ${(climat.length / 1e6).toFixed(1)} Mo relu en ${(performance.now() - t).toFixed(0)} ms`);
let n = 0, faux = 0;
for (let f = 0; f < 6; f++) for (const [l, i, j] of [[0, 0, 0], [1, 1, 0], [2, 3, 1], [3, 0, 7], [3, 4, 4], [3, 7, 2]]) {
  n++; if (Buffer.compare(Buffer.from(T.tuile(f, l, i, j)), readFileSync(`${monde}/${l}_${f}_${i}_${j}.bin`))) { faux++; console.log(`différente : ${l}_${f}_${i}_${j}`); }
}
console.log(`${n - faux} tuiles sur ${n} identiques octet pour octet`);
for (const l of [4, 6, 9]) { const m = []; for (let k = 0; k < 12; k++) { const c = (1 << l) >> 1; t = performance.now(); T.tuile(k % 6, l, c + k, c - k + 1 & (1 << l) - 1); m.push(performance.now() - t); } m.sort((a, b) => a - b); console.log(`niveau ${l} : ${m[6].toFixed(0)} ms par tuile (médiane), ${m[11].toFixed(0)} au pire`); }
for (const [nom, g, p] of [['autre graine', '42', climat], ['paquet tronqué', M.seed, climat.subarray(0, 5000)]]) { let r = 'ACCEPTÉ, à tort'; try { new Terrain(g, p); } catch (e) { r = `refusé (${e.message})`; } console.log(`${nom} : ${r}`); }
process.exit(faux ? 1 : 0);
