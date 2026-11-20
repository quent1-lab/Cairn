// L'arbre des techniques (/api/techniques), dans la page de la documentation :
// ce que l'arbre déclare, lu dans la simulation, et ce que le monde en cours en
// a fait. Dessiné de gauche à droite, liens droits, pour rester lisible quand
// l'arbre grandira. Piloté par doc.js (`window.Techniques`), adresse
// /doc/#technique-<id>.

(() => {
  const NS = "http://www.w3.org/2000/svg";
  const W = 250, H = 64, COL = 300, LIGNE = 96, MARGE_X = 140, MARGE_Y = 50;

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

  let TECHS = [], PAR_ID = {}, choisie = null, minuterie = null;
  // Le cadrage : l'arbre entier, et celui que le lecteur a choisi en zoomant
  // ou en glissant (null : l'arbre entier). Gardé quand l'arbre se redessine.
  let plein = [0, 0, 1, 1], vue = null;
  // La page hôte : la documentation (par défaut) ou la vue du monde (TEC),
  // qui a ses propres éléments et garde son adresse (#humain-…).
  const CONF = { svg: "svg-t", fiche: "fiche-t", hash: true };

  // Un clan réunit-il tout pour l'inventer (adultes prêts, pression non nulle) ?
  const aPortee = (t) => (t.a_portee ?? []).some((c) => c.prets > 0 && c.pression > 0);

  function etat(t) {
    if (t.portee_par.length) return "porte";
    if (aPortee(t)) return "a-portee";
    if (t.decouvertes.length) return "perdu";
    return "jamais";
  }

  // Colonne = longueur de la plus longue chaîne de préalables ; dans une
  // colonne, les techniques s'empilent de haut en bas.
  function disposer() {
    const prof = {};
    const profondeur = (id) => prof[id] ??= Math.max(-1, ...PAR_ID[id].prealables.map(profondeur)) + 1;
    TECHS.forEach((t) => profondeur(t.id));
    const parCol = {};
    for (const t of TECHS) (parCol[prof[t.id]] ??= []).push(t);
    for (const [c, ts] of Object.entries(parCol)) ts.forEach((t, r) => { t.x = MARGE_X + c * COL; t.y = MARGE_Y + r * LIGNE; });
  }

  function dessiner() {
    const svg = $(CONF.svg);
    svg.replaceChildren();
    const defs = svgEl("defs", {}, svg);
    const m = svgEl("marker", { id: "f-t", viewBox: "0 0 8 8", refX: 7, refY: 4, markerWidth: 7, markerHeight: 7, orient: "auto" }, defs);
    svgEl("path", { d: "M0,0 L8,4 L0,8 Z", class: "fleche-base" }, m);
    const gl = svgEl("g", {}, svg);
    for (const t of TECHS) {
      for (const p of t.prealables) {
        const a = PAR_ID[p];
        const g = svgEl("g", { class: "lien" }, gl);
        // Lien droit, du bord droit du préalable au bord gauche de la technique.
        svgEl("path", { d: `M${a.x + W / 2},${a.y} L${t.x - W / 2 - 6},${t.y}`, "marker-end": "url(#f-t)" }, g);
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
    const bas = Math.max(...TECHS.map((t) => t.y)) + H / 2 + 20;
    const droite = Math.max(...TECHS.map((t) => t.x)) + W / 2 + 20;
    plein = [0, 0, droite, Math.max(bas, 200)];
    svg.setAttribute("viewBox", (vue ?? plein).join(" "));
    cadrable(svg);
  }

  // Zoomer (molette, deux doigts) et glisser dans l'arbre ; double-clic :
  // l'arbre entier. Sur téléphone, sans cela, les étiquettes sont illisibles.
  function cadrable(svg) {
    if (svg.dataset.cadrable) return;
    svg.dataset.cadrable = "1";
    const doigts = new Map();
    let glisse = 0;
    const versSvg = (cx, cy) => {
      const m = svg.getScreenCTM();
      return m ? new DOMPoint(cx, cy).matrixTransform(m.inverse()) : { x: 0, y: 0 };
    };
    const poser = () => svg.setAttribute("viewBox", vue.join(" "));
    const zoomer = (f, cx, cy) => {
      const v = (vue ?? plein).slice();
      const p = versSvg(cx, cy);
      // Entre l'arbre entier et huit fois plus près.
      const nw = Math.min(plein[2], Math.max(plein[2] / 8, v[2] / f));
      const g = v[2] / nw;
      vue = [p.x - (p.x - v[0]) / g, p.y - (p.y - v[1]) / g, nw, v[3] / g];
      poser();
    };
    svg.addEventListener("wheel", (e) => { e.preventDefault(); zoomer(Math.exp(-e.deltaY * 0.0015), e.clientX, e.clientY); }, { passive: false });
    svg.addEventListener("pointerdown", (e) => { doigts.set(e.pointerId, [e.clientX, e.clientY]); glisse = 0; });
    svg.addEventListener("pointermove", (e) => {
      const avant = doigts.get(e.pointerId);
      if (!avant) return;
      if (doigts.size === 2) {
        const [, autre] = [...doigts].find(([id]) => id !== e.pointerId);
        const d0 = Math.hypot(avant[0] - autre[0], avant[1] - autre[1]);
        const d1 = Math.hypot(e.clientX - autre[0], e.clientY - autre[1]);
        if (d0 > 1 && d1 > 1) zoomer(d1 / d0, (e.clientX + autre[0]) / 2, (e.clientY + autre[1]) / 2);
        glisse += 10;
      } else {
        const m = svg.getScreenCTM();
        if (m) {
          const v = (vue ?? plein).slice();
          vue = [v[0] - (e.clientX - avant[0]) / m.a, v[1] - (e.clientY - avant[1]) / m.d, v[2], v[3]];
          poser();
        }
        glisse += Math.abs(e.clientX - avant[0]) + Math.abs(e.clientY - avant[1]);
      }
      doigts.set(e.pointerId, [e.clientX, e.clientY]);
    });
    const lever = (e) => doigts.delete(e.pointerId);
    svg.addEventListener("pointerup", lever);
    svg.addEventListener("pointercancel", lever);
    svg.addEventListener("pointerleave", lever);
    // Un glissé n'est pas un choix de technique.
    svg.addEventListener("click", (e) => { if (glisse > 6) { e.stopPropagation(); e.preventDefault(); } }, true);
    svg.addEventListener("dblclick", () => { vue = null; svg.setAttribute("viewBox", plein.join(" ")); });
  }

  function choisir(id) {
    const t = PAR_ID[id];
    if (!t) return;
    choisie = id;
    dessiner();
    if (CONF.hash && location.hash !== `#technique-${id}`) history.replaceState(null, "", `#technique-${id}`);
    const f = $(CONF.fiche);
    f.replaceChildren(html("h2", null, t.nom));
    if (t.age) f.append(html("span", "sous", t.age));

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
      const ou = (xs) => xs.length <= 1 ? xs[0] : `${xs.slice(0, -1).join(", ")} ou ${xs.at(-1)}`;
      f.append(html("h3", null, "Ce qui pousse à la trouver"),
        html("p", null, `La chance d'en avoir l'idée grandit avec ${ou(t.pressions)} que vit le clan${t.competence ? `, et avec l'habileté de l'inventeur à ${t.competence}` : ""}.`));
    }

    f.append(html("h3", null, "Dans le monde en cours"));
    const ul = html("ul");
    if (!t.decouvertes.length) ul.append(html("li", null, "Personne ne l'a encore trouvée."));
    for (const d of t.decouvertes) ul.append(html("li", null, `${d.quand} : trouvée par ${d.qui}${d.clan ? `, des ${d.clan}` : ""}.`));
    for (const o of t.oublis) ul.append(html("li", null, `${o} : le dernier porteur meurt, elle est perdue.`));
    if (t.portee_par.length) ul.append(html("li", null, `Portée aujourd'hui par les ${t.portee_par.join(", les ")}.`));
    f.append(ul);

    // À portée : ce que chaque clan qui ne la porte pas réunit aujourd'hui.
    if (t.a_portee?.length) {
      f.append(html("h3", null, "À portée ?"));
      const ap = html("ul");
      for (const c of t.a_portee) {
        let txt;
        if (c.prets > 0 && c.pression > 0) {
          txt = `Les ${c.clan} : ${c.prets} adulte${c.prets > 1 ? "s" : ""} sur ${c.adultes} réuni${c.prets > 1 ? "ssent" : "t"} tout, et une raison les pousse. Elle peut venir n'importe quel jour.`;
        } else if (c.manque.length) {
          txt = `Les ${c.clan} : il leur manque ${c.manque.join(" ; ")}.`;
        } else {
          txt = `Les ${c.clan} : chaque condition est remplie par l'un ou l'autre, mais aucun adulte ne les réunit toutes.`;
        }
        ap.append(html("li", null, txt));
      }
      f.append(ap);
    }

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

  function accueilFiche() {
    const f = $(CONF.fiche);
    f.replaceChildren(html("p", "vide",
      "Aucune technique ne se débloque. Chacune attend qu'un membre d'un clan, qui a vu ce qu'il faut et vit une pression qu'elle soulage, en ait l'idée ; elle passe ensuite de voisin en voisin, et se perd avec son dernier porteur. Choisir une technique pour lire ce qu'il faut pour l'avoir, et ce que le monde en cours en a fait."));
    const a = html("a", null, "Le modèle de l'invention");
    a.href = "/doc/#dans-invention";
    f.append(a);
  }

  async function charger() {
    try {
      const d = await (await fetch("/api/techniques", { cache: "no-store" })).json();
      if (!d.techniques?.length) throw new Error("vide");
      TECHS = d.techniques;
      PAR_ID = Object.fromEntries(TECHS.map((t) => [t.id, t]));
      disposer();
      if (choisie && PAR_ID[choisie]) choisir(choisie);
      else dessiner();
    } catch {
      $(CONF.fiche).replaceChildren(html("p", "vide", "Le serveur ne répond pas : l'arbre se lit dans la simulation en cours. Nouvel essai dans quelques secondes."));
    }
  }

  // Ce que doc.js appelle quand on ouvre ou quitte la vue des techniques.
  window.Techniques = {
    // Changer d'hôte : { svg, fiche, hash }.
    configurer(o) { Object.assign(CONF, o); },
    // Les données les plus récentes (la vue du monde y lit les découvertes).
    donnees() { return TECHS; },
    recharger: () => charger(),
    async montrer(id) {
      if (!TECHS.length) await charger();
      if (id && PAR_ID[id]) choisir(id);
      else if (!choisie) accueilFiche();
      clearInterval(minuterie);
      minuterie = setInterval(charger, 10000);
    },
    cacher() { clearInterval(minuterie); },
  };
})();
