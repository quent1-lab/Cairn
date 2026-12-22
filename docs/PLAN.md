# Cairn — le plan de phases (validé le 2026-11-23)

Écrit par la session sim, **validé par l'utilisateur le 2026-11-23** (ordre, découpage de J0, ordre de la session web ;
seuils de J1 en contre-lecture). Sources : `docs/CADRAGE-COMPILE.md` (le cadrage),
`docs/INVENTAIRE.md` (l'existant, graphe des modèles §6), `docs/domaines/interface/INVENTAIRE-CLIENT.md`,
`docs/domaines/interface/REPONSE-SIM.md` (P11, P12), décisions `docs/CADRAGE.md` §23-§24. La contribution de la
session web (`docs/domaines/interface/PLAN-WEB.md`) est attendue pour J1, la plateforme, le retrait du mode local et
la 3D ; elle est faite (`bf43c3d`, sur `web`) et résumée dans les sections marquées **[web]** ; le détail reste dans
ce fichier-là.

## 1. L'ordre

| Étape | Qui | Entrée | Sortie | Critère |
|---|---|---|---|---|
| Plan de phases (ce fichier) ✔ (2026-11-23) | sim, avec web | cadrage, inventaires | plan validé | validé par l'utilisateur |
| BRIEF modifié ✔ (2026-11-23) | sim | plan validé | `docs/BRIEF.md` avec une section « Ce qui a changé » | relu par l'utilisateur |
| **J0** ✔ (2026-11-24) | sim | plan validé, T0 figé | `Sim::step` découpé, coût par pas | T0 identique au bit près |
| Retrait du mode local ✔ (2026-11-23) | web | plan validé | client qui ne lit plus l'ECS | rendus `preview` et serveur inchangés |
| Maquette de la plateforme (c) ✔ (2026-11-26) | web | plan validé, STYLE.md | maquette validée | validée par l'utilisateur |
| 3D-a (niveau de détail au pixel ×1) ✔ (2026-11-24) | web | maquette E3D | mesure sur le grand écran | seuil E3D : médiane ≥ 55 images/s, pire 5 % < 25 ms |
| Architecture (d) ✔ (2026-11-24) | sim et web | frontières tracées par J0 | décisions écrites (§4) | validées par l'utilisateur |
| **J1** ✔ v1 (2026-11-28), v2a (2026-12-11), v2b (2026-12-12) ; ? v3 ou J1 branchée telle quelle dans J3 (question ouverte, `CADRAGE.md` §58.4) | web | (d) pour les types | bac à sable de la technique | critères écrits avant **[web]** ; C1b manqué, C8a réfuté au centre (`docs/domaines/technique/CHANTIERS.md`) |
| **J2** ▶ (2026-12-11) ; a, b, c ✔ (2026-12-21), d ⏸ (d1 mesurée, d2 ✔ ; coexistence des prédateurs d'abord, §59), e ▶ (2026-12-21, web) | sim (monde), web (vues) | J0, (d) | le globe | §6, `docs/domaines/monde/chantiers/J2.md` |
| **J3** ○ | sim, web (affichage) | J1, J2 | bandes avec bagage | §7 |

J0, le retrait du mode local et la maquette tournent en parallèle. Le retrait du mode local passe **avant** les
étapes de J0 qui déplacent des types : il réduit la liste des types de `sim` que le client lit (INVENTAIRE §6).

## 2. J0 — découper `Sim::step` à comportement constant (session sim) — **fait le 2026-11-24**

Résultat et étapes réellement faites : `docs/domaines/performance/chantiers/J0.md` (les étapes y ont été révisées
après lecture du code : le couplage est `&mut Sim`, pas les types de `sim.rs`).

**But** : des frontières de modèle et un coût par modèle, sans changer un bit du monde. C'est ce qui rend possibles
l'architecture (d), la perception (§15.2) et la migration modèle par modèle.

**Témoin T0** (`docs/domaines/performance/chantiers/T0.md`), figé au début avec le binaire de `main`, sur la Pi :
scène de référence 4 seeds × 2 scènes, 90 jours, capacité 16 384 ; même scène à 1 024 chunks, seed 42 tempérée,
30 jours. **Chaque étape de J0 rejoue T0 et doit le tenir au bit près** ; sinon elle est défaite, pas « expliquée ».

**Étapes**, une chose à la fois, un commit et un passage de T0 chacune :
1. Sortir de `sim.rs` les types et constantes lus par 19 modules (dans un module de types partagés).
2. Casser les cycles `agent` ↔ `demography` ↔ `social` ↔ `sim`, `chronicle` ↔ `divine`, `cult` ↔ `brain`.
3. Un module par modèle du graphe (monde, climat, météo, feu, flore, faune, corps, horloge, cerveau, mémoire,
   société, pression, technique, divinité), chacun avec son pas ; `Sim::step` devient la **liste ordonnée** des pas.
4. Les lectures directes du store (cerveau, faune, feu, météo, société, technique, divinité) passent par des vues
   explicites, **lisant les mêmes valeurs dans le même ordre**.
5. Le coût ventilé par modèle (chronomètre par pas, hors empreinte), mesuré sur la Pi, 4 seeds, 40/160/500 humains.

**Hors de J0** (ils changent le monde ou ne sont pas des frontières) : l'index spatial de `closest_herd` /
`nearest_herd` (M2b : coût humains × troupeaux), sauf s'il tient T0 au bit près (ordre de départage gardé) ; les
paramètres en données (G2) ; le bug D10b ; tout changement de comportement.

**Types lus par le client** : gardés stables pendant J0 ; tout changement de nom ou de chemin se fait avec la session
web, dans le même mouvement.

**Ce qui ferait échouer J0** : un pas dont l'ordre interne dépend d'un autre modèle sans le dire (les empreintes
divergent sans erreur de compilation). Parade : étapes petites, T0 à chaque commit.

## 3. Session web en parallèle de J0 **[web]**

Détail : `PLAN-WEB.md` §2-§4. Ordre : retrait du mode local, maquette, 3D-a.
- **Retrait du mode local** (≈ 1 600 lignes sur 8 478, une demi-session à une session) : le client ne lit plus de
  `sim` que des énumérations, des fonctions pures et des constantes ; seuls `protocol` (`WorldSnapshot::from_sim`) et
  le serveur (`inspect.rs`, `status.rs`, `techs.rs`, la scène) lisent encore les composants : **un composant déplacé
  par J0 ne se corrige plus qu'à ces deux endroits, côté sim**. Ce qui casse : les gestes divins n'ont plus
  d'interface (la divinité vient après tout le reste, accepté) ; plus de monde sans serveur. Prédiction : le WASM
  passe de 2,44 Mo à 1,2-1,8 Mo.
- **La plateforme minimale** : coût par modèle de J0 (barre empilée par commit), verdict de T0 par graine (premier jour
  qui diverge), journal statistique F.4, pages de J1, carte des modèles tirée de `modeles.json`. La file de décisions
  n'est pas dans le minimum. Gardé du site : style, accueil, observateur, documentation, API.
- **La 3D** : 3D-a tout de suite (une demi-session, sur la maquette seulement) ; **le portage dans le client avec
  J2**, pas avant : J2 casse déjà tout ce qui régénère le terrain côté client, porter la 3D sur le plan infini serait
  la faire deux fois. D'ici là, l'isométrique en canvas 2D reste.

## 4. Architecture (d) — sim et web, après J0

Une fois écrite, l'architecture passe au **contradicteur** avant d'aller à l'utilisateur (demande de l'utilisateur,
2026-11-23). Contribution web : `docs/domaines/interface/ARCHI-WEB.md`.

À décider, chacune par écrit, avec l'utilisateur :
1. **Les types de J1** (matériau, geste, croyance, besoin du corps), avant le code de J1 (I.1, question 1).
2. **Le déterminisme entre machines** (I.2) : discipline des flottants, ou instantanés qui font foi et rejeu sur la
   machine qui les a produits. Mesure d'abord : la Pi rejoue-t-elle le monde de la VM au bit près ?
3. **Les instantanés** (G6, SRV-2) : format, cadence, taille (à mesurer), migration des versions (§23.2).
4. **Les paramètres en données** (G2) et **le harnais de scénarios** (G3).
5. **Le niveau de détail et les cadences** (G4, I.2) : la nature éveillée sur les 340 000 km² coûterait ≥ 19 s par pas
   sur la VM (calcul depuis M3). **Préférence de l'utilisateur : une nature bien moins chère, éveillée partout**
   (CADRAGE §26) ; on mesure la viabilité des deux voies (moins chère partout ; agrégée loin des humains, avec le coût
   du réveil d'une maille) avant de trancher.
   **Tranché le 2026-11-24 (CADRAGE §28)** : la voie A mesurée (VOA, `docs/domaines/faune/chantiers/VOA.md`) n'atteint
   pas la cible ; **voie B**.
6. **Le terrain en volumes** (G11) : falaises, surplombs, grottes, en plus de l'altitude.
7. **Le portage de la 3D** : WebGL2 depuis Rust par `web-sys`, ou moteur JavaScript nourri par le WASM
   (`PLAN-WEB.md` §4.1).
8. **Des structures typées pour le journal** et les sorties de J0 et J1 (dans `protocol` ou une petite crate), au lieu
   de JSON non typé (`PLAN-WEB.md` §2.3).

## 5. J1 — le bac à sable de la technique (session web) **[web]**

Détail : `PLAN-WEB.md` §1. Hors monde, une crate neuve qui ne dépend que de `cairn-core`, en natif, servie par la
plateforme ; il crée le maillon qui manque au graphe (l'**essai**, qui peut échouer, retenu comme croyance).
- Une bande de 25 sans démographie ; 5 à 10 matériaux à propriétés physiques sourcées ; 5 gestes qui suivent des lois
  (frapper, frotter, chauffer, mouiller ou sécher, lier) ; les besoins du corps comme seuls juges (couper, percer,
  porter, se chauffer, frapper, se couvrir) ; aucun nom d'objet dans le modèle ; 3 milieux ; 25 ans ; départ nu, puis
  avec le bagage du Paléolithique moyen.
- **Le classeur de l'observateur** (A1 attesté au Paléolithique moyen, A2 plus tard, P plausible périssable, X absurde),
  écrit avant le code avec le sourceur, relu par le contradicteur, **jamais lu par le modèle**.
- **Critères C1-C8**, 8 graines × 3 milieux, aux deux bouts des heures libres : pas rien (C1), pas d'explosion (C2),
  pas une recette (C3), le milieu compte (C4), plausible (C5), aucune absurdité (C6), contre-épreuves des noms (C7) et
  des propriétés (C8). Seuils dans `PLAN-WEB.md` §1.4, **à valider par l'utilisateur**.
- **Relecture de la crate par la session sim** avant toute mesure (déterminisme, code de simulation).
- Entrée à sourcer avant : les heures hors subsistance des chasseurs-cueilleurs (sinon les deux bouts ne veulent rien
  dire).

### 5.1 Débat (2026-11-23, contre-lecture des critères C1-C8)

Contradicteur sur `PLAN-WEB.md` §1. Conclusion : **les seuils absolus ne tiennent pas** (posés, ou hors du régime de
leur référence) et **plusieurs critères ne peuvent pas échouer** ; J1 se juge **contre un modèle nul et par des lois
d'échelle**. La session web révise `PLAN-WEB.md` §1 en conséquence, après le retrait du mode local.
1. C7 et C8 passent avec des recettes écrites sur les propriétés ; « un tranchant, c'est un bord dur et fin » est une
   liste d'usages — **retenu** : C8 devient une **épreuve à l'aveugle** (un matériau inventé, issue prédite par écrit
   avant la run, par la physique) ; on compte **lois écrites / signatures distinctes** (proche de 1 = recettes).
2. Rien ne regarde le choix de l'essai — **retenu** : un **modèle nul** (recherche au hasard, même physique, même nombre
   d'essais), témoin permanent ; tout critère se lit contre lui (part A1, essais avant la première découverte).
3. C3 : deux permutations d'un arbre fixe passent ; un bon modèle peut converger (l'Oldowayen) — **retenu** : diversité
   des ensembles et diversité des ordres mesurées séparément ; la convergence est un résultat possible, pas un échec.
4. Le classeur ne peut pas être figé avant le code sans dessiner les lois — **retenu** : classement **à l'aveugle** de
   signatures anonymisées par la session sim et le sourceur, deux classeurs indépendants, accord mesuré ; la session
   qui code les lois ne classe pas.
5. C6 circulaire (X jugé contre la même physique) — **retenu** : X jugé contre **5 à 10 faits d'archéologie
   expérimentale**, sourcés et écrits avant.
6. Les « deux bouts » sont vides tant que d'autres constantes libres sont fixes (coût d'un essai, bruit
   d'observation, seuil de confiance 0,5, gain minimal) — **retenu** : inventaire des constantes avec leur statut
   (sourcée, physique, libre) ; deux bouts sur chaque libre, au moins C1 en fonction du seuil de confiance.
7. C1 compte des trivialités (tout bord vaut mieux que rien) ; C2 : la saturation peut venir de l'espace fini —
   **retenu** : C1 ne compte que les découvertes au-delà de la matière brute ; C2 devient une **loi d'échelle**
   (10 → 20 matériaux : le nombre de signatures suit-il les combinaisons ou les besoins ?), avec un seuil de différence
   perçue à sourcer.
8. Seuils posés (3, 60, 2, 90 %/50 %, 6 sur 8) ; C5 hors régime (D.5) ; C4 lit le mode de 8 triplets — **retenu** :
   pas de seuil sans référence (règle 7 gardée : même sens sur au moins 4 graines) ; C5 devient une grandeur rapportée
   contre le modèle nul ; C4 devient une contre-épreuve (échanger les matériaux de deux milieux : les chemins suivent-ils
   les matériaux ?).
Ajoutés comme grandeurs rapportées : part et persistance des **croyances fausses** ; **variance entre graines** contre
variance entre milieux ; **transmission** (un savoir se répand-il ou reste-t-il chez son inventeur).
Deuxième tour (2026-11-23, sur `5a4e0c0`) : les points 2, 6 et 7 (C1) sont repris ; 1, 4, 5 et 8 surtout renommés
(la circularité revient par une autre porte) ; 3 abandonné (« ni toujours les mêmes » n'a plus de verdict). Tous
**retenus**, la session web révise `PLAN-WEB.md` §1 :
1. C1b gagné d'avance (le nul sans croyance ne retient rien) — le nul garde croyances, rétention et transmission ; seul
   le choix de l'essai est au hasard ; jugé sur l'aire de la courbe découvertes/essais sur 25 ans.
2. La recette passe dans le lien besoin → loi ; plus aucun verdict sur le risque central — chaque tâche s'évalue par
   toutes les lois qui s'appliquent ; **verdict** : au moins un besoin servi par deux chemins aux lois différentes, sur
   au moins 4 graines.
3. C2 réussit par construction (matériaux presque doublons, seuil de Weber) — référence = rapport mesuré sur le nul ;
   matériaux ajoutés à profils distincts ; S(t) rapportée.
4. C6 redevient circulaire (les lois s'écrivent pour passer les faits) — faits coupés en deux ; une moitié **scellée chez
   la session sim**, ouverte à la mesure seulement.
5. C8 ne vérifie que la fidélité du code — la session sim écrit la prédiction de C8a **depuis la physique réelle, avant
   de relire la crate**.
6. C4 filtre sur l'issue ; le poids des besoins par milieu serait une formule d'usage — Jaccard sur toutes les
   signatures ; « garder la chaleur » sort d'un déficit thermique du corps, pas d'un coefficient.
7. Les feux naturels cachent une constante (aire parcourue par la bande) — aire de bande et feux par biome sourcés
   avant le code.
8. Deux bouts de chaque constante libre sans plan d'expérience — un facteur à la fois autour du centre, bornes écrites
   avant (×0,5 et ×2 pour une libre sans source).
Axes retenus : chaque loi validée en fonction pure contre des mesures expérimentales avant tout banc ; un second nul
« glouton » (par besoin, sans croyances ni transmission) ; balayage continu de chaque propriété pour trouver les portes
cachées (un saut = une recette).

**Avant de commencer J1** : sources (heures libres, fraction de Weber, faits d'archéologie expérimentale, propriétés des
matériaux, budget de force par tâche, aire de bande, feux par biome) ; types à l'étape d'architecture, donc après J0 ;
nul figé ; plan des constantes libres ; machine qui fait foi ; **second classeur à décider** (le sourceur ne peut pas
classer : son rôle exclut l'interprétation), avec un seuil d'accord (κ) et la conduite si l'accord est faible ; seuils
restants validés par l'utilisateur. Pas de troisième tour (règle de deux tours).

## 6. J2 — le globe (session sim ; vues : session web)

- Globe de **305,6 km de rayon** (300 km avant `CADRAGE.md` §57), ≈ 30 % de terres (≈ 350 000 km²), **365 jours** par an, durée du jour selon la
  latitude.
- **Les échelles du générateur en fonction du rayon** : M1b a mesuré des taches de biome de 17 000 à 92 000 km²
  (bandes de latitude longues d'un continent, aucune mosaïque). Critère à sourcer avant : taille des taches de forêt
  et distribution des pentes sur des cartes réelles (I.3).
- Une nature qui tient le coût du globe (choix de l'architecture, 4.5).
- Le climat refait avec la latitude vraie ; **ANO**, **PLU** et **NEI** y entrent.
- Côté web : vues du globe, lumière à la latitude vraie, la 3D.
- **Critères** (à écrire avant J2) : coût d'un pas au monde entier sous un seuil fixé avec le VPS ; taches de biome
  dans l'ordre de grandeur des cartes réelles ; T0 n'a plus cours (monde nouveau), un nouveau témoin se fige.

## 7. J3 — des bandes avec bagage (sim ; affichage : web)

- Départ au Paléolithique moyen (D.3) : bandes avec bagage (vêtements, feu entretenu par certaines, aucune ne sait
  l'allumer), apprentissage visible, perte d'un savoir.
- **Le corps dans une simplicité réaliste** (§23.3) : une horloge simple remplace Skeldon dans le monde ; les couches
  thermiques et Skeldon restent comme références des bacs à sable. La jauge `cold` tombe.
- La technique de J1 branchée sur les besoins du corps ; l'arbre de 8 techniques et `TechId` remplacés.
- **Le réseau de mariages** : monde de développement testé à ≈ 150 et ≈ 500 personnes ; l'extinction par manque de
  partenaires se mesure (I.2).
- Côté web : les nouveaux états (croyances, savoirs-faire, bagage) dans la fiche et `AgentDot` ; version du protocole.
- **Critère** : l'expérience n° 1, le nombre d'événements techniques par jour réel (A.3), mesuré.

## 8. Le sort des chantiers gelés (INVENTAIRE §3)

| Où ils reprennent | Chantiers |
|---|---|
| J0 (coût) puis PERF | PERF, PERF-MAR6d, index spatial des troupeaux |
| Architecture (d) | SRV-2 (instantanés), DEP-a (rodage, demande la persistance) |
| J2 (monde, climat) | ANO, PLU, NEI ; POU-1b se fond dans la flore par types |
| J3 (corps, bandes) | FRD, SOM-3, FHC (tombe avec `cold`), BAN, DEP-b (devient le départ), D13, RAN, MEM-2, MEM-4a, CUR, MAR-3/5/7/8, CHA-3/4 (avec la perception) |
| Remplacés | IDH (par J1) ; la prémisse « humain nu » de FRD (vêtements au départ) |
| Après J3, gardés | MBA, PRE-2, MOR-4b/4c/5c3/6/7, ENE-4/5, VIA, LCH, HAB (conclusions) |
| Bugs, après J0 | D10b, puis D2, D9, D1/D3, D5/D6/D8 à relire sur le code découpé |

Branches à archiver sans fusion (acquis négatifs déjà écrits) : `fb2` (FB-2), `exp/*`, `rep2-*`, `rep3*`,
`pou1-neutre`, `ano-*`, `instr-main`. Rouges connus (`les_curieux…`, `la_chasse_nourrit…`) : gardés rouges et
nommés jusqu'aux chantiers qui les reprennent (CUR, J3).

## 9. Réponses de l'utilisateur (2026-11-23)

1. Ordre du §1 et découpage de J0 : **validés**.
2. Le BRIEF : **modifié tout de suite** (version 2, `brief-v1` pour l'ancienne), contre-lu par le contradicteur
   (`CADRAGE.md` §25).
3. Les branches : **étiquetées `archive/<nom>` et supprimées** ; plus largement, **un ménage de tout le dépôt** pour
   repartir sur une structure viable (§11).
4. Seuils C1-C8 de J1 : **à faire contester par le contradicteur**.
5. Ordre de la session web : **validé** ; le retrait du mode local est en cours.

## 10. Ce que ce plan a pu manquer

- J0 supposait que T0 voit tout ce qui compte ; les tuiles n'y étaient pas hachées : levé par `fdd686f` (colonne
  `terre` du témoin, `J0.md` étape 0).
- Le coût de J2 n'est pas encore borné par le réveil d'une maille dormante, jamais mesuré : c'est peut-être lui qui
  fixe le monde cible.
- Le plan ne dit rien de la divinité ni de la Chronique, renvoyées après tout le reste (H.8) : leurs lectures du
  store devront quand même passer par des vues à J0.

## 11. Le ménage (demande de l'utilisateur, validé le 2026-11-23 ; **fait le 2026-11-23**)

But : repartir sur une structure viable (compilé H.4) avant J0. Un commit par point, aucun changement de comportement.
Fait : branches (1), archives `docs/archives/` (2), `CLAUDE.md` de 34 à 21 Ko (3), registre et ordre de `CODE.md` aux
archives, 87 → 54 Ko (4), neuf bancs retirés (5), `main` vert, un rouge marqué « attend CHA », 18 ignorés motivés
(6), `out/bin` effacé, 1,3 → 1,0 Go (7), mémoire de Claude de 20 à 7 fiches (8). `CADRAGE.md` reste à la racine tant
qu'il porte les dernières décisions (§24-§26).
1. **Branches** : fait — locales, `origin` et la Pi ; non fusionnées sous `archive/<nom>` (29 étiquettes, poussées sur
   `origin`).
2. **Documentation** : `docs/archives/` pour ce qui ne pilote plus (`JOURNAL.md`, `ETAT.md`, `CARTE.md`, `AUDIT.md`,
   `perf-baseline.txt`, puis `CADRAGE.md` une fois ses décisions dans le BRIEF, le compilé et ce plan) ; à la racine
   de `docs/` ne restent que BRIEF, PLAN, CADRAGE-COMPILE, INVENTAIRE, CODE, COMMANDES, CARNET.
3. **`CLAUDE.md`** : un noyau court et hiérarchisé ; le paragraphe « Où reprendre » (plusieurs milliers de mots)
   remplacé par un renvoi à ce plan (puis à la vue de suivi) ; la description du projet alignée sur le BRIEF v2
   (globe, l'apprentissage de Rust n'est plus un but).
4. **`docs/CODE.md`** (87 Ko) : garder la carte du code et le registre ; l'historique des défauts clos part aux
   archives ou dans les domaines.
5. **Bancs** : 26 exemples ; ceux des chantiers clos ou gelés (`ano_*`, `cap_*`, `froid`, `marche`, `soif`…) partent
   (ils restent dans l'historique git) ; restent ceux que J0 et la suite utilisent (`temoin_j0`, `cout`,
   `cout_nature`, `acceptation`, `longue`…), en attendant le harnais (G3).
6. **Tests rouges** : marqués « attend X » avec le code du chantier (H.3), plus aucun rouge muet.
7. **`out/`** (1,3 Go, hors git) : trier ce qui sert un témoin, effacer le reste.
8. **La mémoire de Claude** : ne garder que les renvois et ce qui ne tient dans aucun fichier.
