# Cairn — instructions pour Claude

Simulateur d'évolution culturelle et technique **émergente** sur un **globe fini** : humains, animaux et plantes simulés à partir de règles réelles, technique combinatoire, serveur Rust persistant, plateforme web WASM en 3D pixel-art ; la divinité vient après tout le reste.

**Référence obligatoire : [docs/BRIEF.md](docs/BRIEF.md)** (version 2, 2026-11-23) — vision, monde, vivant, technique, architecture ; jalons dans [docs/PLAN.md](docs/PLAN.md). À consulter avant toute décision de conception.

## Contexte de travail

- Finalité : d'abord le plaisir de regarder le monde, puis le portfolio. **L'utilisateur porte la vision et n'écrit pas de code** ; l'apprentissage de Rust n'est plus un but (BRIEF v2). Les commentaires du code documentent le domaine.
- Répondre **en français**.
- **Économie de tokens** (règle de l'utilisateur, 2026-10-05) : ne lui écrire **que** les conclusions d'une mesure ou d'un chantier, et les questions de fonctionnement (décision de modèle, vision, blocage). Pas de compte rendu d'étape, pas de récit de ce qu'on va faire ; le détail va dans les fichiers (prédictions, journal, carte), pas dans la réponse.
- **Économie de tokens, suite** (2026-10-05) :
  - **Lecture ciblée** : explorer librement (la règle 9 l'exige), mais par `grep` et plages de lignes ; jamais `docs/archives/JOURNAL.md` en entier (218 k caractères) ni un gros fichier de sortie de banc — on en extrait les colonnes utiles.
  - **Les traces vont dans les domaines** (décision de l'utilisateur, 2026-10-16) : `docs/domaines/<domaine>/` a la même structure partout — `CONTEXTE.md`, `SOURCES.md`, `CHANTIERS.md`, `RESULTATS.md`, `HISTORIQUE.md`, `chantiers/<CODE>.md` (skill `dossiers`, index `docs/domaines/README.md`). `docs/CODE.md` garde la carte globale et l'ordre ; `docs/archives/JOURNAL.md` et `docs/archives/ETAT.md` sont des archives ; `out/` ne garde que les sorties brutes (non suivi par git). Ici, seulement un renvoi au plan (« Où reprendre »).
  - **Sous-agents** (règle validée par l'utilisateur, 2026-10-16), un à la fois, définis dans `.claude/agents/` (règles et modèle inclus) :
    1. **`sourceur`** (Sonnet) : un chiffre réel, son unité, sa population, son lien, sans interprétation. Il va dans `SOURCES.md`.
    2. **`contradicteur`** (Opus) : débat sur un chantier — conteste les conclusions, propose d'autres explications et des axes d'amélioration, à partir des seuls fichiers. À la fin d'un jalon mesuré, après deux réfutations de suite, ou avant une question de vision (skill `debat`, deux tours au plus).
    3. **`chercheur`** (Haiku) : « où est X » quand cela balaierait beaucoup de fichiers.
    4. **`documentaliste`** (Sonnet ; décision de l'utilisateur, 2026-11-08) : **à chaque fin de chantier**, met en cohérence les traces du domaine, `docs/CODE.md` et la page lisible `docs/carte.html`, en recopiant les fichiers du chantier (aucun fait créé, aucun code, aucun commit). Je relis son rendu et je commite (règle 9).
    Jamais pour lire du code à diagnostiquer (les bugs de ce projet sont dans les détails), écrire du code de simulation, lancer un banc (2 vCPU, risque de manque de mémoire) ni décider. Ce qu'ils rendent va dans les fichiers du domaine ; seule la conclusion entre dans la réponse.
  - **Fin de chantier** : tout l'état étant écrit dans les fichiers, proposer `/clear`.

## Cohabitation : deux sessions (décision de l'utilisateur, 2026-11-18)

Règles de la machine (ressources, ports, travail lourd, sessions) : @~/vm/MACHINE.md

Deux sessions Claude travaillent en même temps sur Cairn. Chacune se reconnaît à son dossier. **La session sim pilote la session web** (2026-11-23) : tâches par message (`SendMessage`), relecture, intégration.

| | Session **sim** | Session **web** |
|---|---|---|
| Dossier | `~/Cairn` (branche `main`) | `~/Cairn-web` (worktree, branche `web`) |
| Session (tmux, service, pilote) | `cairn-sim` (`claude@cairn-sim.service`) | `cairn-web` (`claude@cairn-web.service`) |
| Territoire | `crates/{core,worldgen,sim}`, bancs, la Pi, `docs/domaines/` sauf `interface/` | `crates/client/`, `crates/server/` (affichage, diffusion), `docs/domaines/interface/`, `docs/domaines/STYLE.md` ; pour J1, `crates/{matiere,journal,bac}` (relus par la session sim ; `cairn-matiere` devient partagée à J3) |

1. **Territoire.** On ne modifie que son territoire. `crates/protocol` et les types de `sim` que lit le client sont **partagés** : un changement se demande à l'utilisateur et se fait côté sim. La session web ne change **aucun comportement simulé** (règle 1, déterminisme) : elle affiche ce que la simulation produit.
2. **Git.** La session web ne commite que sur `web`, dans `~/Cairn-web`, et ne touche jamais `~/Cairn`. Elle se **rebase sur `main`** avant chaque fin de chantier (`git rebase main` : `main` est la branche locale commune aux deux worktrees). L'intégration dans `main` se fait par **avance rapide** (`git merge --ff-only web`), depuis `~/Cairn`, par la session sim, quand la session web rend un travail (la session sim pilote la session web : elle lui envoie ses tâches par message et relit son rendu, décision de l'utilisateur, `docs/CADRAGE.md` §24). Poussée : seulement sur demande de l'utilisateur, pour les deux.
3. **Fichiers communs.** `docs/CODE.md` : chacun ne réécrit que les sections de son territoire ; le registre et l'ordre des chantiers (§5.1-5.2) restent à la session sim ; la session web tient son registre dans `docs/domaines/interface/CHANTIERS.md`. La page lisible `docs/carte.html` n'est mise à jour que par la session sim. Ce fichier `CLAUDE.md` appartient à la session sim ; l'état de la session web vit dans `docs/domaines/interface/CHANTIERS.md`.
4. **Machine partagée** (ressources et occupants : `~/vm/MACHINE.md`). Un seul travail lourd à la fois sur toute la machine : avant toute compilation `--release`, construction WASM (`crates/client/build.sh`) ou `cargo install`, regarder `~/CHARGE_LOURDE` ; s'il existe, attendre en tâche de fond qu'il disparaisse ; sinon le créer, travailler sous `nice -n 10`, le supprimer à la fin. Chaque worktree a son `target/` (~4 Go) : regarder `df -h /` avant un premier build. Jamais `pkill -f` ; tuer par PID.
5. **Serveurs de test** (session web) : ports **8090 à 8099** (8080 et 9925 sont pris), lancés détachés dans une scope plafonnée (`systemd-run --user --scope -p MemoryMax=800M`), tués par PID en fin de travail.
6. **La Pi** est réservée aux bancs de la session sim.
7. **Méthode.** La session web suit le noyau : `cadrage` pour une fonctionnalité, `style-visuel` avant tout visible (le style vit dans `docs/domaines/STYLE.md`, à définir avec l'utilisateur), `style-redaction` pour un texte destiné à d'autres, `dossiers` pour ranger (domaine `interface`). Vérifier un rendu sans navigateur : `cargo run --release -p cairn-client --example preview` ou `client_render` (PNG dans `out/`, propre à chaque worktree).
8. **Moins de questions, moins de messages** (décision de l'utilisateur, 2026-12-11 : trop de questions où il clique « recommandé », trop de messages entre sessions qui ne servent pas à l'autre ; prime sur « au moindre doute, demander » du noyau). Vaut pour les deux sessions.
   - **Questions à l'utilisateur** : seulement quand sa réponse change le modèle ou la vision **et** que les options se valent. Sinon, appliquer sa propre recommandation, l'écrire datée comme « choix de Claude » dans le `CONTEXTE.md` du domaine, et la citer en une ligne dans la conclusion : l'utilisateur la renverse s'il veut. Une question posée ne se répète pas d'un message à l'autre.
   - **Messages entre sessions**, trois cas seulement : une **demande d'action** (un banc sur la Pi, avec commit et commande ; une avance rapide, avec la tête de `web`), une **relecture** (par la session sim, du seul diff qui touche une crate partagée ou une loi de `cairn-matiere`, avant l'intégration ; le plan, c'est le pré-mortem du contradicteur de la session web), une **réponse** à une demande. Pas de compte rendu ni de conclusion de mesure : elles vivent dans les fichiers, que l'autre lit s'il en a besoin.

## Règles non négociables (BRIEF §0 et §11)

1. **Émergence stricte** : aucun comportement narratif scripté. Les « âges » sont des étiquettes dérivées, jamais des conditions de déblocage.
2. **Aucune dépendance sans justification** face à une implémentation maison de ~50 lignes.
3. Simple et lisible d'abord ; **optimiser seulement après mesure**.
4. **Déterminisme bit-à-bit** : RNG dérivé de la seed globale (`cairn-core`), jamais d'itération sur `HashMap` dans la simulation.
5. Chaque incrément produit quelque chose de **visible et testable**.

## Méthode — les règles payées cher

Chacune vient d'une erreur réelle, pas d'un principe. Elles priment sur l'intuition. Par thème : **mesurer** 1, 2, 3, 5, 7, 8 ; **changer le code** 4, 6, 10 ; **organiser le travail** 9, 11 ; la méthode de chantier de la refondation (budget, critère de fin, un chantier ouvert par session, profondeur 1) est dans `docs/CADRAGE-COMPILE.md` partie H.

1. **Mesurer, jamais déduire.** Une formule d'état stationnaire appliquée à un système qui oscille donne un chiffre faux et convaincant. Si une grandeur compte, on l'instrumente à la source.
2. **Un banc doit dire dans quel régime il mesure.** Sept hypothèses ont été « réfutées » par des bancs qui testaient tous le même coin de l'espace des paramètres sans le dire. Le scénario réel vivait trente fois plus clairsemé que le test le plus clairsemé. Toute mesure affiche ses conditions.
3. **La cadence d'échantillonnage suit le phénomène, pas l'impatience.** Relever toutes les dix minutes un cycle dont la période se compte en années de jeu fait lire du bruit comme une tendance — quatre revirements en une heure.
4. **Un changement, une chose.** Une correction glissée dans un refactor rend les deux invalidables ensemble. On sépare, quitte à refaire la mesure.
5. **Deux compteurs indépendants qui doivent concorder.** Les bugs de ce projet ne crashent pas : ils produisent un monde *plausible* (des plaies qui ne tuent pas, une végétation qui ne repousse plus). Seule la confrontation de deux mesures les attrape.
6. **Un test qui ne casse pas avant le correctif ne prouve rien.** On écrit la reproduction d'abord, on la voit échouer, puis on corrige.
7. **Une seule seed ne caractérise pas un système chaotique.** Le diagnostic « la faune est le seul effectif non borné » a tenu des semaines sur seed 42 ; trois autres seeds font l'inverse (extinction des proies). Un couple proie-prédateur non amorti part d'un côté ou de l'autre selon le tirage — le lire une fois, c'est lire un tirage. Toute affirmation sur les effectifs se vérifie sur **au moins quatre seeds**, et ne compte que si elle va dans le même sens partout. Corollaire : on écrit ses prédictions *avant* de regarder les résultats.
8. **Un verdict qui compare deux moyennes suppose une grandeur monotone.** Le banc de dérive juge sur l'écart 3ᵉ/4ᵉ quart : aveugle à un changement de **niveau absolu** (même écart relatif depuis une base six fois plus basse) et trompeur sur une grandeur qui **oscille** avec une période comparable au quart. Un correctif qui transforme un cliquet en réservoir y apparaît donc *pire*. La statistique suit la forme du phénomène : minimum et médiane pour un réservoir, pente pour un cliquet.

9. **La carte d'abord, et elle se tient à jour** (règle de l'utilisateur, 2026-09-29). La carte, c'est [docs/CODE.md](docs/CODE.md) — ce que le code fait, lu dans le code — et sa **version lisible**, `docs/carte.html`, tenue à jour dans le dépôt à la clôture d'un chantier (plus publiée en artefact : décision de l'utilisateur, 2026-11-24, l'artefact n'étant plus accessible). **`docs/CODE.md` se met à jour dès qu'un module est ajouté ou touché**, dans le même mouvement que le commit. On a failli régler les performances de comportements que le modèle de base ne devrait pas produire : la lecture du code, pas le chantier en cours, décide de ce qu'on traite. La boucle :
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

12. **Le garde-fou de cap** (règle de l'utilisateur, 2026-12-07, née de LOU : six chantiers emboîtés sans budget ni critère de fin, la voie B jamais commencée). Chaque chantier ouvert porte en tête un bloc `## Cap` (statut, ce qu'il sert, échéance, critère de fin, chaîne et profondeur, profondeur autorisée, dernier point de cap = un commit, dérogations). Le script `.claude/garde/garde.py`, lancé par crochet à chaque message de l'utilisateur et après chaque `git commit`, sans modèle de langage, alerte quand : échéance dépassée, profondeur au-delà de l'autorisée, plus de 3 décisions de cadrage, 3 prédictions réfutées ou plus, plus de 2 bancs longs (« Banc lancé ») depuis le dernier point, fichier de plus de 400 lignes. **À l'alerte, je m'arrête et je pose une question « point de cap »** (continuer avec dérogation datée, suspendre ou clore, recadrer). **Seul l'utilisateur accorde une dérogation** ; j'écris sa réponse dans le bloc, et le point de cap passe au commit qui l'enregistre. Le contradicteur, à chaque jalon, répond aussi à « ce chantier sert-il encore son but ? ».

## Où reprendre

**État (2026-12-20, fin d’ANO-g)** : plan validé dans [docs/PLAN.md](docs/PLAN.md) ; **LOU clos** (CADRAGE §54) ; la coexistence des prédateurs **suspendue jusqu'à J2** (forme cible : espèces nommées décrites par des traits sourcés, §55) ; **la session sim est passée à J2** (le globe, `docs/domaines/monde/chantiers/J2.md` ; rayon 305,6 km, 50 ans de jeu par jour réel visés sur la Pi, plancher 20 : §56-57). **J2-a0 clos** (`2655a74` : la géométrie passe par `cairn_core::geo`, T0 9/9 au bit près ; T0 figé aujourd'hui à `71c19c2` (HUM-1), rejouer un commit : `~/cairn/out/j0/verif.sh <commit>` sur la Pi).

**J2-a1 clos** (`06e3334` : `cairn_core::globe`, atlas à bandes espacées, métrique vraie, testé seul ; `delta` ≈ 300 ns, J2-d compte les appels avant de brancher ; la cellule de mémoire coupée au bord des faces, choix de Claude, `monde/CONTEXTE.md`).

**J2-a2 clos** (2026-12-12, `6c4771d` : le générateur sur le globe, plan au bit près, carte `globe_png` ; après contre-lecture, le centre du globe ôté d'un zéro du bruit : globes tout ou rien, jamais deux terres ; `docs/domaines/monde/chantiers/J2-a2.md`).

**J2-b1 clos** (2026-12-13, `7577c39` ; `docs/domaines/monde/chantiers/J2-b1.md`) : l'échelle des continents du globe en rayons, 350 km au rayon de Cairn (décision de l'utilisateur, sur planche) ; 177/200 seeds à au moins deux terres de 10 000 km², forme gardée de R/2 à 2R ; aucune échelle ne donne les 4 grandes masses de la Terre (H-champ, spectre de gain 0,5) ; le test des coutures juge la médiane par arête et ne voit pas un défaut des seuls fronts (à garder en tête pour HUM-0).

**HUM-0 clos** (2026-12-13, `6f3f63a`, `3d98e52` ; `docs/domaines/monde/chantiers/HUM-0.md`) : l'humidité sans marches (côte, équateur, coutures) ; aucune bande calme n'est un désert.

**HUM-1 clos** (2026-12-13, `bed620f`, `2629f42`, tests `71c19c2` ; T0 refigé à `71c19c2` ; `docs/domaines/monde/chantiers/HUM-1.md`) : la terre ne rend que 65 % de la pluie, l'air de l'amont part de l'état de l'amont ; des déserts apparaissent ; sur le globe ils tiennent à **la porte du calme** (le vent nul, exact et immobile à 30° et aux pôles) ; coût de l'humidité × 3-10 ; `un_enfant_suit_sa_mere` en attente (`NUI-1`).

**HUM-2a clos** (2026-12-17, `a277a9f`, contre-lecture `b2a11a2` ; `docs/domaines/monde/chantiers/HUM-2a.md`) : le mélange par les tourbillons, une diffusion sourcée (r = 0,40) calculée sur **une grille précalculée du globe** (`humidity_grid`, allumée par défaut, 24-27 s par monde ; le plan inchangé au bit près, T0 intact) ; plus de bords nets ni de porte du calme, mais **plus aucun désert** (ils ne tenaient qu'au calme exact ; effacés dès r = 0,21). HUM-2 clos avec HUM-2b.

**SEC clos** (2026-12-17, `d610425` ; `docs/domaines/monde/chantiers/SEC.md`) : l'équivalence d'échelle du globe (une longueur de la Terre × R / R_Terre, le pas garde longueur et durée) ; la pluie de base des terres ramenée à la planète par la longueur de recyclage λρ = 1 600 km (décision de l'utilisateur) ; le mélange par pas n'en dépend pas (une première version le faisait suivre : erreur relevée par la contre-lecture, corrigée). Les déserts reviennent dans l'intérieur des grandes terres (26 / 4 / 0 / 16 % des terres, 4 seeds) ; les biomes y font des anneaux qui suivent les côtes (« bulles », à juger sur les cartes suivantes) ; les plaines ne sèchent pas le long du vent (non expliqué).

**SUB clos** (2026-12-17, `9c5a18d` ; `docs/domaines/monde/chantiers/SUB.md`) : les biomes du globe lisent **la pluie** (SUB-1, en service ; le Sahara garde autant d'eau dans l'air que l'Europe de l'Ouest) ; la subsidence (SUB-2 : divergence du vent de surface, loi f(ω) mesurée sur GPCP et NCEP par `scripts/sub/climatologie.py`) est codée mais **éteinte** (décision de l'utilisateur) : sa ceinture tombe 5 à 10° trop près du pôle et elle baisse l'efficacité de tout le globe.

**OMB clos** (2026-12-17, `ec8e9f5` ; `docs/domaines/monde/chantiers/OMB.md`) : sur la grille du globe, le mélange paie le relief et sa pluie compte pour les biomes (ombres plus creuses, forêt +2 à +5 points) ; la pluie des sauts dépend de leur découpe : la forme « mémoire de l'altitude » au registre (`OMB-2`).

**VLO clos** (2026-12-17, `95c0961` ; `docs/domaines/monde/chantiers/VLO.md`) : le vent qui varie avec la longitude, tiré d'une loi terres → pression → vent mesurée sur la Terre (NCEP), en service sur la grille du globe, effacé de 15° à 5° de latitude (la loi n'y tient pas) ; les traînées obliques ont disparu des cartes, les terres sèchent un peu ; `VLO-2` au registre (le frottement sourcé d'abord : r ≈ 2-4 / jour plutôt que 1).

**HUM-2b clos** (2026-12-18, `5e92b5f`, contre-lecture `67481fb` ; `docs/domaines/monde/chantiers/HUM-2b.md`) : les ceintures du vent zonal migrent avec la saison (loi mesurée sur la Terre : ±9,5° à l'équateur, ±3,9° à 30°, ±2,6° à 60°), humidité et pluie moyennées sur 3 moments de l'année, allumé par défaut (décision de l'utilisateur) ; effet faible (équateur +0,02 à +0,04, déserts −2 à −4 points), grille × 3 (26-34 s par monde sur la VM) ; les moussons (`HUM-2b-2`) au registre.

**J2-b2 clos** (2026-12-18, sans code ; `docs/domaines/monde/chantiers/J2-b2.md`) : les taches de forêt du globe dans l'ordre de grandeur de la Terre ramenée ; les taches d'exposition aussi (rapport 0,6-1,3 sur Copernicus), mais sans réseau de drainage ; exposition et sol (SoilGrids, Sala 1988) ne feraient qu'un fondu de 0,1 à 1,3 km contre 2-21 km : **le fondu viendra de la végétation simulée** (feu, herbivores, années sèches ; décision de l'utilisateur) ; `EXP` et `SOL` au registre.

**REL clos** (2026-12-18, `150cb1d`, `05ce007`, `cff31d7` ; `docs/domaines/monde/chantiers/REL.md`) : le relief du globe a la rugosité de la Terre (spectre et zones de ≈ 28 km).

**REL-c clos** (2026-12-18, `d6c5ba9`, `a1cf9ef` ; `docs/domaines/monde/chantiers/REL-c.md`) : continents et mer ramenés, plateaux à la hauteur de la Terre ; relief 2 à 3 fois trop raide, prix accepté (les hauteurs priment).

**PLT clos** (2026-12-19, `5b9cbdaa` ; `docs/domaines/monde/chantiers/PLT.md`) : plateaux et zones de rugosité du globe à 4 octaves (4 plutôt que 5 : choix de Claude, non sourcé) ; plaines 1,02-1,07° à 900 m (1,50-1,61° avant, Terre 0,58°), hauteurs inchangées ; le reste de l'écart : la rampe depuis la côte et, à l'intérieur, le relief fin superposé aux plateaux (`REL-c2`) ; les marches n'apportent rien.

**REL-c2 clos sans code** (2026-12-19, `60f11c6d` ; `docs/domaines/monde/chantiers/REL-c2.md`) : le relief de PLT gardé ; le massif est le plus gros terme du variogramme à 10-30 km ; le spectre réajusté rend le variogramme de la Terre mais raidit les plaines ; monter σ des zones baisse la rugosité partout sans la disperser ; ce qui fait la dispersion n'est pas identifié (`REL-c3` au registre : la mesurer par terme d'abord).

**J2-c ouverte** (2026-12-20, `docs/domaines/monde/chantiers/J2-c.md`) : le climat vrai. **J2-c1 clos** (2026-12-20, `60c12c90`, table corrigée `9ac11f21` ; `J2-c1.md`) : la température moyenne du globe suit la Terre au niveau de la mer (NCEP R1), plan au bit près. **J2-c2 clos** (2026-12-20, `088c7801` ; `J2-c2.md`) : la saison du globe (demi-amplitude A1, retard du maximum) par une loi de la Terre selon la part de terres **en amont du vent** ; champ `WorldGen::seasonal_cycle`, lu par rien encore, plan au bit près. **J2-c3 clos** (2026-12-20, `d54c485c`, `e3bd298b`, `bfb7a5ce` ; `J2-c3.md`) : la simulation lit le climat de sa tuile (`Climate::new(&WorldGen)`, `Climate::local(x, y)` : latitude vraie, A1 et retard sur le globe), plan au bit près (T0 9/9) ; la déclinaison linéaire manque le critère 4 au-delà du cercle polaire (38 min, 4 jours polaires par an ; 2 à 8 min de lumière vécue en deçà) : **au début de J2-d, la déclinaison vraie puis les 365 jours (deux commits), et l'heure solaire locale** (le midi suit la longitude). **ANO-g clos** (2026-12-20, `e26b81cd` ; `ANO-g.md`) : sur le globe, l'anomalie du jour se lit sur la sphère (réseau 3D au pas du plan ramené, corrélation 0,52 à 58 km, sans couture) ; elle reste éteinte jusqu'au corps de J3. **PLU clos** (2026-12-20, `7167bd02`, `7712c8c3`, contre-lecture `77adec4d` ; `PLU.md`) : le mouvement vertical (subsidence ω_pic = 14 et ascendance mesurée, + 1,6 % par hPa/j) en service sur le globe, lu par moment de l'année ; il ne fait pas la saison sèche (r1 des tropiques 0,15-0,28 contre 0,87-1,40 sur la Terre ; à 5-10° la pluie culmine en hiver, h baisse sous la convergence calme) ; forêt de 15-35° − 6 à − 12 points ; le cycle de la pluie (`WorldGen::seasonal_precipitation`) gardé mais **non branché à J2-d avant HUM-2b-2** (choix de Claude). **Suite** : NEI (J2-c), puis J2-d. Au registre : `BIO` (seuils des biomes), `REL-c3` (après J2-d), `NTP` (le bruit de ± 3 °C de la moyenne, échelle 5 à 10 fois trop grande). La liste de la faune attend (`docs/domaines/faune/CHANTIERS.md`). J1 v2a close (2026-12-11, `4d0f2b1`).

**Session web** : **le défilé des seeds** (DEF, `docs/domaines/interface/chantiers/DEF.md`, intégré `aae1298`) peut tirer son lot de 40 seeds sur la tête de `main` après la clôture de REL-c (commit envoyé à la session web) ; J1 v2b close (2026-12-12, `6363145`) ; vues du globe (J2-e) à mon signal. Anciens « Où reprendre » : `docs/archives/OU-REPRENDRE-2026-11-23.md`.

**Où lire** : [docs/BRIEF.md](docs/BRIEF.md) (référence, version 2) · [docs/PLAN.md](docs/PLAN.md) (jalons J0-J3, ménage) · [docs/CADRAGE-COMPILE.md](docs/CADRAGE-COMPILE.md) (décisions en détail ; ouvert : partie I) · [docs/CADRAGE.md](docs/CADRAGE.md) (journal des décisions, §24 et suivants pour les dernières) · [docs/INVENTAIRE.md](docs/INVENTAIRE.md) (l'existant, chantiers gelés, rouges, graphe des modèles) · [docs/domaines/](docs/domaines/README.md) (le savoir par domaine) · [docs/CODE.md](docs/CODE.md) (lecture du code, registre) · [docs/COMMANDES.md](docs/COMMANDES.md) (bancs, arguments, durées, environnement) · [docs/CARNET.md](docs/CARNET.md) (récit, n'y écrire que quand la pensée a vraiment bougé) · [docs/archives/](docs/archives/README.md) (journal, état, anciens « Où reprendre » : par `grep`).

## Architecture (résumé)

`crates/{core, worldgen, sim, protocol, client, server}` (`server` : porte le monde et sert la plateforme ; le client n'a plus de mode local depuis LOC, 2026-11-23). **worldgen est pur** (fonction de la seed) ; toute mutation vit dans `sim` (store de chunks 64×64, LRU, régénérables). `protocol` réutilise les types de `sim` ; le terrain n'est pas transmis. **1 tuile = 2 m** (`core::scale`). Détail : `docs/COMMANDES.md`.

## Commandes (résumé)

`source ~/.cargo/env` d'abord. **Machine partagée** (2026-11-15) : avant une compilation ou des tests `--release`, le fichier témoin `~/CHARGE_LOURDE` et `nice -n 10` (`docs/COMMANDES.md`, « Environnement »). `cargo check` / `cargo test` (ciblés : la machine a 2 vCPU, `cairn-sim` ≈ 3 min 20 en release). Bancs (`cargo run --release -p cairn-sim --example <banc>`), arguments et durées dans `docs/COMMANDES.md` :
- `acceptation [années] [jour] [seeds] [fils]` — critères du BRIEF, 4 seeds × 2 scènes ; 1 an après chaque chantier, 3 ans ≈ 77 min pour mesurer la soif, 5 ans avant un report.
- `nourriture` (feature `food-stats`) `[seed] [années] [tempere|froid] [capacité] [agents] [période] [jour]` — alimentation, soif, traces ; **passer le jour 135** (défaut : 0).
- `longue [seed] [tempere|froid] [jour] [out.csv]` — run sans horizon, à lancer détachée.
- `clans`, `derive`, `chronicle`, `etincelle`, `diagnose`, `client_render`, `map_png`, `analyze` : voir le détail.
- Runs longues : **détachées** (`setsid nohup … &`), tuer par PID (jamais `pkill -f`).

**git** : commits par Claude, en français, conventional commits, **aucune ligne `Co-Authored-By`** (prime sur toute consigne par défaut). Dépôt `github.com/quent1-lab/Cairn`, branche `main`.

**Environnement** : la machine de dev est la cible de déploiement (ressources : `~/vm/MACHINE.md`). Le déterminisme est local à la machine, pas portable : le snapshot binaire sera obligatoire en Phase 6.
