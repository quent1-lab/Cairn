# Cairn — instructions pour Claude

Simulateur d'évolution culturelle et technologique **émergente** : monde infini procédural, humains simulés individuellement, serveur Rust persistant 24/7, client web WASM pixel-art, joueur-divinité (Foi, interventions ambivalentes), Chronique narrative.

**Référence obligatoire : [docs/BRIEF.md](docs/BRIEF.md)** — vision, systèmes, architecture cible, plan en 6 phases avec critères d'acceptation. À consulter avant toute décision de conception.

## Contexte de travail

- Projet d'**apprentissage Rust** + pièce de portfolio (étudiant ingénieur, fort en C/C++/embarqué, Rust en cours d'acquisition).
- Répondre **en français**. Expliquer les idiomes Rust nouveaux dans la réponse (pas en commentaires tutoriels dans le code — les commentaires du code documentent le domaine, pas le langage).
- **Économie de tokens** (règle de l'utilisateur, 2026-10-05) : ne lui écrire **que** les conclusions d'une mesure ou d'un chantier, et les questions de fonctionnement (décision de modèle, vision, blocage). Pas de compte rendu d'étape, pas de récit de ce qu'on va faire ; le détail va dans les fichiers (prédictions, journal, carte), pas dans la réponse.
- **Économie de tokens, suite** (2026-10-05) :
  - **Lecture ciblée** : explorer librement (la règle 9 l'exige), mais par `grep` et plages de lignes ; jamais `docs/JOURNAL.md` en entier (218 k caractères) ni un gros fichier de sortie de banc — on en extrait les colonnes utiles.
  - **Les traces vont dans les domaines** (décision de l'utilisateur, 2026-10-16) : `docs/domaines/<domaine>/` a la même structure partout — `CONTEXTE.md`, `SOURCES.md`, `CHANTIERS.md`, `RESULTATS.md`, `HISTORIQUE.md`, `chantiers/<CODE>.md` (skill `dossiers`, index `docs/domaines/README.md`). `docs/CODE.md` garde la carte globale et l'ordre ; `docs/JOURNAL.md` et `docs/ETAT.md` sont des archives ; `out/` ne garde que les sorties brutes (non suivi par git). Ici, seulement la ligne « Où reprendre ».
  - **Sous-agents** (règle validée par l'utilisateur, 2026-10-16), un à la fois, définis dans `.claude/agents/` (règles et modèle inclus) :
    1. **`sourceur`** (Sonnet) : un chiffre réel, son unité, sa population, son lien, sans interprétation. Il va dans `SOURCES.md`.
    2. **`contradicteur`** (Opus) : débat sur un chantier — conteste les conclusions, propose d'autres explications et des axes d'amélioration, à partir des seuls fichiers. À la fin d'un jalon mesuré, après deux réfutations de suite, ou avant une question de vision (skill `debat`, deux tours au plus).
    3. **`chercheur`** (Haiku) : « où est X » quand cela balaierait beaucoup de fichiers.
    4. **`documentaliste`** (Sonnet ; décision de l'utilisateur, 2026-11-08) : **à chaque fin de chantier**, met en cohérence les traces du domaine, `docs/CODE.md` et la page lisible `docs/carte.html`, en recopiant les fichiers du chantier (aucun fait créé, aucun code, aucun commit). Je relis son rendu, je commite et je republie la page (règle 9).
    Jamais pour lire du code à diagnostiquer (les bugs de ce projet sont dans les détails), écrire du code de simulation, lancer un banc (2 vCPU, risque de manque de mémoire) ni décider. Ce qu'ils rendent va dans les fichiers du domaine ; seule la conclusion entre dans la réponse.
  - **Fin de chantier** : tout l'état étant écrit dans les fichiers, proposer `/clear`.

## Cohabitation : deux sessions (décision de l'utilisateur, 2026-11-18)

Deux sessions Claude travaillent en même temps sur Cairn. Chacune se reconnaît à son dossier.

| | Session **sim** | Session **web** |
|---|---|---|
| Dossier | `~/Cairn` (branche `main`) | `~/Cairn-web` (worktree, branche `web`) |
| tmux, nom distant | `claude`, (défaut) | `web`, `cairn-web` (service `claude-web.service`) |
| Territoire | `crates/{core,worldgen,sim}`, bancs, la Pi, `docs/domaines/` sauf `interface/` | `crates/client/`, `crates/server/` (affichage, diffusion), `docs/domaines/interface/`, `docs/domaines/STYLE.md` |

1. **Territoire.** On ne modifie que son territoire. `crates/protocol` et les types de `sim` que lit le client sont **partagés** : un changement se demande à l'utilisateur et se fait côté sim. La session web ne change **aucun comportement simulé** (règle 1, déterminisme) : elle affiche ce que la simulation produit.
2. **Git.** La session web ne commite que sur `web`, dans `~/Cairn-web`, et ne touche jamais `~/Cairn`. Elle se **rebase sur `main`** avant chaque fin de chantier (`git rebase main` : `main` est la branche locale commune aux deux worktrees). L'intégration dans `main` se fait par **avance rapide** (`git merge --ff-only web`), depuis `~/Cairn`, par la session sim, quand l'utilisateur le demande. Poussée : seulement sur demande de l'utilisateur, pour les deux.
3. **Fichiers communs.** `docs/CODE.md` : chacun ne réécrit que les sections de son territoire ; le registre et l'ordre des chantiers (§5.1-5.2) restent à la session sim ; la session web tient son registre dans `docs/domaines/interface/CHANTIERS.md`. La page lisible (`docs/carte.html`, l'artefact « Carte de Cairn ») n'est republiée que par la session sim. Ce fichier `CLAUDE.md` : « Où reprendre » appartient à la session sim ; la session web tient sa ligne « Où reprendre — web » ci-dessous, sur sa branche ; à l'avance rapide, on garde les deux.
4. **Machine partagée** (2 vCPU, 2,9 Go, avec la Plateforme foyer et Home Assistant). Un seul travail lourd à la fois sur toute la machine : avant toute compilation `--release`, construction WASM (`crates/client/build.sh`) ou `cargo install`, regarder `~/CHARGE_LOURDE` ; s'il existe, attendre en tâche de fond qu'il disparaisse ; sinon le créer, travailler sous `nice -n 10`, le supprimer à la fin. Chaque worktree a son `target/` (~4 Go) : regarder `df -h /` avant un premier build. Jamais `pkill -f` ; tuer par PID.
5. **Serveurs de test** (session web) : ports **8090 à 8099** (8080 et 9925 sont pris), lancés détachés dans une scope plafonnée (`systemd-run --user --scope -p MemoryMax=800M`), tués par PID en fin de travail.
6. **La Pi** est réservée aux bancs de la session sim.
7. **Méthode.** La session web suit le noyau : `cadrage` pour une fonctionnalité, `style-visuel` avant tout visible (le style vit dans `docs/domaines/STYLE.md`, à définir avec l'utilisateur), `style-redaction` pour un texte destiné à d'autres, `dossiers` pour ranger (domaine `interface`). Vérifier un rendu sans navigateur : `cargo run --release -p cairn-client --example preview` ou `client_render` (PNG dans `out/`, propre à chaque worktree).

**Où reprendre — web** : (à remplir par la session web.)

## Règles non négociables (BRIEF §0 et §11)

1. **Émergence stricte** : aucun comportement narratif scripté. Les « âges » sont des étiquettes dérivées, jamais des conditions de déblocage.
2. **Aucune dépendance sans justification** face à une implémentation maison de ~50 lignes.
3. Simple et lisible d'abord ; **optimiser seulement après mesure**.
4. **Déterminisme bit-à-bit** : RNG dérivé de la seed globale (`cairn-core`), jamais d'itération sur `HashMap` dans la simulation.
5. Chaque incrément produit quelque chose de **visible et testable**.

## Méthode — les règles payées cher

Chacune vient d'une erreur réelle, pas d'un principe. Elles priment sur l'intuition.

1. **Mesurer, jamais déduire.** Une formule d'état stationnaire appliquée à un système qui oscille donne un chiffre faux et convaincant. Si une grandeur compte, on l'instrumente à la source.
2. **Un banc doit dire dans quel régime il mesure.** Sept hypothèses ont été « réfutées » par des bancs qui testaient tous le même coin de l'espace des paramètres sans le dire. Le scénario réel vivait trente fois plus clairsemé que le test le plus clairsemé. Toute mesure affiche ses conditions.
3. **La cadence d'échantillonnage suit le phénomène, pas l'impatience.** Relever toutes les dix minutes un cycle dont la période se compte en années de jeu fait lire du bruit comme une tendance — quatre revirements en une heure.
4. **Un changement, une chose.** Une correction glissée dans un refactor rend les deux invalidables ensemble. On sépare, quitte à refaire la mesure.
5. **Deux compteurs indépendants qui doivent concorder.** Les bugs de ce projet ne crashent pas : ils produisent un monde *plausible* (des plaies qui ne tuent pas, une végétation qui ne repousse plus). Seule la confrontation de deux mesures les attrape.
6. **Un test qui ne casse pas avant le correctif ne prouve rien.** On écrit la reproduction d'abord, on la voit échouer, puis on corrige.
7. **Une seule seed ne caractérise pas un système chaotique.** Le diagnostic « la faune est le seul effectif non borné » a tenu des semaines sur seed 42 ; trois autres seeds font l'inverse (extinction des proies). Un couple proie-prédateur non amorti part d'un côté ou de l'autre selon le tirage — le lire une fois, c'est lire un tirage. Toute affirmation sur les effectifs se vérifie sur **au moins quatre seeds**, et ne compte que si elle va dans le même sens partout. Corollaire : on écrit ses prédictions *avant* de regarder les résultats.
8. **Un verdict qui compare deux moyennes suppose une grandeur monotone.** Le banc de dérive juge sur l'écart 3ᵉ/4ᵉ quart : aveugle à un changement de **niveau absolu** (même écart relatif depuis une base six fois plus basse) et trompeur sur une grandeur qui **oscille** avec une période comparable au quart. Un correctif qui transforme un cliquet en réservoir y apparaît donc *pire*. La statistique suit la forme du phénomène : minimum et médiane pour un réservoir, pente pour un cliquet.

9. **La carte d'abord, et elle se tient à jour** (règle de l'utilisateur, 2026-09-29). La carte, c'est [docs/CODE.md](docs/CODE.md) — ce que le code fait, lu dans le code — et sa **version lisible** : la page « Carte de Cairn », source `docs/carte.html`, publiée à https://claude.ai/artifact/DrkwRMxW6arnfgaXbsePAi (depuis une autre session, republier en passant cette URL en `url`, sinon une nouvelle page est créée). **`docs/CODE.md` se met à jour dès qu'un module est ajouté ou touché**, dans le même mouvement que le commit ; **la page lisible se republie à la clôture d'un chantier** (révisé par l'utilisateur, 2026-10-05 : la republier depuis une autre session oblige à relire ses 51 Ko). On a failli régler les performances de comportements que le modèle de base ne devrait pas produire : la lecture du code, pas le chantier en cours, décide de ce qu'on traite. La boucle :
   1. **Lire** : un défaut est un écart entre le code et une référence — l'intention du BRIEF ou la réalité modélisée. Dire laquelle.
   2. **Classer** : modèle, bug ou coût ; **l'amont de la carte avant l'aval** (ne jamais optimiser le coût d'un comportement qui ne devrait pas exister).
   3. **Hypothèse et prédictions chiffrées**, avec ce qui les réfuterait, écrites avant. Un défaut prouvé par construction se démontre par un test ; le banc mesure alors son impact, pas son existence.
   4. **Mesurer** (régime affiché, 4 seeds, cadence du phénomène), **figer le témoin**, **voir le test échouer**, vérifier que la correction n'est pas scriptée (§0, §11), **corriger** — un changement, une chose.
   5. **Valider** l'hypothèse et **relever les voisins** dans la carte : presque chaque correction a révélé la suivante.
   6. **Chercher ce qu'on a manqué** (ajout de l'utilisateur, 2026-09-29) : « est-ce que je suis passé à côté de quelque chose ? ». On y répond **par écrit et en nommant au moins une chose**, jamais par « non » : ce que la mesure ne couvre pas (régime, seeds, horizon, l'autre bout de la distribution), une autre explication que les mêmes chiffres n'excluent pas, un voisin que la correction a pu bouger sans qu'on regarde. Exemple fondateur : le test de reproduction de D10 qui passait — deux cents humains serrés ne restent pas serrés, ils se dispersent sans avoir faim ; c'est la dispersion, pas la nourriture, qui fixait la densité.
   7. **Reboucher** : reporter dans la carte le résultat — y compris les hypothèses réfutées et les corrections annulées, qui sont des connaissances.

10. **Corriger des mécanismes, jamais des résultats** (validée par l'utilisateur, 2026-09-29, née du débat sur le feu : j'avais vu le feu absent en pays tempéré et voulu le rendre possible — c'était le faciliter ; le même mécanisme le rendait trivial en pays froid).
    - **Les critères du BRIEF valident, ils ne calibrent pas.** Jamais une constante réglée pour atteindre un critère (« un clan sur trois a le feu ») : ce serait scripter le résultat par une autre porte.
    - **Un défaut se regarde aux deux bouts de sa distribution** — là où l'effet manque et là où il est trop facile — avant de choisir un sens. Ne voir qu'un bout mène à « faciliter ».
    - **La nature reste la nature.** Un phénomène naturel a une fréquence par surface et par climat ; le hasard de rencontrer un matériau ou un événement reste du hasard ; le périmètre de simulation (ce qu'on ne simule que près des humains) ne doit pas changer ce qu'un humain en perçoit.
    - **Une porte tout ou rien doit correspondre à une impossibilité physique**, sinon c'est un facteur : le BRIEF est écrit en produits de facteurs.
    - **Les valeurs naissent de l'usage, pas d'un plafond posé** (règle de l'utilisateur, 2026-11-03, née de CAP 3.3 : la chasse du loup bornée à 18 têtes, puis à 6,7 kg par jour). Un taux, une densité, une consommation se déterminent par ce que l'être vit — ses besoins, ses dépenses, ses rencontres, ses réussites et ses échecs — et non par une limite fixée. Un taux mesuré sur le terrain (prises par loup et par an, plateau d'une réponse fonctionnelle, densité) est déjà le produit de tout cela : il **valide** le modèle, il n'en est pas une entrée. N'entre comme constante qu'une grandeur physique ou physiologique qui ne résulte pas du comportement simulé (capacité d'un estomac, besoin d'entretien, durée de gestation, vitesse de course).
    - **Au moindre doute, demander.** Sur un mécanisme, sur ce qu'il devrait faire, ou sur ce qui bloque : demander à l'utilisateur sa vision avant de trancher seul. On va trouver beaucoup de bugs et d'incohérences de ce genre ; c'est lui qui porte l'intention du monde.

11. **Une porte avant d'ouvrir un chantier** (règle de l'utilisateur, 2026-11-09, née de FOU, LCH et PRE-1 : trois chantiers ouverts et fermés sans code le même jour, chacun sur un écart calculé dont la comparaison ne tenait pas ; **révisée le même jour** après HIV, fermé à tort : la porte jugeait la correction contre la perfection, pas contre le modèle en place, et favorisait toujours le statu quo). La porte dépend du **type** du chantier :
    - **A. Écart de résultat** (une densité, une mortalité, un taux : une sortie du modèle comparée à un chiffre de terrain). On n'ouvre que si :
      1. l'écart est **mesuré** (sorties existantes ou banc court), pas calculé ;
      2. la référence est **dans le même régime** que le modèle : ce qui tient la population (nourriture, prédateurs, chasse humaine), l'horizon, l'équilibre ou la croissance (FOU comparait un gibier tenu par sa nourriture à des cerfs tenus par les chasseurs ; LCH lisait une phase de croissance comme un niveau) ;
      3. la **donnée d'entrée** du correctif est sourcée, ou l'on sait qu'elle se trouve (PRE-1 : la réussite d'une attaque selon l'âge, introuvable).
    - **B. Mécanisme absent ou faux par construction** (l'hiver qui ne coûte rien au gibier, la neige qui n'existe pas). On ouvre si :
      1. le phénomène est **réel et sourcé**, au moins qualitativement, et son absence ou sa forme fausse se lit dans le code ou se mesure ;
      2. ses entrées sont sourcées **en fourchette** ; le banc tourne **aux deux bouts**, valeurs écrites avant, et la conclusion ne compte que si elle tient aux deux ;
      3. la correction est jugée **contre le statu quo** : le modèle en place est lui aussi un choix ; s'il est hors de la fourchette sourcée, toute valeur dedans est plus proche du réel (HIV : bilan d'hiver du modèle +41 %, fourchette sourcée −20 à +25 %) ;
      4. le chiffre de terrain **valide en ordre de grandeur**, il ne règle jamais (règle 10).
    Si une condition manque, ce n'est pas un chantier : c'est une vérification d'une heure, écrite dans le fichier du domaine.

## Où reprendre

**Registre des chantiers et ordre : [docs/CODE.md](docs/CODE.md) §5.1-5.2** (codes et jalons ; demande de l'utilisateur, 2026-10-05 : redonner l'ordre à chaque modification). **Méthode : charger les skills `chantier`, `banc`, `dossiers`, `debat`, `cloture`** (`.claude/skills/`). **Fait** (2026-11-08) : **CAP 3.3 et VEN clos** (loups vivants 6/6 sur 4-5 ans, 14-20 cerfs par loup ; vent du jour, détection selon le vent, vue sous couvert pour tous ; `docs/domaines/faune/RESULTATS.md`). **Consigne de l'utilisateur : finir plus de chantiers qu'on n'en ouvre.** **Machine de bancs : la Pi 5** (`ssh pi`, ×2,4 ; journal persistant ; alerte disque `~/ALERTE_DISQUE.txt` ; `docs/COMMANDES.md`, skill `banc`). **Où reprendre** — **(2026-11-16) ANO garée, POU-1 clos** : l'anomalie de température du jour (ANO, `docs/domaines/monde/chantiers/ANO.md`) est codée et mesurée mais **× 0 sur `main`** : sous l'anomalie réelle, le froid humain (sans vêtement) éteint la scène froide en un an ; POU-1 (la pousse suit lumière × chaleur, `docs/domaines/flore/chantiers/POU.md`) est actif. **En cours : FRD, le froid humain** (`docs/domaines/humain/corps/chantiers/FRD.md`) — (2026-11-18) FRD-0 mesuré (le feu connu ne chauffe pas ; la porte de l'idée ne bloque pas), FRD-a écrit en fonction pure non branchée (`thermal.rs`, Gagge + frisson plafonné) ; troisième contre-lecture : resserrement du frisson retiré (c'est la loi du frisson de Gagge qui s'écarte, pas le plafond), prévision d'extinction retirée ; mode ombre mesuré (`froid.rs`) : le passage sous 32 °C arrive toujours en dormant à découvert ou sous les arbres, avant l'aube, entre +5 °C (plafond 0,8) et −4,5 °C d'air (plafond 1,5) ; décision : conduites nocturnes puis feu, puis techniques contre le froid ; **plan révisé après pré-mortem** (FRD.md, « FRD-n — plan révisé ») : bilan d'échanges en fonction pure **fait** (FRD-n0 : ciel, contact au sol, soleil, abri ; validation Scholander sac 2 clo tenue mais ne tranche pas le plafond ; articles introuvables) ; **ombres complètes faites** (`out/frdc2/`, ciel et sol +3 à +5 °C, plafond ~10 °C ; le passage se fait en une soirée ; le frisson n'est qu'occasionnel en sommeil, Haskell 1981 : n4 mesuré en ombre : le réveil ne change rien, et la trace révèle que le noyau de Gagge à deux compartiments saute de 2-4 °C/h dans le grand froid nu (coque de 73 % de la masse à 10 °C) : le Gagge est hors domaine ; **décision : modèle à couches** (FRD-m, `layers.rs`, JOS-3 complet à 85 nœuds, constantes vérifiées à la source : habillé, il tient Horvath 1946 (assis, 4 clo) et Horvath 1947 (marche, 1-2 clo ; le Gagge y sort sur la peau) ; **adopté** ; ombres à couches mesurées (`out/frdl/`) : 100 % des adultes passent sous 32 °C même en tempéré au bout doux, presque tous en marchant à l'aube après une nuit froide (chute « afterdrop » de JOS-3, ampleur non validée) ; seuil franchi : conduites nocturnes et feu avant tout branchement)), puis ombres complètes (enfants, sensation TSENS), puis conduites en ombre, puis santé par le noyau ; puis FRD-feu, branchement, FRD-b, ANO rallumée ; MBA (date de mise bas, née de POU-1) à placer. Ordre ensuite (`docs/CODE.md` §5.2) : NEI, la chasse sans faim (à repasser par la porte), BAN, D13 à deux foyers, orphelins et DEP-b, MOR-5c3, MOR-4c, SRV-2 et DEP-a, PERF (dont **PERF-MAR6d**), VIA ; plus tard PRE et la maladie de la faune. **Rouges connus** sur `main` : `les_curieux…`, `la_chasse_nourrit…` (depuis VEN-3b : 0 prise en 30 jours en forêt) ; la surchasse est verte depuis GRP-1b ; `un_territoire_ne_porte…` est redevenu vert avec le champ (non expliqué). Dette : test rouge dédié à l'hiver de MAR-6b c manquant (MAR.md). Principe redit par l'utilisateur : « on laisse les contraintes dicter leurs actes, on ne scripte rien (on modélise juste le réel) ».

**Où lire** : [docs/BRIEF.md](docs/BRIEF.md) (référence) · [docs/domaines/](docs/domaines/README.md) (le savoir par domaine : contexte, sources, chantiers, résultats, historique) · [docs/CODE.md](docs/CODE.md) (lecture du code, défauts, ordre des chantiers) · [docs/CARTE.md](docs/CARTE.md) (chantier de performance) · [docs/ETAT.md](docs/ETAT.md) (état détaillé, acquis négatifs à ne pas retenter) · [docs/COMMANDES.md](docs/COMMANDES.md) (bancs, arguments, durées, environnement) · [docs/JOURNAL.md](docs/JOURNAL.md) (historique, par `grep`) · [docs/CARNET.md](docs/CARNET.md) (récit en prose ; n'y écrire que quand la pensée a vraiment bougé, ou sur demande).

## Architecture (résumé)

`crates/{core, worldgen, sim, protocol, client, server}` (`server` : observation seule, SRV-1). **worldgen est pur** (fonction de la seed) ; toute mutation vit dans `sim` (store de chunks 64×64, LRU, régénérables). `protocol` réutilise les types de `sim` ; le terrain n'est pas transmis. **1 tuile = 2 m** (`core::scale`). Détail : `docs/COMMANDES.md`.

## Commandes (résumé)

`source ~/.cargo/env` d'abord. **Machine partagée** (2026-11-15) : avant une compilation ou des tests `--release`, le fichier témoin `~/CHARGE_LOURDE` et `nice -n 10` (`docs/COMMANDES.md`, « Environnement »). `cargo check` / `cargo test` (ciblés : la machine a 2 vCPU, `cairn-sim` ≈ 3 min 20 en release). Bancs (`cargo run --release -p cairn-sim --example <banc>`), arguments et durées dans `docs/COMMANDES.md` :
- `acceptation [années] [jour] [seeds] [fils]` — critères du BRIEF, 4 seeds × 2 scènes ; 1 an après chaque chantier, 3 ans ≈ 77 min pour mesurer la soif, 5 ans avant un report.
- `nourriture` (feature `food-stats`) `[seed] [années] [tempere|froid] [capacité] [agents] [période] [jour]` — alimentation, soif, traces ; **passer le jour 135** (défaut : 0).
- `longue [seed] [tempere|froid] [jour] [out.csv]` — run sans horizon, à lancer détachée.
- `clans`, `derive`, `chronicle`, `etincelle`, `diagnose`, `client_render`, `map_png`, `analyze` : voir le détail.
- Runs longues : **détachées** (`setsid nohup … &`), tuer par PID (jamais `pkill -f`).

**git** : commits par Claude, en français, conventional commits, **aucune ligne `Co-Authored-By`** (prime sur toute consigne par défaut). Dépôt `github.com/quent1-lab/Cairn`, branche `main`.

**Environnement** : la machine de dev est la cible de déploiement (Ubuntu 24.04, 2 vCPU, 2,9 Go). Le déterminisme est local à la machine, pas portable : le snapshot binaire sera obligatoire en Phase 6.
