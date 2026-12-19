# DEF — le défilé des seeds

## Cap
- Statut : clos le 2026-12-19 (décision de l'utilisateur)
- Sert : la décision de l'utilisateur du 2026-12-12 (`docs/domaines/monde/CONTEXTE.md`) : après les taches de
  forêt, une interface qui montre de nombreuses seeds du globe tirées au hasard, que l'utilisateur classe.
  Demande de la session sim, 2026-12-18.
- Échéance : 2026-12-20
- Critère de fin : un lot réel préparé, la page servie, une note posée et relue dans `classements.jsonl` avec
  sa seed et son commit ; vérifiée au téléphone et sur ordinateur.
- Chaîne et profondeur : DEF seul, profondeur 0 ; profondeur autorisée : 0
- Dernier point de cap : la clôture (2026-12-19)
- Dérogations : aucune

## Ce qui existe (lu le 2026-12-18, `main` à `5af9a8b`)
- `cargo run --release -p cairn-worldgen --example globe_png -- [seeds] [largeur]` : par seed, une image
  équirectangulaire en quatre couches 2 × 2 (altitude, température, humidité, biomes ; couches de L × L/2
  séparées par 8 pixels), et les six faces (sautées avec `GLOBE_PNG_EQR_SEUL`). 26 à 34 s par monde sur la VM
  (mesure de la session sim) : travail lourd, un lot se prépare d'avance.
- worldgen est au territoire sim : rien n'y change ; DEF ne fait qu'appeler l'exemple.

## Décisions
- 2026-12-18, utilisateur : **piste A** de la maquette (`out/defile-maquette/maquette.html`, trois pistes : une
  à la fois, planche, duels) : une seed à la fois, la carte des biomes en grand, les trois autres couches en
  vignettes ; trois notes (garder, bof, écarter) et un mot facultatif ; le classement trie par note.
- Choix de Claude (2026-12-18), écrits dans `../CONTEXTE.md` : voir « Réalisation ».

## Réalisation
Tout vit dans `crates/server/defile/` :
- `preparer.sh [n] [largeur]` : tire `n` seeds (défaut 40) dans [1, 2³²[, écrit `out/defile/<date>_<commit>/lot.json`
  (seeds, commit du worktree, dernier commit du générateur, largeur, légende des biomes relue dans
  `palette.rs` au commit du lot), puis rend les images sous `~/CHARGE_LOURDE`, `nice` et scope plafonnée.
  Refuse un générateur modifié hors commit.
- `serveur.py [port] [lots] [adresse]` : bibliothèque standard de Python ; page, images, `GET /api/lots`,
  `POST /api/note`. Chaque note s'ajoute à `classements.jsonl` du lot (seed, note, mot, commit, générateur,
  lot, date UTC) ; la dernière ligne d'une seed fait foi. N'écoute que l'adresse Tailscale et ne répond
  qu'à la machine et à Tailscale (404 sinon). Port 8091 par défaut.
- `index.html` : la piste A. Couches recadrées dans l'image 2 × 2 par le navigateur ; clavier 1, 2, 3, ←, →, C ;
  reprise à la première seed sans note ; les images d'un lot en préparation arrivent toutes les 30 s.
- Mode globe (demande de l'utilisateur, 2026-12-18) : boutons « Globe » et « À plat », touche G. Le navigateur
  projette la couche en orthographique inverse (chaque pixel remonte à sa latitude et sa longitude, puis au
  pixel de la carte) ; face visible et antipode côte à côte, un seul disque sous 600 px de large ; on tourne
  en faisant glisser.

## Vérification (2026-12-18, `main` à `5af9a8b`)
- Lot d'essai de 3 seeds (`out/defile/2026-12-18_1823_5af9a8bd`, générateur `7fdd37ea`) : build release de
  l'exemple 3 min 40 (premier build du worktree), puis 34, 59 et 36 s par monde ; `~/CHARGE_LOURDE` posé puis
  effacé.
- Parcours piloté (Chromium, bureau 1 440 × 900 et téléphone 412 × 915) : un mot tapé, « Garder », couche
  changée au clavier, « Écarter » au clavier ; deux lignes dans `classements.jsonl` avec seed, note, mot,
  commit et générateur ; à la recharge, reprise à la seed sans note ; couches recadrées sans marge visible ;
  aucune erreur JavaScript, aucun débordement. Notes d'essai effacées ensuite.
- Refusé : une note sur un lot `../x` (400).
- Mode globe : rendu relu sur bureau (deux disques, rotation posée par programme) et téléphone (un disque) ;
  un glissement simulé de 120 px vers la droite et 60 px vers le bas tourne de −0,52 rad en longitude et
  +0,26 rad en latitude (rayon ≈ 230 px) ; aucune erreur JavaScript.
- Non vérifié : un vrai écran tactile ; un lot de 40 (la durée totale, l'arrivée des images pendant la
  préparation).

## Le lot à classer (2026-12-18)
- `out/defile/2026-12-18_2218_89ee52fa` : 40 seeds, commit `89ee52f` (= `main` `697a9949`, REL-c clos, plus
  le bit exécutable des scripts), générateur `9cca1c2d`. 32 à 67 s par monde (médiane 36), 26 min en tout.
- Notes de l'utilisateur : 40 / 40 (24 garder, 16 bof, 0 écarter, aucun mot). Serveur arrêté par PID à la clôture.

## Notation neutre (demande de l'utilisateur, 2026-12-18)
L'utilisateur a noté les 40 seeds (24 garder, 16 bof, 0 écarter, aucun mot). Un agent neutre (contexte
minimal, en aveugle) note les mêmes seeds sur trois critères (réalisme, répartition, jouabilité, de 1 à 3)
et une note globale. Il voit les vues `vues_globe.py` (biomes et altitude, face à 30° N et antipode), pas
la page : même projection, pas de rotation. Comparaison : `comparer.py <lot> <notes.json>`.
- Prédiction écrite avant (Claude) : accord brut 55-70 %, kappa de Cohen 0,1-0,35 (accord faible) ;
  l'agent emploiera « écarter », que l'utilisateur n'a pas employé. Réfuté si kappa > 0,5 (les deux
  jugent la même chose) ou < 0 (ils jugent à l'opposé).
- Résultat (lot `2026-12-18_2218_89ee52fa`, générateur `9cca1c2d` ; notes de l'agent copiées dans
  `out/defile/<lot>/autres/agent-neutre.json`) : agent 33 garder, 6 bof, 1 écarter. Accord brut 57 %, attendu
  au hasard 55 %, **kappa 0,04** : sous la fourchette prédite (0,1-0,35) sans franchir le seuil de réfutation
  (< 0) ; pas d'accord au-delà du hasard. Les critères de l'agent ne séparent pas les deux notes de
  l'utilisateur (moyennes sur ses « garder » / « bof » : réalisme 2,75 / 2,62, répartition 2,67 / 2,62,
  jouabilité 2,83 / 2,81) ; l'agent juge son échelle peu discriminante (mondes homogènes).
- Deux constats de l'agent : (1) **côte rectiligne nord-sud sur 1845444836**, vérifiée sur la carte à plat :
  vers 11° E, sur une trentaine de degrés de latitude autour de l'équateur, en altitude comme en biomes (le
  désert s'y arrête net) ; signalée à la session sim comme artefact probable : **réfuté** (`a0b5ec2f`,
  `../../monde/RESULTATS.md`, « la côte rectiligne ») : ni couture d'atlas ni saut, un contour du champ des
  continents resté droit par hasard ; le désert jusqu'à la mer est une côte ouest sous l'alizé. L'utilisateur
  l'avait gardé. (2) Sur presque tous les mondes, un intérieur de désert de sable cerclé d'un anneau de forêt côtière,
  quelle que soit la latitude, désert chaud jusqu'à l'équateur.
- Ce que la comparaison ne couvre pas : un seul passage de l'agent (un tirage) ; des vues fixes de 220 px de
  rayon, sans rotation ; les notes de l'utilisateur sans mot, donc ce qui les décide reste inconnu.

## Clôture (2026-12-19)
Critère de fin tenu : un lot réel de 40 seeds sur le générateur de REL-c, la page servie, 40 notes dans
`classements.jsonl` avec seed, commit et générateur ; vérifié sur bureau et en largeur téléphone (navigateur
piloté). Livré dans `crates/server/defile/` : `preparer.sh`, `serveur.py`, `index.html` (piste A, modes globe
et à plat), `vues_globe.py`, `comparer.py`.

Ce que j'ai pu manquer :
- Le geste au doigt sur le globe n'a pas été essayé sur un vrai écran tactile (glissement simulé seulement).
- La comparaison avec l'agent neutre est un seul tirage, sur des vues fixes ; et sans mot de l'utilisateur,
  rien ne dit ce qui sépare ses « garder » de ses « bof » : le kappa de 0,04 peut venir de critères
  différents comme d'une échelle qui sature sur des mondes homogènes.
- Les seeds tirées dans [1, 2³²[ ne couvrent qu'une part des graines possibles (u64) ; sans effet si le
  générateur mélange bien la graine, non vérifié.
- Relancer le défilé : `crates/server/defile/serveur.py` détaché dans une scope plafonnée (port 8091), puis
  l'arrêter par PID.
