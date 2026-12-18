# DEF — le défilé des seeds

## Cap
- Statut : en cours (mode fonctionnalité, skill `cadrage`)
- Sert : la décision de l'utilisateur du 2026-12-12 (`docs/domaines/monde/CONTEXTE.md`) : après les taches de
  forêt, une interface qui montre de nombreuses seeds du globe tirées au hasard, que l'utilisateur classe.
  Demande de la session sim, 2026-12-18.
- Échéance : 2026-12-20
- Critère de fin : un lot réel préparé, la page servie, une note posée et relue dans `classements.jsonl` avec
  sa seed et son commit ; vérifiée au téléphone et sur ordinateur.
- Chaîne et profondeur : DEF seul, profondeur 0 ; profondeur autorisée : 0
- Dernier point de cap : `3318669` (outil rendu, lot d'essai vérifié ; reste le lot réel après REL-c)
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
- Reste pour clore : les notes de l'utilisateur ; le serveur (port 8091) s'arrête ensuite, par PID.
