// Documentation : le graphe des modèles (doc/modeles.json), une fiche par
// modèle, l'intérieur d'un modèle (ses étapes et les modèles voisins), une vue
// liste pour les écrans étroits. Liens directs : /doc/#<modèle> pour le
// choisir, /doc/#dans-<modèle> pour y entrer.

const NS = "http://www.w3.org/2000/svg";
const W = 196, H = 64; // taille d'un nœud dans le repère du graphe
const ETATS = {
  branche: ["branche", "tourne dans la simulation"],
  ombre: ["ombre", "à l'essai, ne décide encore rien"],
  gare: ["gare", "écrit, éteint pour l'instant"],
};

const $ = (id) => document.getElementById(id);
const svgEl = (tag, attrs = {}, parent) => {
  const e = document.createElementNS(NS, tag);
  for (const [k, v] of Object.entries(attrs)) e.setAttribute(k, v);
  if (parent) parent.append(e);
  return e;
};
const html = (tag, cls, text) => {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (text !== undefined) e.textContent = text;
  return e;
};

// Contour aux coins crénelés, comme les blocs du site.
function boite(x, y, w, h, s = 3) {
  return `M${x + s},${y} H${x + w - s} V${y + s} H${x + w} V${y + h - s} H${x + w - s} V${y + h} ` +
    `H${x + s} V${y + h - s} H${x} V${y + s} H${x + s} Z`;
}

// Point où la droite issue du centre (cx, cy) vers (tx, ty) sort du nœud.
function bord(cx, cy, tx, ty, marge = 4) {
  const dx = tx - cx, dy = ty - cy;
  const k = Math.min((W / 2 + marge) / Math.abs(dx || 1e-9), (H / 2 + marge) / Math.abs(dy || 1e-9));
  return [cx + dx * k, cy + dy * k];
}

// Coupe un nom en deux lignes au blanc le plus proche du milieu.
function lignes(nom) {
  if (nom.length <= 16) return [nom];
  const mi = nom.length / 2;
  let best = -1;
  for (let i = 0; i < nom.length; i++) if (nom[i] === " " && (best < 0 || Math.abs(i - mi) < Math.abs(best - mi))) best = i;
  return best < 0 ? [nom] : [nom.slice(0, best), nom.slice(best + 1)];
}

let DATA, PAR_ID;
// La scène affichée : les nœuds et les liens dessinés, et le modèle dont on
// voit l'intérieur (null au niveau des modèles).
const scene = { noeuds: [], liens: [], dedans: null };

// Dessine une scène : nœuds { id, nom, x, y, cls, ouvrable, clic, double } et
// liens { de, vers, quoi, cls }, avec un cadre éventuel autour des étapes.
function dessiner(noeuds, liens, cadre) {
  const svg = $("svg");
  svg.replaceChildren();
  const defs = svgEl("defs", {}, svg);
  for (const [id, cls] of [["f-base", "fleche-base"], ["f-entre", "fleche-entre"], ["f-sort", "fleche-sort"]]) {
    const m = svgEl("marker", { id, viewBox: "0 0 8 8", refX: 7, refY: 4, markerWidth: 7, markerHeight: 7, orient: "auto-start-reverse" }, defs);
    svgEl("path", { d: "M0,0 L8,4 L0,8 Z", class: cls }, m);
  }
  if (cadre) {
    svgEl("path", { class: "cadre", d: boite(cadre.x, cadre.y, cadre.w, cadre.h, 6) }, svg);
    svgEl("text", { class: "cadre-titre", x: cadre.x + 16, y: cadre.y + cadre.h - 14 }, svg).textContent = cadre.titre;
  }
  const gl = svgEl("g", {}, svg), gn = svgEl("g", {}, svg), gt = svgEl("g", {}, svg);
  const parId = Object.fromEntries(noeuds.map((n) => [n.id, n]));
  const paires = new Set(liens.map((l) => `${l.de}>${l.vers}`));
  for (const l of liens) {
    const a = parId[l.de], b = parId[l.vers];
    // Deux liens de sens contraire entre les mêmes nœuds : on les écarte.
    const double = paires.has(`${l.vers}>${l.de}`);
    const [x1, y1] = bord(a.x, a.y, b.x, b.y, 2), [x2, y2] = bord(b.x, b.y, a.x, a.y, 8);
    const nx = -(y2 - y1), ny = x2 - x1, n = Math.hypot(nx, ny) || 1;
    // Courbure : on écarte deux liens de sens contraire, et l'on courbe un lien
    // dont la droite heurterait un autre nœud (le moins d'obstacles gagne).
    const autres = noeuds.filter((x) => x !== a && x !== b);
    const heurts = (off) => {
      const cx = (x1 + x2) / 2 + nx / n * off, cy = (y1 + y2) / 2 + ny / n * off;
      let k = 0;
      for (let i = 1; i < 20; i++) {
        const t = i / 20, u = 1 - t;
        const px = u * u * x1 + 2 * u * t * cx + t * t * x2, py = u * u * y1 + 2 * u * t * cy + t * t * y2;
        if (autres.some((o) => Math.abs(px - o.x) < W / 2 + 6 && Math.abs(py - o.y) < H / 2 + 6)) k++;
      }
      return k;
    };
    let off = double ? 26 : 0;
    if (heurts(off) > 0) {
      let mieux = heurts(off);
      for (const essai of [70, -70, 120, -120, 180, -180]) {
        const h = heurts(essai);
        if (h < mieux) { mieux = h; off = essai; }
        if (h === 0) break;
      }
    }
    const mx = (x1 + x2) / 2 + nx / n * off, my = (y1 + y2) / 2 + ny / n * off;
    const g = svgEl("g", { class: "lien" + (l.cls ? ` ${l.cls}` : "") }, gl);
    l.g = g;
    l.chemin = svgEl("path", { d: `M${x1},${y1} Q${mx},${my} ${x2},${y2}`, "marker-end": "url(#f-base)" }, g);
    // Étiquette au milieu de la courbe ; entre voisins d'une même rangée (ou
    // colonne), sortie de l'intervalle pour ne pas couvrir les nœuds.
    // Le long de la courbe, le premier point qui ne tombe pas sur un nœud.
    const surCourbe = (t) => {
      const u = 1 - t;
      return [u * u * x1 + 2 * u * t * mx + t * t * x2, u * u * y1 + 2 * u * t * my + t * t * y2];
    };
    const libre = ([px, py]) => !noeuds.some((o) => Math.abs(px - o.x) < W / 2 + 40 && Math.abs(py - o.y) < H / 2 + 10);
    let [lx, ly] = surCourbe(0.5), ancre = "middle";
    for (const t of [0.5, 0.4, 0.6, 0.3, 0.7, 0.25, 0.75]) {
      const pt = surCourbe(t);
      if (libre(pt)) { [lx, ly] = pt; break; }
    }
    if (off === 0 && Math.abs(b.y - a.y) < 30) ly += b.x > a.x ? -(H / 2 + 12) : H / 2 + 14;
    else if (off === 0 && Math.abs(b.x - a.x) < 30) { lx += b.y > a.y ? 10 : -10; ancre = b.y > a.y ? "start" : "end"; }
    l.etiquette = svgEl("text", { class: "etiquette", x: lx, y: ly, "text-anchor": ancre }, gt);
    l.etiquette.textContent = l.quoi;
    svgEl("title", {}, g).textContent = `${a.nom} → ${b.nom} : ${l.quoi}`;
  }
  for (const n of noeuds) {
    const g = svgEl("g", { class: "noeud" + (n.cls ? ` ${n.cls}` : ""), tabindex: 0, role: "button", "aria-label": n.nom }, gn);
    svgEl("path", { class: "boite", d: boite(n.x - W / 2, n.y - H / 2, W, H) }, g);
    const ls = lignes(n.nom);
    ls.forEach((txt, i) => { svgEl("text", { x: n.x, y: n.y + (i - (ls.length - 1) / 2) * 20 }, g).textContent = txt; });
    if (n.ouvrable) svgEl("text", { class: "marque-dedans", x: n.x + W / 2 - 12, y: n.y - H / 2 + 13 }, g).textContent = "+";
    g.addEventListener("click", () => n.clic());
    g.addEventListener("dblclick", () => n.double?.());
    g.addEventListener("keydown", (e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); n.clic(); } });
    n.g = g;
  }
  scene.noeuds = noeuds;
  scene.liens = liens;
  $("graphe").classList.remove("actif");
  // À l'intérieur d'un modèle, les liens sont peu nombreux : on les nomme tous.
  $("graphe").classList.toggle("dedans", !!cadre);
}

// Met en avant un nœud, ses liens entrants (bleus) et sortants (orange).
function allumer(id) {
  $("graphe").classList.add("actif");
  for (const n of scene.noeuds) { n.g.classList.toggle("choisi", n.id === id); n.g.classList.remove("voisin"); }
  const parId = Object.fromEntries(scene.noeuds.map((n) => [n.id, n]));
  for (const l of scene.liens) {
    const entre = l.vers === id, sort = l.de === id;
    l.g.classList.toggle("entre", entre);
    l.g.classList.toggle("sort", sort);
    l.chemin.setAttribute("marker-end", entre ? "url(#f-entre)" : sort ? "url(#f-sort)" : "url(#f-base)");
    l.etiquette.classList.toggle("vu", entre || sort);
    if (entre) parId[l.de].g.classList.add("voisin");
    if (sort) parId[l.vers].g.classList.add("voisin");
  }
}

function bouton(texte, action, cls = "lien-modele") {
  const b = html("button", cls, texte);
  b.type = "button";
  b.addEventListener("click", action);
  return b;
}

function ligneFlux(nomCible, quoi, action) {
  const li = html("li");
  li.append(bouton(nomCible, action), html("span", null, ` · ${quoi}`));
  return li;
}

function pastille(etat) {
  const [cls, mot] = ETATS[etat] || ETATS.branche;
  return html("span", `pastille ${cls}`, mot);
}

function blocCode(fichiers, fonctions, constantes) {
  const frag = [];
  if (constantes?.length) {
    frag.push(html("h3", null, "Les nombres qui comptent"));
    const ul = html("ul");
    for (const c of constantes) {
      const li = html("li");
      li.append(html("code", null, `${c.code} = ${c.valeur}`), html("span", null, ` · ${c.sens}`));
      ul.append(li);
    }
    frag.push(ul);
  }
  if (fichiers?.length || fonctions?.length) {
    frag.push(html("h3", null, "Dans le code"));
    const ul = html("ul");
    (fichiers || []).forEach((x) => { const li = html("li"); li.append(html("code", null, x)); ul.append(li); });
    (fonctions || []).forEach((x) => { const li = html("li"); li.append(html("code", null, `${x}()`)); ul.append(li); });
    frag.push(ul);
  }
  return frag;
}

// ── Niveau des modèles ──────────────────────────────────────────────────

function vueModeles(selection) {
  scene.dedans = null;
  fil(null);
  const noeuds = DATA.modeles.map((m) => ({
    id: m.id, nom: m.nom, x: m.x, y: m.y, ouvrable: !!m.interieur,
    clic: () => choisirModele(m.id), double: m.interieur ? () => entrer(m.id) : null,
  }));
  const liens = DATA.liens.map((l) => ({ ...l, cls: l.discret ? "discret" : "" }));
  dessiner(noeuds, liens, null);
  if (selection) choisirModele(selection);
  else {
    $("fiche").replaceChildren(html("p", "vide", "Treize modèles font tourner Cairn ; chaque flèche dit ce que l'un donne à l'autre. Cliquer un modèle pour le lire : ses liens s'allument, en bleu ce qu'il reçoit, en orange ce qu'il donne. Double-cliquer (ou « Entrer dans le modèle ») pour voir ses étapes."));
    versHash("");
  }
}

function choisirModele(id) {
  const m = PAR_ID[id];
  if (!m) return;
  allumer(id);
  versHash(id);
  const f = $("fiche");
  f.replaceChildren();
  f.append(html("h2", null, m.nom));
  const meta = html("div", "meta");
  meta.append(pastille(m.etat), html("span", null, m.cadence));
  f.append(meta, html("p", null, m.resume));
  if (m.interieur) f.append(bouton("Entrer dans le modèle", () => entrer(id), "bouton cren"));
  const entrees = DATA.liens.filter((l) => l.vers === id), sorties = DATA.liens.filter((l) => l.de === id);
  if (entrees.length) {
    f.append(html("h3", null, "Ce qu'il reçoit"));
    const ul = html("ul"); entrees.forEach((l) => ul.append(ligneFlux(PAR_ID[l.de].nom, l.quoi, () => choisirModele(l.de)))); f.append(ul);
  }
  if (sorties.length) {
    f.append(html("h3", null, "Ce qu'il donne"));
    const ul = html("ul"); sorties.forEach((l) => ul.append(ligneFlux(PAR_ID[l.vers].nom, l.quoi, () => choisirModele(l.vers)))); f.append(ul);
  }
  f.append(...blocCode(m.fichiers, m.fonctions, m.constantes));
  if (!m.interieur) f.append(html("p", "sous", "L'intérieur de ce modèle n'est pas encore décrit."));
}

// ── Intérieur d'un modèle ───────────────────────────────────────────────

function entrer(id) {
  const m = PAR_ID[id];
  if (!m?.interieur) return;
  scene.dedans = id;
  fil(m);
  const int = m.interieur;
  const noeuds = [
    ...int.externes.map((e) => ({
      id: `@${e.id}`, nom: PAR_ID[e.id].nom, x: e.x, y: e.y, cls: "externe",
      clic: () => choisirExterne(e.id), double: () => vueModeles(e.id),
    })),
    ...int.noeuds.map((n) => ({
      id: n.id, nom: n.nom, x: n.x, y: n.y, cls: n.etat === "ombre" ? "ombre" : "",
      clic: () => choisirEtape(n.id),
    })),
  ];
  const liens = int.liens.map((l) => ({ ...l, cls: l.ombre ? "ombre" : "" }));
  // Le cadre entoure les étapes ; les modèles voisins restent dehors.
  const xs = int.noeuds.map((n) => n.x), ys = int.noeuds.map((n) => n.y);
  const cadre = {
    x: Math.min(...xs) - W / 2 - 30, y: Math.min(...ys) - H / 2 - 48,
    w: Math.max(...xs) - Math.min(...xs) + W + 60, h: Math.max(...ys) - Math.min(...ys) + H + 70,
    titre: m.nom,
  };
  dessiner(noeuds, liens, cadre);
  versHash(`dans-${id}`);
  const f = $("fiche");
  f.replaceChildren(html("h2", null, m.nom));
  f.append(html("p", null, "Les étapes du modèle sont dans le cadre ; les modèles voisins, en pointillés dehors, disent d'où vient ce qu'il lit et où part ce qu'il produit. Cliquer une étape pour la lire."));
  if (id === "decision") f.append(blocVivant());
  f.append(...blocCode(m.fichiers, [], m.constantes));
  f.append(bouton("Revenir à tous les modèles", () => vueModeles(id), "bouton cren"));
  if (id === "decision") vivant(null);
}

// ── Un humain du monde en cours, en direct (/api/humain) ────────────────

let vivantId = null, vivantMinuterie = null;

function blocVivant() {
  const d = html("section", "vivant cren");
  d.id = "vivant";
  d.append(html("p", "vide", "Lecture d'un humain du monde en cours…"));
  return d;
}

const BESOINS = [["faim", "Faim"], ["soif", "Soif"], ["fatigue", "Fatigue"], ["froid", "Froid"], ["sante", "Santé"]];

function barre(frac, cls) {
  const b = html("span", `barre ${cls ?? ""}`);
  const i = html("i");
  i.style.width = `${Math.round(Math.max(0, Math.min(1, frac)) * 100)}%`;
  b.append(i);
  return b;
}

async function vivant(id) {
  clearTimeout(vivantMinuterie);
  const zone = $("vivant");
  if (!zone) return;
  let h;
  try {
    h = await (await fetch(`/api/humain${id !== null ? `?id=${id}` : ""}`, { cache: "no-store" })).json();
  } catch {
    zone.replaceChildren(html("p", "vide", "Le serveur ne répond pas : cet exemple vivant n'est visible que quand un monde tourne."));
    return;
  }
  if (!$("vivant")) return;
  if (!h.trouve) { vivant(null); return; }
  vivantId = h.id;
  const t = html("div", "vivant-tete");
  t.append(html("h3", null, "Un humain en ce moment"));
  const autre = bouton("Un autre humain", () => vivant(h.suivant));
  t.append(autre);
  zone.replaceChildren(t);
  const qui = `${h.nom}, ${h.femme ? "une femme" : "un homme"} de ${h.age} ans${h.clan ? `, des ${h.clan}` : ", sans clan"}`;
  zone.append(html("p", null, h.tache ? `${qui}. ${h.femme ? "Elle" : "Il"} est en train de ${h.tache}.` : `${qui}.`));
  const ul = html("ul", "besoins");
  for (const [k, nom] of BESOINS) {
    const li = html("li");
    li.append(html("span", null, nom), barre(h.besoins[k], k === "sante" ? "sante" : ""), html("span", "chiffre", h.besoins[k].toFixed(2)));
    ul.append(li);
  }
  zone.append(ul);
  zone.append(html("p", "sous", `S'il délibérait maintenant, voici ses ${h.motifs.length} tâches les plus probables (sur ${h.motifs_total}) et sa chance de tirer chacune :`));
  const mo = html("ul", "motifs");
  // Une même tâche peut venir deux fois avec deux cibles (dormir sur place, ou
    // au campement) : on les distingue par la distance.
    const vues = {};
    h.motifs.forEach((m) => { vues[m.tache] = (vues[m.tache] ?? 0) + 1; });
    for (const m of h.motifs) if (vues[m.tache] > 1) m.tache += m.km < 0.05 ? " (sur place)" : ` (à ${m.km.toLocaleString("fr-FR", { maximumFractionDigits: 1 })} km)`;
    h.motifs.forEach((m, i) => {
    const li = html("li", i === 0 ? "premier" : "");
    li.append(html("span", null, m.tache), barre(m.chance), html("span", "chiffre", `${Math.round(m.chance * 100)} %`));
    li.title = `note ${m.note.toFixed(3)} · cible à ${m.km.toFixed(2)} km`;
    mo.append(li);
  });
  zone.append(mo);
  vivantMinuterie = setTimeout(() => vivant(vivantId), 5000);
}

function choisirEtape(eid) {
  const m = PAR_ID[scene.dedans];
  const etapes = m.interieur.noeuds;
  const n = etapes.find((x) => x.id === eid);
  allumer(eid);
  const f = $("fiche");
  f.replaceChildren();
  f.append(html("span", "sous", m.nom), html("h2", null, n.nom));
  if (n.etat) { const meta = html("div", "meta"); meta.append(pastille(n.etat)); f.append(meta); }
  f.append(html("p", null, n.resume));
  const nomDe = (id) => id.startsWith("@") ? PAR_ID[id.slice(1)].nom : etapes.find((x) => x.id === id).nom;
  const aller = (id) => id.startsWith("@") ? () => choisirExterne(id.slice(1)) : () => choisirEtape(id);
  const entrees = m.interieur.liens.filter((l) => l.vers === eid), sorties = m.interieur.liens.filter((l) => l.de === eid);
  if (entrees.length) {
    f.append(html("h3", null, "Ce qu'elle reçoit"));
    const ul = html("ul"); entrees.forEach((l) => ul.append(ligneFlux(nomDe(l.de), l.quoi, aller(l.de)))); f.append(ul);
  }
  if (sorties.length) {
    f.append(html("h3", null, "Ce qu'elle donne"));
    const ul = html("ul"); sorties.forEach((l) => ul.append(ligneFlux(nomDe(l.vers), l.quoi, aller(l.vers)))); f.append(ul);
  }
  f.append(...blocCode([], n.fonctions, []));
}

function choisirExterne(id) {
  allumer(`@${id}`);
  const v = PAR_ID[id];
  const f = $("fiche");
  f.replaceChildren(html("span", "sous", "Modèle voisin"), html("h2", null, v.nom), html("p", null, v.resume));
  f.append(bouton(`Aller à ${v.nom}`, () => vueModeles(id), "bouton cren"));
  if (v.interieur) f.append(bouton(`Entrer dans ${v.nom}`, () => entrer(id)));
}

// ── Fil d'Ariane, liste, bascule, adresse ───────────────────────────────

function fil(m) {
  const nav = $("fil");
  nav.replaceChildren();
  if (!m) { nav.hidden = true; return; }
  nav.hidden = false;
  nav.append(bouton("Tous les modèles", () => vueModeles(m.id)), html("span", null, " › "), html("b", null, m.nom));
}

function versHash(h) {
  const cible = h ? `#${h}` : location.pathname;
  if ((h && location.hash !== `#${h}`) || (!h && location.hash)) history.replaceState(null, "", cible);
}

function dessinerListe() {
  const ol = $("liste");
  for (const m of DATA.modeles) {
    const li = html("li", "cren");
    li.id = `liste-${m.id}`;
    li.append(html("h2", null, m.nom));
    const meta = html("div", "meta sous");
    meta.append(pastille(m.etat), html("span", null, ` · ${m.cadence}`));
    li.append(meta, html("p", null, m.resume));
    const entrees = DATA.liens.filter((l) => l.vers === m.id && !l.discret);
    const sorties = DATA.liens.filter((l) => l.de === m.id);
    if (entrees.length) {
      const p = html("p", "flux"); p.append(html("b", null, "Reçoit : "), entrees.map((l) => `${PAR_ID[l.de].nom} (${l.quoi})`).join(" ; ")); li.append(p);
    }
    if (sorties.length) {
      const p = html("p", "flux"); p.append(html("b", null, "Donne à : "), sorties.map((l) => `${PAR_ID[l.vers].nom} (${l.quoi})`).join(" ; ")); li.append(p);
    }
    if (m.interieur) {
      const d = html("details");
      d.append(html("summary", null, "Les étapes du modèle"));
      for (const n of m.interieur.noeuds) {
        const p = html("p", "flux"); p.append(html("b", null, `${n.nom}. `), n.resume); d.append(p);
      }
      li.append(d);
    }
    ol.append(li);
  }
}

function vue(liste) {
  $("graphe").hidden = liste;
  $("fiche").hidden = liste;
  $("liste").hidden = !liste;
  $("vue-graphe").setAttribute("aria-pressed", String(!liste));
  $("vue-liste").setAttribute("aria-pressed", String(liste));
}

// Les deux vues de la page : les modèles, l'arbre des techniques.
function onglet(techniques) {
  $("vue-modeles").hidden = techniques;
  $("vue-techniques").hidden = !techniques;
  $("bascule").hidden = techniques;
  $("legende-t").hidden = !techniques;
  if (techniques) $("fil").hidden = true;
  $("onglet-modeles").toggleAttribute("aria-current", !techniques);
  $("onglet-techniques").toggleAttribute("aria-current", techniques);
  if (techniques) { $("onglet-techniques").setAttribute("aria-current", "page"); }
  else { $("onglet-modeles").setAttribute("aria-current", "page"); window.Techniques?.cacher(); }
}

function depuisHash() {
  const h = decodeURIComponent(location.hash.slice(1));
  if (h === "techniques" || h.startsWith("technique-")) {
    onglet(true);
    window.Techniques?.montrer(h.startsWith("technique-") ? h.slice(10) : null);
    return;
  }
  onglet(false);
  if (!$("liste").hidden) {
    $(`liste-${h.replace(/^dans-/, "")}`)?.scrollIntoView();
    return;
  }
  if (h.startsWith("dans-") && PAR_ID[h.slice(5)]?.interieur) entrer(h.slice(5));
  else vueModeles(PAR_ID[h] ? h : null);
}

async function demarrer() {
  DATA = await (await fetch("/doc/modeles.json")).json();
  PAR_ID = Object.fromEntries(DATA.modeles.map((m) => [m.id, m]));
  dessinerListe();
  $("vue-graphe").addEventListener("click", () => { vue(false); depuisHash(); });
  // Les onglets restent dans la page : on change de vue sans recharger.
  $("onglet-modeles").addEventListener("click", (e) => { e.preventDefault(); history.replaceState(null, "", "/doc/"); depuisHash(); });
  $("onglet-techniques").addEventListener("click", (e) => { e.preventDefault(); history.replaceState(null, "", "#techniques"); depuisHash(); });
  $("vue-liste").addEventListener("click", () => vue(true));
  // Écran étroit : la liste se lit mieux qu'un graphe réduit.
  vue(window.matchMedia("(max-width: 760px)").matches);
  window.addEventListener("hashchange", depuisHash);
  depuisHash();
}

demarrer();
