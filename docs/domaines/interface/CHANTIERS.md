# Chantiers — Interface

Registre local : code, état (✔ fait · ▶ en cours · ○ à faire · ? en attente d'une
décision), une ligne, le fichier du chantier. Tenu par la session web.

Codes de ce domaine : IHM (plan d'ensemble), STY, ACC, DOC, ISO, ECH, MINI, FON, TEC, AFF, E3D, INV, LOC, REJ, COTE, DEF, J2-e, ARB, GLO

- ✔ **IHM-0** audit et découpage de l'interface — [chantiers/IHM.md](chantiers/IHM.md)
Ordre et contenu de départ : [chantiers/IHM.md](chantiers/IHM.md) §11. Chaque chantier
s'ouvre par une revue d'entrée avec l'utilisateur.

- ✔ **STY** piste D (fini de A, identité de B), sombre — `docs/domaines/STYLE.md`
- ✔ **SITE** squelette : accueil, monde, documentation
- ✔ **ACC** `/api/status`, accueil d'un monde, bancs de la Pi (vignette du monde reportée à ISO)
- ✔ **DOC-1** graphe des modèles et de leurs flux
- ✔ **DOC-2** ouvrir un modèle : sous-modèles, entrées, sorties (les 13 modèles décrits ; constantes vérifiées par le test)
- ✔ **DOC-3** comment un humain choisit (intérieur du modèle, humain réel en direct)
- ✔ **DOC-4** arbre des techniques et contexte des découvertes (contexte limité à ce que la Chronique dit : qui, clan, date ; le lieu et la pression du moment restent à exposer)
- ✔ **OBS-1** vue d'observation épurée, liens profonds, gestes tactiles, mise en page étroite (tactile non essayé sur un vrai écran tactile)
- ▶ **OBS-2** inspection et Chronique en direct (faites en HTTP dans OBS-1 ; restent les traits, savoirs, lignée, et les gestes divins = JEU)
- ○ **JEU** jouable : Foi et gestes divins sur le fil — **un seul dieu par monde** (décision 2026-11-19)
- ✔ **ISO-0** prototype isométrique local, banc de rendu — [chantiers/ISO.md](chantiers/ISO.md) (mesuré sur la machine de référence : 62 images/s à tous les paliers, on reste en canvas 2D)
- ▶ **ISO-1…4** décor procédural (premier passage fait), sprites (**ISO-2 fait** : humains et bêtes à l'échelle réelle ; à-coups mesurés : la simulation dans le fil de l'affichage, 80 à 230 ms par tick ; **ISO-S fait** : l'isométrique en mode serveur, constructions dessinées, planche validée), **lumière (ISO-4 fait** : jour, nuit, crépuscules tirés du soleil simulé ; nuit sombre mais lisible), paliers de zoom (ISO-3 fait : isométrique jusqu'à 8 km, cuisson en points de ~4 px, couvert d'arbres au loin ; essayé et validé par l'utilisateur le 2026-11-20), lumière
- ✔ **MINI** mini-carte au zoom (demande de l'utilisateur, 2026-11-19) : le monde global et la zone regardée ; s'adapte au zoom ; on déplace la vue en faisant glisser le cadre de la zone sur la mini-carte. MINI-1 essayée et validée par l'utilisateur (2026-11-20) — [chantiers/MINI.md](chantiers/MINI.md)
- ✔ **ECH** échelle : le monde n'a aucune structure entre 2 m et ~10 km (mesuré) ; quatre corrections de dessin intégrées ; P7 demandée à la sim — [chantiers/ECH.md](chantiers/ECH.md)
- ✔ **FON** biomes fondus et cohérents entre zooms : grille d'humidité commune, eau selon la profondeur, frontières en bande ; **FON-2** : le mode local prend l'humidité du serveur (stries mesurées, un seul monde par seed) — [chantiers/FON.md](chantiers/FON.md)
- ✔ **SPR** homme et femme distincts sur les sprites : chevelure, barbe, tête ×1,35 (rangée 4 choisie par l'utilisateur, 2026-11-20) — [chantiers/SPR.md](chantiers/SPR.md)
- ○ **LOUPE** suivre un humain à 1:1 (et suivre en isométrique ; bulle temporelle, demande sim)
- ✔ **AFF** consommer le moins possible sans perte de fonction ni de qualité : **AFF-1** ne redessiner que si l'image change, **AFF-3** cuisson ×1,8, **AFF-4** décor avec son sol et plus de chasse des blocs visibles, **AFF-5** sol assemblé gardé (machine de référence : sol ÷ 15, 9 → 100 images/s en marche, rien à l'arrêt) ; reste : les arbres un par un au zoom de la loupe, le direct — [chantiers/AFF.md](chantiers/AFF.md)
- ✔ **TEC** l'arbre technologique du monde observé, depuis la vue : découvertes, oublis, **ce qui est à portée de chaque clan**, bandeau des découvertes — [chantiers/TEC.md](chantiers/TEC.md)
- ✔ **DOC-6** documentation en une page qui tient dans l'écran (seuls les textes défilent), arbre des techniques de gauche à droite à liens droits, texte d'explication retiré du dessus des graphes
- ✔ **SUI** le suivi (`/suivi/`, privé, 2026-11-26) : feuille de route, questions en attente, journal, pages de J0 et J1, relus à chaque requête dans `main` et les sorties des bancs — [chantiers/SUI.md](chantiers/SUI.md)
- ○ **DOC-5** bacs à sable
- ▶ **PRO** demande groupée de protocole — [PROTOCOLE.md](PROTOCOLE.md) (réponse sim reçue ; **P8** fuite et mère du nourrisson, **P9** coût d'un tick, cible 50 ms natif : envoyées le 2026-11-19, nuit)
- ✔ **E3D** essai d'une vue 3D pixel-art, vrai terrain et arbres en nombre réel, banc intégré, jugé sur les machines de l'utilisateur (cadrage §22-23) ; **E3D-R** le rendu sur un relief réel (Gavarnie) — [chantiers/E3D.md](chantiers/E3D.md)
- ✔ **INV** inventaire du client et du serveur pour la remise en ordre : types de `sim` lus, ce que J0 à J3 cassent, verdicts — [INVENTAIRE-CLIENT.md](INVENTAIRE-CLIENT.md)
- ✔ **LOC** retrait du mode local : le client n'a plus que l'observateur ; WASM 2,47 → 0,68 Mo ; gestes divins sans interface jusqu'à JEU — [chantiers/LOC.md](chantiers/LOC.md)
- ✔ **3D-a** seuils de détail relatifs au pixel (maquette `e3d-a.html`) : seuil tenu au pixel ×1 sur l'écran de l'utilisateur (2 880 × 1 800) et au téléphone, v6 comme 3D-a (plafond de 60 Hz) ; 3D-a reste par défaut (−45 % de triangles) ; grand écran non tranché, plus accessible ; serveurs arrêtés — [chantiers/E3D.md](chantiers/E3D.md)
- ✔ **REJ** rejeu WASM contre natif (`docs/ARCHITECTURE.md` §9) : terrain (4 seeds, toute la planète, 9 couches) et marche identiques au bit près, témoin de la bibliothèque standard différent sur 9 fonctions sur 9 ; la loupe passe par `hypot_p` ; `crates/client/rejeu.sh` — [chantiers/REJ.md](chantiers/REJ.md)
- ✔ **COTE** le client voit la mer au-delà du bord de l'île (CADRAGE §31.6) : `Hello::land`, protocole 6, `world_of` ; élévation client = simulation au bit près sur 29 160 points, côte droite à 100 km du foyer — [chantiers/COTE.md](chantiers/COTE.md)
- ✔ **J1-pré** puis **J1 v1** le bac à sable de la technique (demande de la session sim, 2026-11-24 ; v1 close le 2026-11-28) — vit dans le domaine technique, [../technique/chantiers/J1.md](../technique/chantiers/J1.md) §3.4
- ✔ **J1 v2** (tâche de la session sim, 2026-12-11) : v2a close le 2026-12-11, v2b close le 2026-12-12 — vit dans le domaine technique, [../technique/chantiers/J1-v2b.md](../technique/chantiers/J1-v2b.md) §8
- ✔ **DEF** le défilé des seeds du globe, que l'utilisateur classe (demande de la session sim, 2026-12-18 ; piste A, modes globe et à plat ; lot de 40 noté ; clos le 2026-12-19) — [chantiers/DEF.md](chantiers/DEF.md)
- ✔ **J2-e** les vues du globe (orbite, descente au sol, lumière à la latitude vraie, 3D pixel-art), sur le générateur seul ; 60 images/s au téléphone, 90 sur PC ; clos le 2026-12-22 — [chantiers/J2-e.md](chantiers/J2-e.md)
- ○ **GLO** trois défauts de rendu du globe notés par l'utilisateur (2026-12-22) : quadrillage qui scintille vu de loin, lignes d'altitude fixe en montagne, rochers sans neige — [chantiers/J2-e.md](chantiers/J2-e.md), dernière section
- ✔ **ARB** les arbres et les rochers près du sol, sur le globe : plantes en dessins éclairés, rochers en volume ; 60 images/s au téléphone, scintillement corrigé ; clos le 2026-12-22 — [chantiers/ARB.md](chantiers/ARB.md)

**Où reprendre (2026-12-22)** : **Cairn est en pause** (décision de l'utilisateur). Aucun chantier ouvert ; à la reprise, **GLO**. `web` attend
son intégration dans `main` (avance rapide, par la session sim). Serveur d'essai du globe arrêté ; le relancer depuis `~/Cairn-web` :
`python3 -m http.server 8090 --bind 100.81.241.91 --directory out/j2e/site` (détaché, sous scope), puis `/globe/?banc` ; un changement du
globe se recopie dans `out/j2e/site/`. Mesures : `outils/globe-mesure.mjs` et `outils/globe-copie.mjs`.
