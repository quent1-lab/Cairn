// Un fil de fond de la page du globe : rouvre le monde (graine et paquet de climat) et rend des tuiles de terrain.
import init, { Terrain } from '/monde/cairn.js';
let terrain;
onmessage = async ({ data: m }) => {
  try {
    if (m.graine) { await init(); terrain = new Terrain(m.graine, new Uint8Array(m.climat)); return postMessage({ pret: true }); }
    const o = terrain.tuile(m.f, m.l, m.i, m.j);
    postMessage({ cle: m.cle, brut: o.buffer }, [o.buffer]);
  } catch (e) { postMessage({ cle: m.cle, erreur: String(e.message || e) }); }
};
