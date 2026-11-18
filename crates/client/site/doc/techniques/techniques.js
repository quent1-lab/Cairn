// L'arbre des techniques (/api/techniques) : ce que l'arbre déclare, lu dans
// la simulation, et ce que le monde en cours en a fait. Lien direct :
// /doc/techniques/#<technique>.

const NS = "http://www.w3.org/2000/svg";
const W = 270, H = 64, LIGNE = 120, COL = 320, MARGE_X = 170, MARGE_Y = 50;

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
function boite(x, y, w, h, s = 3) {
  return `M${x + s},${y} H${x + w - s} V${y + s} H${x + w} V${y + h - s} H${x + w - s} V${y + h} ` +
    `H${x + s} V${y + h - s} H${x} V${y + s} H${x + s} Z`;
}
// « a, b et c »
const enumerer = (xs, et = "et") => xs.length <= 1 ? (xs[0] ?? "") : `${xs.slice(0, -1).join(", ")} ${et} ${xs.at(-1)}`;

let TECHS = [], PAR_ID = {}, choisie = null;

function etat(t) {
  if (t.portee_par.length) return "porte";
  if (t.decouvertes.length) return "perdu";
  return "jamais";
}

// Rangée = longueur de la plus longue chaîne de préalables ; on descend
// l'arbre de haut en bas, les techniques d'une même rangée côte à côte.
function disposer() {
  const prof = {};
  const profondeur = (id) => prof[id] ??= Math.max(-1, ...PAR_ID[id].prealables.map(profondeur)) + 1;
  TECHS.forEach((t) => profondeur(t.id));
  const parCol = {};
  for (const t of TECHS) (parCol[prof[t.id]] ??= []).push(t);
  for (const [c, ts] of Object.entries(parCol)) ts.forEach((t, r) => { t.x = MARGE_X + r * COL; t.y = MARGE_Y + c * LIGNE; });
}

function dessiner() {
  const svg = $("svg");
  svg.replaceChildren();
  const defs = svgEl("defs", {}, svg);
  const m = svgEl("marker", { id: "f", viewBox: "0 0 8 8", refX: 7, refY: 4, markerWidth: 7, markerHeight: 7, orient: "auto" }, defs);
  svgEl("path", { d: "M0,0 L8,4 L0,8 Z", class: "fleche-base" }, m);
  const gl = svgEl("g", {}, svg);
  for (const t of TECHS) {
    for (const p of t.prealables) {
      const a = PAR_ID[p];
      const x1 = a.x, y1 = a.y + H / 2, x2 = t.x, y2 = t.y - H / 2 - 6;
      const g = svgEl("g", { class: "lien" }, gl);
      svgEl("path", { d: `M${x1},${y1} C${x1},${y1 + 40} ${x2},${y2 - 40} ${x2},${y2}`, "marker-end": "url(#f)" }, g);
      svgEl("title", {}, g).textContent = `${a.nom} ouvre la voie à ${t.nom}`;
    }
  }
  for (const t of TECHS) {
    const g = svgEl("g", { class: `noeud ${etat(t)}${t.id === choisie ? " choisi" : ""}`, tabindex: 0, role: "button", "aria-label": t.nom }, svg);
    svgEl("path", { class: "boite", d: boite(t.x - W / 2, t.y - H / 2, W, H) }, g);
    svgEl("text", { x: t.x, y: t.y - 8 }, g).textContent = t.nom;
    svgEl("text", { class: "age", x: t.x, y: t.y + 14 }, g).textContent = t.age ?? "";
    g.addEventListener("click", () => choisir(t.id));
    g.addEventListener("keydown", (e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); choisir(t.id); } });
  }
  const bas = Math.max(...TECHS.map((t) => t.y)) + H / 2 + 30;
  const droite = Math.max(...TECHS.map((t) => t.x)) + W / 2 + 30;
  svg.setAttribute("viewBox", `0 0 ${Math.max(droite, 600)} ${Math.max(bas, 200)}`);
}

function paragraphe(titre, texte) {
  return [html("h3", null, titre), html("p", null, texte)];
}

function choisir(id) {
  const t = PAR_ID[id];
  if (!t) return;
  choisie = id;
  dessiner();
  if (location.hash !== `#${id}`) history.replaceState(null, "", `#${id}`);
  const f = $("fiche");
  f.replaceChildren(html("h2", null, t.nom));
  if (t.age) f.append(html("span", "sous", t.age));

  // Ce qu'il faut, en lignes à lire d'un coup d'œil.
  const conditions = [];
  if (t.prealables.length) conditions.push(["Savoir déjà", t.prealables.map((p) => PAR_ID[p].nom).join(", ")]);
  if (t.vu_tous.length) conditions.push(["Avoir vu", t.vu_tous.join(", ")]);
  if (t.vu_un_de.length) conditions.push(["Avoir vu l'un de", t.vu_un_de.join(", ")]);
  if (t.acces.length) conditions.push(["Avoir près de soi", t.acces.join(", ")]);
  f.append(html("h3", null, "Ce qu'il faut"));
  const cu = html("ul");
  if (!conditions.length) cu.append(html("li", null, "Rien d'autre qu'être membre d'un clan et au repos."));
  for (const [k, v] of conditions) { const li = html("li"); li.append(html("span", null, `${k} : `), v); cu.append(li); }
  f.append(cu);
  if (t.pressions.length) {
    f.append(...paragraphe("Ce qui pousse à la trouver",
      `La chance d'en avoir l'idée grandit avec ${enumerer(t.pressions, "ou")} que vit le clan${t.competence ? `, et avec l'habileté de l'inventeur à ${t.competence}` : ""}.`));
  }

  f.append(html("h3", null, "Dans le monde en cours"));
  const ul = html("ul");
  if (!t.decouvertes.length) ul.append(html("li", null, "Personne ne l'a encore trouvée."));
  for (const d of t.decouvertes) ul.append(html("li", null, `${d.quand} : trouvée par ${d.qui}${d.clan ? `, des ${d.clan}` : ""}.`));
  for (const o of t.oublis) ul.append(html("li", null, `${o} : le dernier porteur meurt, elle est perdue.`));
  if (t.portee_par.length) ul.append(html("li", null, `Portée aujourd'hui par ${enumerer(t.portee_par.map((c) => `les ${c}`))}.`));
  f.append(ul);

  const suite = TECHS.filter((x) => x.prealables.includes(id));
  if (suite.length) {
    f.append(html("h3", null, "Ce qu'elle ouvre"));
    const s = html("ul");
    for (const x of suite) {
      const li = html("li");
      const b = html("button", "lien-modele", x.nom);
      b.type = "button";
      b.addEventListener("click", () => choisir(x.id));
      li.append(b);
      s.append(li);
    }
    f.append(s);
  }
}

async function charger() {
  try {
    const d = await (await fetch("/api/techniques", { cache: "no-store" })).json();
    if (!d.techniques?.length) throw new Error("vide");
    TECHS = d.techniques;
    PAR_ID = Object.fromEntries(TECHS.map((t) => [t.id, t]));
    disposer();
    const h = decodeURIComponent(location.hash.slice(1));
    if (PAR_ID[choisie ?? h]) choisir(choisie ?? h);
    else dessiner();
  } catch {
    $("fiche").replaceChildren(html("p", "vide", "Le serveur ne répond pas : l'arbre se lit dans la simulation en cours. Nouvel essai dans quelques secondes."));
  }
}

window.addEventListener("hashchange", () => choisir(decodeURIComponent(location.hash.slice(1))));
charger();
setInterval(charger, 10000);
