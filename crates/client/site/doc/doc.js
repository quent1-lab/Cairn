// Documentation : le graphe des modèles (doc/modeles.json), une fiche par
// modèle, une vue liste pour les écrans étroits. Lien direct : /doc/#<modèle>.

const NS = "http://www.w3.org/2000/svg";
const W = 196, H = 64; // taille d'un nœud dans le repère du graphe
const ETATS = {
  branche: ["branche", "tourne dans la simulation"],
  ombre: ["ombre", "à l'essai, ne décide encore rien"],
  gare: ["gare", "écrit, éteint pour l'instant"],
};

const $ = (id) => document.getElementById(id);
const el = (tag, attrs = {}, parent) => {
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

// Point où la droite issue du centre (cx, cy) vers (tx, ty) sort du rectangle.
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

let DATA, PAR_ID, choisi = null;

function dessinerGraphe() {
  const svg = $("svg");
  const defs = el("defs", {}, svg);
  for (const [id, cls] of [["f-base", "fleche-base"], ["f-entre", "fleche-entre"], ["f-sort", "fleche-sort"]]) {
    const m = el("marker", { id, viewBox: "0 0 8 8", refX: 7, refY: 4, markerWidth: 7, markerHeight: 7, orient: "auto-start-reverse" }, defs);
    el("path", { d: "M0,0 L8,4 L0,8 Z", class: cls }, m);
  }
  const gl = el("g", {}, svg), gn = el("g", {}, svg), gt = el("g", {}, svg);
  const paires = new Set(DATA.liens.map((l) => `${l.de}>${l.vers}`));
  for (const l of DATA.liens) {
    const a = PAR_ID[l.de], b = PAR_ID[l.vers];
    // Deux liens de sens contraire entre les mêmes modèles : on les écarte.
    const double = paires.has(`${l.vers}>${l.de}`);
    const [x1, y1] = bord(a.x, a.y, b.x, b.y, 2), [x2, y2] = bord(b.x, b.y, a.x, a.y, 8);
    const nx = -(y2 - y1), ny = x2 - x1, n = Math.hypot(nx, ny) || 1;
    const off = double ? 26 : 0;
    const mx = (x1 + x2) / 2 + nx / n * off, my = (y1 + y2) / 2 + ny / n * off;
    const g = el("g", { class: "lien" + (l.discret ? " discret" : "") }, gl);
    l.g = g;
    l.chemin = el("path", { d: `M${x1},${y1} Q${mx},${my} ${x2},${y2}`, "marker-end": "url(#f-base)" }, g);
    // Étiquette au milieu de la courbe ; sur une flèche courte entre voisins
    // d'une même rangée (ou colonne), on la sort de l'intervalle pour ne pas
    // couvrir les nœuds : au-dessus ou au-dessous selon le sens.
    let lx = (x1 + 2 * mx + x2) / 4, ly = (y1 + 2 * my + y2) / 4, ancre = "middle";
    if (Math.abs(b.y - a.y) < 30) ly += b.x > a.x ? -(H / 2 + 12) : H / 2 + 14;
    else if (Math.abs(b.x - a.x) < 30) { lx += b.y > a.y ? 10 : -10; ancre = b.y > a.y ? "start" : "end"; }
    const t = el("text", { class: "etiquette", x: lx, y: ly, "text-anchor": ancre }, gt);
    t.textContent = l.quoi;
    l.etiquette = t;
    el("title", {}, g).textContent = `${a.nom} → ${b.nom} : ${l.quoi}`;
  }
  for (const m of DATA.modeles) {
    const g = el("g", { class: "noeud", tabindex: 0, role: "button", "aria-label": m.nom }, gn);
    el("path", { class: "boite", d: boite(m.x - W / 2, m.y - H / 2, W, H) }, g);
    const ls = lignes(m.nom);
    ls.forEach((txt, i) => { el("text", { x: m.x, y: m.y + (i - (ls.length - 1) / 2) * 20 }, g).textContent = txt; });
    g.addEventListener("click", () => choisir(m.id, true));
    g.addEventListener("keydown", (e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); choisir(m.id, true); } });
    m.g = g;
  }
}

function lienModele(id, quoi) {
  const li = html("li");
  const b = html("button", null, PAR_ID[id].nom);
  b.type = "button";
  b.addEventListener("click", () => choisir(id, true));
  li.append(b, html("span", null, ` · ${quoi}`));
  return li;
}

function remplirFiche(m) {
  const f = $("fiche");
  f.replaceChildren();
  const [cls, mot] = ETATS[m.etat] || ETATS.branche;
  f.append(html("h2", null, m.nom));
  const meta = html("div", "meta");
  meta.append(html("span", `pastille ${cls}`, mot), html("span", null, m.cadence));
  f.append(meta, html("p", null, m.resume));
  const entrees = DATA.liens.filter((l) => l.vers === m.id), sorties = DATA.liens.filter((l) => l.de === m.id);
  if (entrees.length) {
    f.append(html("h3", null, "Ce qu'il reçoit"));
    const ul = html("ul"); entrees.forEach((l) => ul.append(lienModele(l.de, l.quoi))); f.append(ul);
  }
  if (sorties.length) {
    f.append(html("h3", null, "Ce qu'il donne"));
    const ul = html("ul"); sorties.forEach((l) => ul.append(lienModele(l.vers, l.quoi))); f.append(ul);
  }
  f.append(html("h3", null, "Dans le code"));
  const code = html("ul");
  m.fichiers.forEach((x) => { const li = html("li"); li.append(html("code", null, x)); code.append(li); });
  m.fonctions.forEach((x) => { const li = html("li"); li.append(html("code", null, `${x}()`)); code.append(li); });
  f.append(code);
  const entrer = html("button", "bouton cren entrer", "Entrer dans le modèle (bientôt)");
  entrer.type = "button"; entrer.disabled = true;
  f.append(entrer);
}

function choisir(id, versHash) {
  const m = PAR_ID[id];
  if (!m) return;
  choisi = id;
  $("graphe").classList.add("actif");
  for (const x of DATA.modeles) x.g.classList.remove("choisi", "voisin");
  m.g.classList.add("choisi");
  for (const l of DATA.liens) {
    const entre = l.vers === id, sort = l.de === id;
    l.g.classList.toggle("entre", entre);
    l.g.classList.toggle("sort", sort);
    l.chemin.setAttribute("marker-end", entre ? "url(#f-entre)" : sort ? "url(#f-sort)" : "url(#f-base)");
    l.etiquette.classList.toggle("vu", entre || sort);
    if (entre) PAR_ID[l.de].g.classList.add("voisin");
    if (sort) PAR_ID[l.vers].g.classList.add("voisin");
  }
  remplirFiche(m);
  if (versHash && location.hash !== `#${id}`) history.replaceState(null, "", `#${id}`);
}

function dessinerListe() {
  const ol = $("liste");
  for (const m of DATA.modeles) {
    const li = html("li", "cren");
    li.id = `liste-${m.id}`;
    li.append(html("h2", null, m.nom));
    const [cls, mot] = ETATS[m.etat] || ETATS.branche;
    const meta = html("div", "meta sous");
    meta.append(html("span", `pastille ${cls}`, mot), html("span", null, ` · ${m.cadence}`));
    li.append(meta, html("p", null, m.resume));
    const entrees = DATA.liens.filter((l) => l.vers === m.id && !l.discret);
    const sorties = DATA.liens.filter((l) => l.de === m.id);
    if (entrees.length) {
      const p = html("p", "flux"); p.append(html("b", null, "Reçoit : "), entrees.map((l) => `${PAR_ID[l.de].nom} (${l.quoi})`).join(" ; ")); li.append(p);
    }
    if (sorties.length) {
      const p = html("p", "flux"); p.append(html("b", null, "Donne à : "), sorties.map((l) => `${PAR_ID[l.vers].nom} (${l.quoi})`).join(" ; ")); li.append(p);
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

async function demarrer() {
  DATA = await (await fetch("/doc/modeles.json")).json();
  PAR_ID = Object.fromEntries(DATA.modeles.map((m) => [m.id, m]));
  dessinerGraphe();
  dessinerListe();
  $("vue-graphe").addEventListener("click", () => vue(false));
  $("vue-liste").addEventListener("click", () => vue(true));
  // Écran étroit : la liste se lit mieux qu'un graphe réduit.
  vue(window.matchMedia("(max-width: 760px)").matches);
  const depuisHash = () => {
    const id = decodeURIComponent(location.hash.slice(1));
    if (!PAR_ID[id]) return;
    if (!$("liste").hidden) $(`liste-${id}`)?.scrollIntoView();
    else choisir(id, false);
  };
  window.addEventListener("hashchange", depuisHash);
  depuisHash();
}

demarrer();
