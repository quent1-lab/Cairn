# SUI — le suivi sur la plateforme (2026-11-23)

Étape (c) du cadrage (`docs/CADRAGE-COMPILE.md` F.3, F.4) : la maquette de la plateforme, minimum pour J0
et J1 (`PLAN-WEB.md` §2, `docs/PLAN.md` §3). Mode fonctionnalité (`cadrage`).

## Décisions de l'utilisateur (2026-11-23, transmises par la session sim)
1. **`/suivi/`** dans le même site, servi par cairn-server.
2. **Privé** : l'utilisateur seul, sur la machine et par Tailscale ; pas sur le futur serveur public. La
   documentation des modèles reste publique.
3. **Premier écran : la feuille de route d'abord** (J0 à J3 : état, critère, dernier chiffre avec son
   commit), puis les questions qui attendent une décision (lecture seule ; la réponse reste dans la
   conversation), puis les derniers événements du journal.
4. Coût de J0 : une barre empilée par commit (un segment par modèle, µs par pas), un tableau dessous (par
   humain-heure, par km²-heure) ; T0 : une ligne par graine, vert ou rouge, premier jour qui diverge.
5. Pages de J1 : frise des chemins (une ligne par graine, couleur du besoin servi), courbe des découvertes
   contre les deux nuls, tableau des critères C1 à C9 avec verdict.
6. Journal (F.4) : liste chronologique filtrable (type, chantier, commit) ; séries en courbes sur un onglet
   à part.
7. Lisible sur téléphone (une colonne).
8. Maquette en **données fictives, marquées comme telles** ; structure tirée de `docs/PLAN.md`. Le format de
   la source se décide à l'architecture (PLAN §4, point 8).
9. Trois pistes pour le premier écran (A cartes, B feuille de route verticale, C journal d'abord), puis
   une fusion ; **la feuille de route reste en tête** dans les trois.

## Étapes
- [x] Pistes A, B, C du premier écran (`maquettes/sui-pistes.html`, page privée https://claude.ai/artifact/JgoGfRMrC8EUadJy8W8WCH), envoyées à l'utilisateur par la session sim (2026-11-23).
- [x] **Choix de l'utilisateur (2026-11-23)** : la piste **B** (feuille de route verticale) avec la **bande de
  C** (les quatre jalons en une bande) quand on descend dans le journal. La maquette est servie par la VM sur
  Tailscale (`http://100.81.241.91:8091/`), l'artefact n'étant pas lisible depuis la machine de travail
  (autre compte Claude).
- [x] Fusion du premier écran (`maquettes/sui-ecran.html`, servie sur `http://100.81.241.91:8091/sui-ecran.html`), vérifiée dans Chromium (bureau 1280 px, téléphone 400 px, aucun débord, aucune erreur).
- [x] **Premier écran validé par l'utilisateur (2026-11-23).**
- [x] Pages de J0 (témoin T0, coût par modèle), de J1 (critères, chemins, courbe contre les deux nuls) et
  du journal (événements filtrables, séries) : `maquettes/sui-pages.html`, servie sur
  `http://100.81.241.91:8091/sui-pages.html`, liée depuis le premier écran. Vérifiée dans Chromium (bureau
  1280 px, téléphone 400 px, aucun débord, aucune erreur). Palette des séries validée sur `--surface`
  (sept teintes, script du skill `dataviz`) ; **choix fait à ma place** : le coût de J0 donne une couleur
  aux sept modèles les plus chers et regroupe les sept autres en gris (au-delà de sept à huit teintes, les
  couleurs ne se distinguent plus) ; le tableau dessous les donne tous.

## Le vrai suivi (2026-11-26 ; tâche de la session sim, choix de l'utilisateur parmi OBS-2, LOUPE et la faune du champ)

### Ce qui existe, lu le 2026-11-26
- **Feuille de route** : `docs/PLAN.md` §2-7 (J0 « fait le 2026-11-24 » dans son titre, J1-J3 sans état
  écrit de la même façon). Pas de « dernier chiffre avec son commit » à un endroit lisible par une machine.
- **Chantiers et questions en attente** : `docs/domaines/*/CHANTIERS.md`, état par signe (✔ ▶ ○ ? ⏸),
  mais en tableaux dans certains domaines, en listes dans d'autres.
- **Journal** : `docs/domaines/*/HISTORIQUE.md`, une ligne par entrée commençant par la date ; et
  `git log` de `main` pour les commits.
- **Chiffres de J0** : sorties brutes des bancs, `~/Cairn/out/j0/cout/m2b_135_<graine>_<humains>.txt`
  (ms par pas, par phase et par modèle ; une seule mesure, commit m2b) et `~/Cairn/out/j0/t0/*.csv`
  (empreintes de référence). Hors git, côté session sim.
- **J1** : rien de mesuré ; l'état des préalables est le tableau de `chantiers/J1.md` §1.

### Questions à l'utilisateur (2026-11-26)
1. Les pages J0, J1 et journal de la maquette (`sui-pages.html`, servie sur :8091) : à valider ou à changer.
2. D'où vient chaque donnée. Recommandation : le serveur lit **à chaque requête** les fichiers où le fait
   vit déjà, dans le dépôt intégré (`~/Cairn`, branche `main`), sans rien recopier : PLAN pour la feuille
   de route, les `CHANTIERS.md` pour l'état et les questions (signe « ? »), les `HISTORIQUE.md` et
   `git log` pour le journal, les sorties brutes des bancs pour les chiffres. Autres voies écartées : un
   fichier généré (une copie de plus) ou un fichier structuré tenu par la session sim (un travail de plus
   pour elle).
3. Une ligne que le serveur ne sait pas lire : montrée telle quelle, plutôt que cachée (recommandé).
4. J1 n'a encore aucun chiffre : la page montre les critères C1-C9 « pas encore mesurés » et l'état des
   préalables (recommandé), au lieu des courbes vides.
5. Le privé : `/suivi/` répond seulement à la machine elle-même et aux adresses Tailscale (100.64.0.0/10),
   404 pour toute autre adresse (recommandé).

### Réponses de l'utilisateur (2026-11-26)
1 validé ; 2 à 5 comme recommandé (décisions dans `../CONTEXTE.md`).

### Réalisé (2026-11-26)
- `crates/server/src/suivi.rs` (lecture et découpe, 6 tests : registre en liste et en tableau, puces sur
  plusieurs lignes, historique en clair et en gras, tableau sous un titre, verdicts de T0, sortie du banc de
  coût, filtre d'adresse) ; `crates/server/suivi/index.html` (la page, dans le binaire : le site public ne
  la porte pas) ; routes `/suivi`, `/suivi/`, `/api/suivi` dans `web.rs`.
- **Vérifié** (serveur de test sur :8093, `main` à b1aed76) : 11 étapes du plan, 90 lignes de registre dont
  3 questions (LOU, MAR-6b, PERF-MAR6d), 64 entrées de journal sur 11 domaines (toutes les puces datées des
  13 historiques ; 0 illisible), 3 verdicts de T0 (9/9), 11 empreintes, 12 sorties de coût (mesure m2b,
  4 graines × 40/160/500 humains), 11 critères et 12 préalables de J1. Chromium sans fenêtre : bureau
  1280 px et téléphone 400 px, quatre vues, aucun débord, aucune erreur ; la bande paraît au défilement.
  Adresses : 127.0.0.1 et 100.81.241.91 → 200, 172.30.30.207 (réseau local) → 404.
- **Choix faits à ma place** : l'état d'une étape vient du signe écrit dans sa ligne du plan, sinon (jalons)
  du registre de son domaine, sinon « état non écrit » (sept lignes sur onze aujourd'hui) ; le « dernier
  événement » d'un jalon est la dernière entrée d'historique qui **commence** par son code ; le type d'une
  entrée (décision, clôture) se lit à ses mots ; le coût affiche la dernière mesure (préfixe du fichier),
  médiane des graines ; la série n'a qu'un point tant qu'il n'y a qu'une mesure.

### Ce que j'ai pu manquer
- **Sept étapes du plan sur onze n'ont pas d'état écrit** (le retrait du mode local, fait, s'affiche « état
  non écrit ») : le fait vit dans les registres sans code commun avec la ligne du plan. Demande faite à la
  session sim : un signe dans la colonne « Étape » de `PLAN.md` §1 quand l'étape change d'état.
- La lecture suit les formes d'aujourd'hui (signe en tête de puce ou de cellule, date en tête de puce) ; une
  forme nouvelle ne casse rien mais peut faire disparaître une ligne de registre (une puce d'historique, elle,
  part dans « lignes non lues »).
- Les sorties des bancs viennent de `~/Cairn/out` (le dossier de la session sim) : si un banc écrit ailleurs
  (la Pi), la page ne le voit pas tant que les sorties ne sont pas rapatriées.
- **Demande de l'utilisateur (2026-11-26, après avoir regardé la page)** : dans la feuille de route, chaque
  étape ne montre que son nom (et la couleur de son nœud) ; état, qui, date, critère, dernier événement et
  lien vers la page du jalon se déplient au clic (`<details>`). Vérifié dans Chromium (bureau, téléphone :
  dix étapes repliées, une dépliée, aucun débord, aucune erreur).
