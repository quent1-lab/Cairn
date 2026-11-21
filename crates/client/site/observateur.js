// La vue d'observateur du monde (/monde/?live=1) : la barre du monde, la fiche
// de l'humain choisi (clic sur la carte, ou lien /monde/?live=1#humain-<id>),
// la Chronique, et les outils de développement derrière un bouton (touche D).
// Le client WASM dessine la carte ; cette page ne fait que lire le serveur.

(() => {
  const $ = (id) => document.getElementById(id);
  const html = (tag, cls, text) => {
    const e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text !== undefined) e.textContent = text;
    return e;
  };
  const nf = new Intl.NumberFormat("fr-FR");

  let choisi = null, suivre = false, minuterie = null, loupe = null;
  // Le tick de la fiche affichée sous la loupe : elle se recharge dès que
  // l'heure regardée change, sans attendre sa minuterie.
  let ficheTick = null;
  // Téléphone : besoins et motifs de la fiche montrés ou repliés.
  let detailsOuverts = false;

  // ── La barre du monde ────────────────────────────────────────────────
  let dernierEtat = null;
  async function barre() {
    try {
      const s = await (await fetch("/api/status", { cache: "no-store" })).json();
      if (s.tick === undefined) return;
      // La cadence du serveur, mesurée entre deux relevés (heures simulées
      // par seconde réelle), pas annoncée.
      const t = performance.now();
      const cadence = dernierEtat && s.tick > dernierEtat.tick ? (s.tick - dernierEtat.tick) / ((t - dernierEtat.t) / 1000) : null;
      dernierEtat = { tick: s.tick, t };
      const tps = cadence === null ? "" : ` · ${cadence.toLocaleString("fr-FR", { maximumFractionDigits: cadence < 10 ? 1 : 0 })} h/s`;
      $("obs-monde").textContent = `Monde ${s.seed} · ${nf.format(s.population)} humains · ${s.clans.length} clan${s.clans.length > 1 ? "s" : ""}${tps}`;
      $("obs-monde").title = cadence === null ? "" : "Heures simulées par seconde réelle, mesurées sur le serveur";
      // La date (obs-date) est tenue par la vue, à chaque instantané.
    } catch { /* la barre garde son dernier état */ }
  }

  // ── L'humain choisi ──────────────────────────────────────────────────
  const BESOINS = [["faim", "Faim"], ["soif", "Soif"], ["fatigue", "Fatigue"], ["froid", "Froid"], ["sante", "Santé"]];
  function ligne(nom, frac, texte, cls) {
    const li = html("li", cls);
    const b = html("span", `barre ${nom === "Santé" ? "sante" : ""}`);
    const i = html("i");
    i.style.width = `${Math.round(Math.max(0, Math.min(1, frac)) * 100)}%`;
    b.append(i);
    li.append(html("span", null, nom), b, html("span", "chiffre", texte));
    return li;
  }

  async function fiche() {
    clearTimeout(minuterie);
    const f = $("obs-fiche");
    if (choisi === null) { f.hidden = true; return; }
    let h;
    // Sous la loupe, la fiche suit l'heure regardée, pas le direct.
    let regard = null;
    if (loupe === choisi) {
      try { regard = JSON.parse(window.cairn?.loupe_etat() ?? "null"); } catch { /* rien */ }
    }
    const quand = regard?.pret ? `&tick=${regard.tick}` : "";
    try { h = await (await fetch(`/api/humain?id=${choisi}${quand}`, { cache: "no-store" })).json(); } catch { return; }
    if (choisi === null) return;
    f.hidden = false;
    f.replaceChildren();
    if (!h.trouve) {
      f.append(html("p", "doux", "Cet humain n'est plus de ce monde."));
      return;
    }
    const tete = html("div", "tete");
    tete.append(html("h2", null, h.nom));
    const fermer = html("button", "fermer", "✕");
    fermer.type = "button"; fermer.title = "Fermer";
    fermer.addEventListener("click", () => choisir(null));
    tete.append(fermer);
    f.append(tete);
    const passe = quand !== "" && h.tick <= regard.tick;
    f.append(html("p", "doux", `${h.femme ? "Femme" : "Homme"}, ${h.age} ans${h.clan ? `, des ${h.clan}` : ", sans clan"}${h.tache ? `. ${h.femme ? "Elle" : "Il"} ${passe ? "était" : "est"} en train de ${h.tache}.` : "."}`));
    if (quand !== "") f.append(html("p", "doux quand", passe ? "À l'heure regardée par la loupe." : "En direct : rien de gardé pour l'heure regardée."));
    ficheTick = passe ? regard.tick : null;
    const suivreBtn = html("button", "obs-bouton cren", "Suivre");
    suivreBtn.type = "button";
    suivreBtn.setAttribute("aria-pressed", String(suivre));
    suivreBtn.addEventListener("click", () => { suivre = !suivre; window.cairn?.suivre_humain(suivre); fiche(); });
    const loupeBtn = html("button", "obs-bouton cren", "Loupe");
    loupeBtn.type = "button";
    loupeBtn.title = "Le suivre de près, au ralenti (le direct continue sans vous)";
    loupeBtn.setAttribute("aria-pressed", String(loupe === choisi));
    loupeBtn.addEventListener("click", () => ouvrirLoupe(loupe === choisi ? null : choisi));
    const boutons = html("div");
    boutons.style.display = "flex";
    boutons.style.gap = "6px";
    // Sur téléphone, besoins et motifs se replient : la vue d'abord.
    const detailsBtn = html("button", "obs-bouton cren tel-seul", detailsOuverts ? "Moins" : "Détails");
    detailsBtn.type = "button";
    detailsBtn.setAttribute("aria-expanded", String(detailsOuverts));
    detailsBtn.addEventListener("click", () => { detailsOuverts = !detailsOuverts; fiche(); });
    boutons.append(suivreBtn, loupeBtn, detailsBtn);
    f.append(boutons);
    f.classList.toggle("details-ouverts", detailsOuverts);
    const det = html("div", "details");
    f.append(det);
    det.append(html("span", "eti", "Besoins"));
    const ub = html("ul");
    for (const [k, nom] of BESOINS) ub.append(ligne(nom, h.besoins[k], h.besoins[k].toFixed(2)));
    det.append(ub);
    det.append(html("span", "eti", "Ce qu'il pourrait faire, et ses chances"));
    const um = html("ul", "motifs");
    // Une même tâche peut venir deux fois avec deux cibles (dormir sur place, ou
    // au campement) : on les distingue par la distance.
    const vues = {};
    h.motifs.forEach((m) => { vues[m.tache] = (vues[m.tache] ?? 0) + 1; });
    for (const m of h.motifs) if (vues[m.tache] > 1) m.tache += m.km < 0.05 ? " (sur place)" : ` (à ${m.km.toLocaleString("fr-FR", { maximumFractionDigits: 1 })} km)`;
    h.motifs.forEach((m, i) => {
      const li = ligne(m.tache, m.chance, `${Math.round(m.chance * 100)} %`, i === 0 ? "premier" : "");
      li.title = `note ${m.note.toFixed(3)} · cible à ${m.km.toFixed(2)} km`;
      um.append(li);
    });
    det.append(um);
    const doc = html("p", "doux");
    const a = html("a", null, "Comment un humain choisit");
    a.href = "/doc/#dans-decision";
    doc.append("Lire ", a, ".");
    det.append(doc);
    if (suivre) { window.cairn?.suivre_humain(true); window.cairn?.rattraper(h.x, h.y); }
    minuterie = setTimeout(fiche, 2000);
  }

  function choisir(id) {
    if (id === null && loupe !== null) ouvrirLoupe(null);
    choisi = id;
    if (id === null) suivre = false;
    window.cairn?.suivre_humain(suivre);
    window.cairn?.choisir_humain(id ?? -1);
    history.replaceState(null, "", id === null ? location.pathname + location.search : `#humain-${id}`);
    fiche();
  }

  // ── La loupe (LOUPE) : suivre un humain de près, en différé ralenti ──
  function ouvrirLoupe(id) {
    loupe = id;
    if (id !== null) { suivre = false; window.cairn?.suivre_humain(false); }
    window.cairn?.loupe(id ?? -1);
    $("obs-loupe").hidden = id === null;
    bandeauLoupe();
    fiche();
  }

  function heures(h) {
    if (h < 1 / 60) return "en direct";
    const t = Math.round(h * 60);
    const hh = Math.floor(t / 60), mm = t % 60;
    if (hh >= 24) return `il y a ${Math.floor(hh / 24)} j ${hh % 24} h`;
    return hh ? `il y a ${hh} h ${String(mm).padStart(2, "0")}` : `il y a ${mm} min`;
  }

  function bandeauLoupe() {
    if (loupe === null) return;
    let e = null;
    try { e = JSON.parse(window.cairn?.loupe_etat() ?? "null"); } catch { /* rien */ }
    if (!e) return;
    if (e.pret && loupe === choisi && ficheTick !== null && e.tick !== ficheTick) { ficheTick = e.tick; fiche(); }
    $("obs-loupe-retard").textContent = e.pret ? heures(e.retard_h) : "en attente du fil…";
    for (const b of $("obs-loupe-vitesses").children) b.setAttribute("aria-pressed", String(Number(b.dataset.rang) === e.vitesse));
    const jugees = e.rejouees + e.dessinees + e.ecarts;
    const ici = e.heure === "rejouee" ? "Cette heure : la marche rejouée par le calcul de la simulation."
      : e.heure === "dessin" ? "Cette heure : un trait droit (tâche changée ou poursuite), pas la marche réelle."
      : "";
    // Au-delà de dix jours de retard, la loupe ne garde rien : au bout de ce
    // qu'elle a gardé, elle saute vers le dernier envoi reçu, et le dit.
    const saut = e.sauts ? ` La loupe ne garde que dix jours : ${e.sauts > 1 ? `${e.sauts} sauts, le dernier` : "un saut"} de ${heures(e.dernier_saut_h).replace("il y a ", "")}.` : "";
    $("obs-loupe-marche").textContent = `${ici}${ici ? " " : ""}${jugees ? `Heures vues : ${e.rejouees} rejouées, ${e.dessinees} dessinées${e.ecarts ? `, ${e.ecarts} en écart` : ""}.` : ""}${saut}`;
  }

  // ── La Chronique ─────────────────────────────────────────────────────
  async function chronique() {
    const c = $("obs-chron");
    if (c.hidden) return;
    try {
      const d = await (await fetch("/api/chronique", { cache: "no-store" })).json();
      c.replaceChildren(html("h3", null, "Chronique"));
      if (!d.lignes.length) c.append(html("p", null, "Rien n'a encore fait date."));
      for (const l of d.lignes) c.append(html("p", null, l));
    } catch { /* on réessaie au prochain tour */ }
  }

  // ── L'arbre des techniques (TEC) et le bandeau des découvertes ───────
  function techniques(ouvrir) {
    const t = $("obs-tech");
    t.hidden = !ouvrir;
    document.body.classList.toggle("tech-ouvert", ouvrir);
    basculer($("obs-tech-btn"), ouvrir);
    if (!window.Techniques) return;
    if (ouvrir) window.Techniques.montrer();
    else window.Techniques.cacher();
  }

  // Les découvertes déjà vues (clé : technique et tick) ; la première lecture
  // ne fait que les noter, sans bandeau.
  let connues = null, bandeauMinuterie = null;
  async function decouvertes() {
    try {
      const d = await (await fetch("/api/techniques", { cache: "no-store" })).json();
      const toutes = [];
      for (const t of d.techniques ?? []) for (const x of t.decouvertes) toutes.push({ t, x, cle: `${t.id}@${x.tick}` });
      if (connues === null) { connues = new Set(toutes.map((e) => e.cle)); return; }
      const neuves = toutes.filter((e) => !connues.has(e.cle));
      for (const e of neuves) connues.add(e.cle);
      if (!neuves.length) return;
      const { t, x } = neuves.at(-1);
      const b = $("obs-decouverte");
      b.textContent = `${x.clan ? `Les ${x.clan}` : "Un humain"} découvre${x.clan ? "nt" : ""} ${t.recit ?? t.nom.toLowerCase()} (${x.qui}, ${x.quand}). Voir →`;
      b.onclick = () => {
        b.hidden = true;
        window.cairn?.centrer(x.lieu[0] + 0.5, x.lieu[1] + 0.5);
        choisir(x.id_humain);
      };
      b.hidden = false;
      clearTimeout(bandeauMinuterie);
      bandeauMinuterie = setTimeout(() => { b.hidden = true; }, 30000);
      if (!$("obs-tech").hidden) window.Techniques?.recharger();
    } catch { /* on réessaie au prochain tour */ }
  }

  function basculer(btn, actif) {
    btn.setAttribute("aria-pressed", String(actif));
  }

  function demarrer() {
    if (!document.body.classList.contains("observateur")) return;
    barre();
    setInterval(barre, 5000);
    window.addEventListener("cairn-humain", (e) => { suivre = false; choisir(e.detail); });
    $("view").addEventListener("pointerdown", () => { if (suivre) { suivre = false; fiche(); } });
    $("obs-chron-btn").addEventListener("click", () => {
      const c = $("obs-chron");
      c.hidden = !c.hidden;
      basculer($("obs-chron-btn"), !c.hidden);
      chronique();
    });
    setInterval(chronique, 10000);
    setInterval(bandeauLoupe, 250);
    $("obs-loupe-fermer").addEventListener("click", () => ouvrirLoupe(null));
    for (const b of $("obs-loupe-vitesses").children) b.addEventListener("click", () => { window.cairn?.loupe_vitesse(Number(b.dataset.rang)); bandeauLoupe(); });
    window.Techniques?.configurer({ svg: "obs-tech-svg", fiche: "obs-tech-fiche", hash: false });
    $("obs-tech-btn").addEventListener("click", () => techniques($("obs-tech").hidden));
    $("obs-tech-fermer").addEventListener("click", () => techniques(false));
    decouvertes();
    setInterval(decouvertes, 5000);
    const outils = () => {
      const on = document.body.classList.toggle("outils");
      basculer($("obs-outils-btn"), on);
    };
    $("obs-outils-btn").addEventListener("click", outils);
    window.addEventListener("keydown", (e) => {
      if ((e.key === "d" || e.key === "D") && !e.target.closest?.("input, textarea")) outils();
      if ((e.key === "t" || e.key === "T") && !e.target.closest?.("input, textarea")) techniques($("obs-tech").hidden);
      if (e.key === "Escape") { if (!$("obs-tech").hidden) techniques(false); else choisir(null); }
    });
    const m = location.hash.match(/^#humain-(\d+)$/);
    if (m) { suivre = true; choisir(Number(m[1])); }
  }

  window.addEventListener("cairn-pret", demarrer);
})();
