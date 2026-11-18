// Accueil : l'état du monde servi (/api/status) et des bancs longs (/api/bancs).
// Tout se lit, rien ne se calcule : les chiffres viennent du serveur.

const $ = (id) => document.getElementById(id);
const nf = new Intl.NumberFormat("fr-FR");

function duree(s) {
  s = Math.max(0, Math.floor(s));
  const j = Math.floor(s / 86400), h = Math.floor(s % 86400 / 3600), m = Math.floor(s % 3600 / 60);
  if (j > 0) return `${j} j ${h} h`;
  if (h > 0) return `${h} h ${String(m).padStart(2, "0")}`;
  return `${m} min`;
}

function courbe(points) {
  const svg = $("courbe");
  if (points.length < 2) { svg.innerHTML = ""; return; }
  const max = Math.max(...points), min = Math.min(...points);
  const haut = max === min ? max + 1 : max, bas = max === min ? Math.max(0, min - 1) : min;
  const x = (i) => (i / (points.length - 1)) * 300;
  const y = (v) => 56 - ((v - bas) / (haut - bas)) * 50;
  const pts = points.map((v, i) => `${x(i).toFixed(1)},${y(v).toFixed(1)}`).join(" ");
  svg.innerHTML =
    `<line class="grille" x1="0" y1="59" x2="300" y2="59"/>` +
    `<polygon class="aire" points="0,60 ${pts} 300,60"/>` +
    `<polyline class="trait" points="${pts}"/>`;
  $("courbe-legende").textContent =
    min === max
      ? `population sur les ${points.length} derniers jours de jeu · stable à ${nf.format(min)}`
      : `population sur les ${points.length} derniers jours de jeu · de ${nf.format(min)} à ${nf.format(max)}`;
}

async function etat() {
  try {
    const r = await fetch("/api/status", { cache: "no-store" });
    const s = await r.json();
    if (s.tick === undefined) throw new Error("vide");
    $("monde-nom").textContent = `Monde ${s.seed}`;
    const scene = s.scene === "froid" ? "pays froid" : "pays tempéré";
    const cadence = s.ticks_s > 0 ? ` · ${s.ticks_s.toLocaleString("fr-FR", { maximumFractionDigits: 1 })} heures de jeu par seconde` : "";
    $("monde-sous").textContent = `${scene} · en marche depuis ${duree(s.depuis_s)}${cadence}`;
    $("c-date").textContent = `An ${s.an}`;
    $("c-date").parentElement.lastChild.textContent = `jour ${s.jour}, ${s.heure} h`;
    $("c-pop").textContent = nf.format(s.population);
    $("c-clans").textContent = s.clans.length;
    $("c-techs").textContent = s.techniques.length;
    $("c-techs").parentElement.title = s.techniques.join(", ");
    courbe(s.courbe);
    const chron = $("chron");
    if (s.chronique) { chron.hidden = false; chron.innerHTML = ""; const em = document.createElement("em"); em.textContent = "Dernier fait. "; chron.append(em, s.chronique); }
    else chron.hidden = true;
    const clans = $("clans");
    clans.replaceChildren(...s.clans.map((c) => {
      const el = document.createElement("span");
      el.className = "cren";
      const b = document.createElement("b"); b.textContent = c.nom;
      el.append(b, ` · ${c.membres} · ${c.age}`);
      return el;
    }));
  } catch {
    $("monde-sous").textContent = "le serveur ne répond pas ; nouvel essai dans quelques secondes";
  }
}

function libelleEtat(e) {
  if (e === "en_cours") return ["encours", "en cours"];
  if (e === "fini") return ["fini", "terminé"];
  return ["autre", e || "inconnu"];
}

async function bancs() {
  let d;
  try { d = await (await fetch("/api/bancs", { cache: "no-store" })).json(); } catch { return; }
  const runs = [];
  for (const brut of d.runs || []) { try { runs.push(JSON.parse(brut)); } catch { /* fichier mal formé : on l'ignore */ } }
  if (!d.disponible || runs.length === 0) { $("bancs").hidden = true; return; }
  // Les runs en cours d'abord, puis les dernières terminées (trois au plus).
  const t = (r) => Date.parse(r.maj || r.debut || 0) || 0;
  const enCours = runs.filter((r) => r.etat === "en_cours").sort((a, b) => t(b) - t(a));
  const finis = runs.filter((r) => r.etat !== "en_cours").sort((a, b) => t(b) - t(a)).slice(0, 3);
  const maintenant = Date.now();
  $("bancs-liste").replaceChildren(...[...enCours, ...finis].map((r) => {
    const li = document.createElement("li");
    const [cls, mot] = libelleEtat(r.etat);
    const l1 = document.createElement("div"); l1.className = "ligne";
    const nom = document.createElement("span"); nom.textContent = `banc ${r.banc ?? "?"} · ${r.scene === "froid" ? "pays froid" : r.scene === "tempere" ? "pays tempéré" : (r.scene ?? "")} · seed ${r.seed ?? "?"}`;
    const st = document.createElement("span"); st.className = `pastille ${cls}`; st.textContent = mot;
    l1.append(nom, st);
    const l2 = document.createElement("div"); l2.className = "ligne sous";
    const a = document.createElement("span"); a.textContent = `horizon ${r.horizon ?? "?"} · commit ${r.commit ?? "?"}`;
    const b = document.createElement("span");
    const debut = Date.parse(r.debut);
    b.textContent = r.etat === "en_cours" && debut ? `depuis ${duree((maintenant - debut) / 1000)}` : (r.maj ? new Date(r.maj).toLocaleString("fr-FR", { dateStyle: "short", timeStyle: "short" }) : "");
    l2.append(a, b);
    li.append(l1, l2);
    // Avancement : seulement si le banc l'écrit (champ « avancement » de 0 à 1).
    const p = typeof r.avancement === "number" ? r.avancement : (r.etat === "fini" ? 1 : null);
    if (p !== null) {
      const seg = document.createElement("div");
      seg.className = "seg" + (r.etat === "fini" ? " fini" : "");
      seg.setAttribute("role", "img"); seg.setAttribute("aria-label", `${Math.round(p * 100)} %`);
      for (let i = 0; i < 20; i++) { const s = document.createElement("i"); if (i < Math.round(p * 20)) s.className = "on"; seg.append(s); }
      li.append(seg);
    }
    return li;
  }));
  $("bancs").hidden = false;
}

etat(); bancs();
setInterval(etat, 5000);
setInterval(bancs, 30000);
