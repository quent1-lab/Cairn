# Cairn — l'architecture (d) (projet du 2026-11-24, à contredire puis à valider)

Écrit par la session sim après J0 (`docs/PLAN.md` §4), avec la contribution de la session web
(`docs/domaines/interface/ARCHI-WEB.md`, résumée ici, le détail reste là-bas). Exigences : `docs/CADRAGE-COMPILE.md`
partie G. Pour chaque point : la recommandation, pourquoi, ce qui la réfuterait, ce qui reste à mesurer, et la
question qui revient à l'utilisateur s'il y en a une. **Rien n'est décidé tant que l'utilisateur n'a pas validé.**

État : **contredit ; Q1, Q2 et le §2 tranchés par l'utilisateur le 2026-11-24** (`docs/CADRAGE.md` §27 : façade
`libm` ; 1 an par jour avec quelques centaines d'humains ; objet porté à identité). **§2 réalisé** (DET-2, DET-3,
2026-11-24).

---

## 0. Le graphe des crates visé

```
core ──┬── worldgen ──┬── sim ──┬── server ── (protocol, journal)
       │   (terrain,  │         └── harnais ── (journal)
       │    marche,   │
       │    soleil)   ├── client (WASM) ── protocol
       ├── matiere ───┴── (J1 : bac à sable de la technique) ── journal
       ├── protocol
       └── journal
```
- **`matiere`** (nouvelle) : le vocabulaire de la technique, partagé par J1 et, à J3, par le monde (§1).
- **`journal`** (nouvelle, proposée par la session web) : les enregistrements du suivi (§8).
- **`harnais`** (nouvelle) : les scénarios et leurs propriétés (§4).
- **`worldgen`** reçoit les fonctions pures que le client rejoue (marche d'une heure, hauteur du soleil, biomasse de
  base) : le client ne dépend plus de `sim` (ARCHI-WEB §3, accepté côté sim, à faire sous T0).
- `protocol` ne réutilise plus les types de `sim` : ses énumérations deviennent les siennes, avec une conversion
  `From` dans le serveur (une variante ajoutée côté sim casse la compilation au lieu de changer le fil sans bruit).

**Le pas d'un modèle** (exigence G.1) : J0 a nommé 14 pas et posé deux vues (`vue::Terrain`, `vue::Geste`) ; cinq
modèles (feu, météo, technique, divinité, physiologie) lisent encore le monde par `&mut Sim`. Règle retenue : **un
modèle ne passe à des emprunts explicites (ce qu'il lit, ce qu'il écrit) que quand on le touche** (J2 pour le
monde et le climat, J3 pour la technique), sous T0. Pas de grand passage d'un coup : il ne change rien de visible et
coûte une semaine de vérifications.

---

## 1. Les types de J1 (avant le code de J1)

Besoin détaillé par la session web : `PLAN-WEB.md` §1.5. Ce qui est **commun** au bac à sable et au monde va dans
`matiere` ; ce qui est propre à la boucle de J1 (bande, essais, journal des runs) reste dans la crate de J1.

| Type | Contenu | Où |
|---|---|---|
| `Materiau` | identifiant opaque + **table ouverte** de propriétés physiques (identifiant, unité, fourchette), avec une variation par gisement : dureté, ténacité, isotropie de la cassure, résistance en traction, plasticité, masse volumique, rigidité, eau contenue, combustibilité, température de transformation, valeur nutritive, toxicité | `matiere` ; valeurs en données (§4) |
| `Objet` | un ou plusieurs matériaux, une forme naïve (arête : angle et longueur ; pointe ; creux ; longueur ; masse), un état (humide, sec, chauffé, durci), une usure | `matiere` |
| `Geste` | des **primitives physiques** (choc, pression, frottement, rotation, apport de chaleur, immersion, liaison) : une **fonction** (objets, maîtrise, hasard) → objets, qui suit une loi des propriétés ; « frapper », « lier » ne sont que des noms d'affichage de combinaisons | `matiere` (la loi) |
| `Besoin` | couper, percer, porter, se chauffer, frapper, se couvrir : la performance d'un objet se mesure par **sa conséquence pour le corps** (kcal récupérées par heure, chaleur perdue, charge portée), jamais par une note posée sur l'objet (règle 10) | `matiere` (la mesure) |
| `Abri` (réservé, J3) | un **lieu à propriétés** (protection de la pluie, du vent, du froid, des prédateurs ; capacité ; durée) que partagent l'abri naturel (grotte, §6) et l'abri construit (I.2) | `matiere` |
| `Croyance` | sujet (une **signature de propriétés**, jamais un nom), affirmation, confiance, origine | `matiere` |
| `Essai`, `Transmission` | qui, quel geste, sur quoi, résultat observé (bruité) ; voir faire, être montré, entendre | crate de J1 ; vont dans `matiere` à J3 si le monde les reprend tels quels |

Choix qui comptent :
1. **Aucun nom dans le modèle** : un matériau est un identifiant et des propriétés ; le nom n'existe que pour
   l'affichage (contre-épreuve C7 : renommer ne change aucun bit).
2. **Un objet porté a une identité** (cet outil-là s'use, se perd, se donne, se transmet) ; la matière brute est un
   stock par maille (B.5). Quelques objets par humain : le coût est négligeable devant la marche.
3. **Les lois des gestes et les mesures des besoins sont des fonctions pures de `matiere`** : J1 et le monde
   appliquent la même physique ; J1 la valide seul, en quelques secondes (harnais, §4).
4. Le vocabulaire du vivant partagé par plusieurs modules (`AgentId`, `Position`, `Sex`, `ClanId` : J0 étape 3) reste
   dans `sim` jusqu'à J3 ; il ne descend dans `core` que si `matiere` ou J1 en a besoin.

**Contre-épreuve à ajouter aux critères de J1** (avec la session web) : retirer les noms des gestes ne change aucun
bit ; une technique attestée apparaît encore quand les gestes ne sont que des primitives.
**Ce qui réfuterait** : J1 a besoin de types que le monde ne pourra pas reprendre (une bande sans positions, des
essais sans durée) : alors `matiere` ne garde que les matériaux et les lois, et les objets naissent à J3.
**Question à l'utilisateur** : (Q1) un objet porté a-t-il une identité (recommandé), ou n'est-il qu'une sorte
d'objet comptée dans un inventaire ?

---

## 2. Le déterminisme entre machines

### Mesuré (`docs/domaines/serveur/chantiers/DET.md`, 2026-11-24)
- **La VM ne rejoue pas le monde de la Pi** : T0 sur 2 seeds × 2 scènes, les humains divergent entre le jour 2 et le
  jour 24 ; la faune et la terre restent identiques 90 jours (l'écart n'a pas encore franchi de seuil qui change un
  geste).
- **Première cause** : `hypot` rend une unité de différence au dernier chiffre (distance d'une bande à son camp).
  Toutes les fonctions transcendantes `f64` de la glibc (`hypot`, `sin`, `cos`, `tan`, `exp`, `ln`, `powf`, `atan2`,
  `asin`, `acos`) diffèrent entre les deux machines ; `sqrt` et `powi` non.
- **La crate `libm`** (Rust pur, celle de la bibliothèque standard pour WASM) rend les mêmes bits sur les deux
  machines pour les 10 fonctions. Plus lente pour `exp`, `ln`, `powf` (×1,1 à ×3,8 par appel), égale ou plus rapide
  pour les autres.

### Réalisé (DET-2 et DET-3, 2026-11-24)
La façade `cairn_core::Portable` (`crates/core/src/math.rs`) et la garde clippy sont en service depuis `a8e4b8d` ; le
monde se rejoue au bit près entre la VM et la Pi. Résultats : `docs/domaines/serveur/RESULTATS.md` ; une nouvelle crate
de la simulation copie `clippy.toml` et `[lints.clippy]`.

### Recommandation : la discipline des flottants, et des instantanés qui font foi quand même
- **Une façade `cairn_core::math`** (`hypot`, `sin`, `cos`, `exp`, `ln`, `powf`, `atan2`…, en `f64` **et en `f32`**)
  qui appelle la crate `libm`, **à une version épinglée** (`=0.2.x` : une montée peut changer des bits) ; **les
  méthodes transcendantes de `f64` et de `f32` sont interdites** dans `core`, `worldgen`, `sim` et `matiere` par la
  règle `disallowed_methods` de clippy (un oubli casse la vérification, il ne passe pas en silence). Les `f32` aussi :
  `tan`, `atan2`, `asin`, `acos` en `f32` diffèrent entre les deux glibc (mesuré, DET) ; la crate `libm` en `f32`
  rend les mêmes bits. Dépendance justifiée
  (règle 2) : écrire ces dix fonctions juste et vérifiées dépasse de loin les 50 lignes.
- **Ce que ça change** : tous les bits du monde (nouveau témoin T0, figé après le changement, sur la Pi). Le monde
  suit une autre trajectoire ; **que ses distributions ne bougent pas est une prédiction, pas un fait** : `acceptation`
  sur 4 seeds avant et après, distributions comparées. Le coût se mesure là où `exp` et `powf` pèsent : T0 **et** la
  scène M3 à 1 000 km² (la faune), sur la Pi. Un changement à lui seul, sous la règle 4.
- **Ce que ça donne** : un monde produit sur la VM, la Pi ou un VPS se rejoue partout ; la Pi peut vérifier ce que la VM
  a produit ; le client WASM rejoue avec la même bibliothèque (à vérifier) ; le serveur public n'est pas lié à une
  machine.
- **Les instantanés font foi quand même** (§3) : la migration (E.2) et les mondes « et si » (E.4) les demandent, et
  une montée de Rust ou de LLVM peut encore changer un bit (constantes précalculées). Chaque instantané porte la
  version du compilateur et celle de `libm` ; T0 **et un témoin de la nature seule** (M3 réduit : la faune n'a
  divergé dans aucun run de DET, T0 la voit mal) se rejouent sur les deux machines à chaque montée.
- **Ce qui la réfuterait** : T0 rejoué sur la VM et la Pi après la façade **diverge encore** (une autre cause :
  contraction en FMA, constantes repliées autrement selon la cible) et on ne la trouve pas ; ou le pas coûte **plus de
  5 %** de plus sur T0 ou sur M3 ; ou les distributions d'`acceptation` bougent dans le même sens sur 4 seeds (alors
  un seuil du modèle tient à un bit, défaut à lire avant tout). Si la façade échoue, on garde la glibc et le rejeu sur
  la machine qui a produit. Repli si une montée de `libm` casse le rejeu : des fonctions correctement arrondies
  (même résultat quelle que soit l'implémentation), coût à mesurer.
- **L'autre voie**, rejeter : garder la glibc et ne rejouer que sur la machine productrice. Elle lie chaque monde à une
  machine et à une version de glibc (une mise à jour d'Ubuntu suffit à casser le rejeu), et la Pi ne peut plus
  vérifier les mondes de la VM.

---

## 3. Les instantanés

- **Contenu** : en-tête (version du format, commit, version de Rust et de `libm`, empreinte des paramètres, seed,
  pas, machine) ; les composants de
  l'ECS ; **la terre mutable** des chunks (le terrain pur se régénère de la seed, comme aujourd'hui) ; **l'état du
  store** : chunks résidents, ordre LRU, instantanés d'éviction (D7 : l'ordre d'éviction change le monde, un
  instantané qui l'oublie ne rejoue pas) ; l'état du hasard s'il en a un hors de la seed.
- **Format** : `postcard` (déjà dans le projet pour le fil), compressé si la mesure le demande.
- **Le test qui fait foi** (deux compteurs, règle 5) : un monde arrêté au jour N, sauvé, rechargé, rejoue les
  empreintes de T0 du jour N+1 au jour 90 **au bit près** que le monde non interrompu ; **à trois jours au moins**
  choisis pour l'état en vol : un jour d'éviction (petite capacité), un feu en cours, une gestation. Risque nommé : l'ECS (`hecs`)
  restauré doit itérer ses entités dans le même ordre ; sinon tout diverge au premier pas.
- **Cadence et rétention** : un instantané par jour simulé, aminci avec l'âge (un par jour sur un mois, un par mois
  sur un an, un par an ensuite). La taille décide jusqu'où on remonte : **à mesurer par maille chargée et par être**
  sur T0, puis rapportée au globe (T0 ne couvre que ≈ 120 km²).
- **Migration** (E.2) : un numéro de version et une chaîne de fonctions vN → vN+1, chacune avec son test (l'instantané
  migré reprend, ses invariants tiennent).
- **Les mondes « et si » d'avant une migration** (E.4) : changer une chose dans un instantané ancien demande le
  binaire de son époque. On garde **un binaire par version publique** (quelques Mo) ; sinon, « et si » ne remonte pas
  au-delà de la dernière migration.

**Ce qui réfuterait** : un instantané de plus de quelques dizaines de Mo à la scène de référence (alors l'état par
maille passe à une résolution plus grossière loin des humains, exigence G.7) ; ou un rejeu après rechargement qui
diverge sans qu'on trouve l'état oublié.

---

## 4. Les paramètres en données, le harnais de scénarios

### Paramètres (G.2)
- **Aujourd'hui** : 478 constantes numériques dans `sim` et `worldgen`.
- **Recommandé** : un fichier RON par modèle (`params/<modele>.ron` ; RON est déjà dans le projet pour `techs.ron`),
  chaque valeur avec unité, fourchette et source ; chargé au démarrage dans une structure typée par modèle. **Une
  variante est un fichier qui ne contient que les valeurs changées.** L'empreinte des paramètres va dans l'en-tête des
  instantanés et dans chaque enregistrement du journal.
- **Chaque constante a une nature, écrite avant de passer en données** (règle 10) : **physique ou physiologique**
  (une entrée sourcée, qui va dans le fichier avec sa fourchette) ou **comportementale** (un taux, une densité, une
  portée qui devrait naître de l'usage : elle est marquée comme dette, et une variante qui la règle pour atteindre un
  critère est refusée). Sans ce tri, une variante en un fichier rendrait le calibrage trivial.
- **Migration progressive** : un modèle sort ses constantes quand on le touche, sous T0. Piège à surveiller : une
  constante devenue variable peut changer un bit (le compilateur précalcule `powf`, `exp` d'une constante avec sa
  propre bibliothèque, différente de celle de la machine à l'exécution). T0 le verra.
- **Ce qui réfuterait** : un coût mesurable du passage des constantes aux champs (> 2 % du pas sur T0).

### Harnais (G.3)
- **Un cas** = un contexte (une scène construite par du code) × des variantes (fichiers de paramètres) × des seeds,
  avec des **propriétés écrites avant** (sur des distributions : médiane, quantiles, sens sur au moins 4 seeds), jamais
  une suite d'actions. Il écrit ses résultats dans le journal (§8).
- Les bancs (`examples/` de `sim`) deviennent des cas, au fil des chantiers ; pas de réécriture d'un coup.
- **Un modèle se valide seul en quelques secondes** : cela demande qu'il se pas sans le reste du monde, d'où la règle
  du §0 (emprunts explicites quand on touche un modèle).

---

## 5. Le niveau de détail et les cadences (la nature loin des humains)

### Ce qui est mesuré (M3, `docs/domaines/performance/chantiers/COUT.md`)
La nature éveillée sans humains coûte **27 à 63 µs par km²-heure sur la VM** (22,7 à 26,3 sur la Pi à 10 000 km²) ;
tout ce coût est la **faune** (les troupeaux : 3 à 7 µs par troupeau-heure, sur-linéaire avec l'aire, par les
recherches de voisins). La flore partout et le coût du réveil d'une maille ne sont pas mesurés. Les ≈ 340 000 km² du
globe éveillés coûteraient **19 s par pas sur la VM**.

### Ce que la décision demande d'abord : la vitesse visée
Un pas simule une heure. Le coût permis à la nature dépend de la vitesse à laquelle le monde public doit tourner :
| vitesse visée (VPS ≈ VM) | budget d'un pas | nature au plus (un tiers du pas) | facteur à gagner sur la faune |
|---|---|---|---|
| 1 an par jour réel | 9,9 s | 3,3 s → 9,7 µs/km²-h | ×3 à ×7 |
| 10 ans par jour réel | 0,99 s | 0,33 s → 0,97 µs/km²-h | ×30 à ×65 |
| 100 ans par jour réel | 0,099 s | 33 ms → 0,1 µs/km²-h | ×300 à ×650 |

Lecture prudente du tableau : le coût croît plus vite que l'aire (M3), donc pour le globe c'est **au moins le haut**
de chaque fourchette ; la densité de M3 est posée par le banc (sur le globe elle naîtra du modèle, par biome) ; les
µs VM sont ceux de la Pi × 2,4, convertis. Et **les humains pèsent autant** : 500 humains coûtent déjà 0,23 à 0,94 s
par pas sur la Pi (M2b, J0), 0,5 à 2,2 s sur la VM — plus que tout le budget de 10 ans par jour.

**Question à l'utilisateur** : (Q2) quel couple **(vitesse du monde public, nombre d'humains)** viser quand rien ne
se passe à l'écran ? Par exemple 1 an par jour réel avec quelques centaines d'humains, ou 10 ans par jour avec
quelques dizaines. Quelle que soit la réponse, **les bonds dans le temps et les siècles demandent des modèles
agrégés** (I.2) pour les humains comme pour la nature : la voie A ne dispense pas d'en construire un jour.

### Les deux voies, à mesurer avant de trancher (préférence de l'utilisateur : la première, CADRAGE §26)
- **A. La même nature partout, moins chère** : les leviers connus sont un index spatial des troupeaux (supprime la
  sur-linéarité, ×2) et une **cadence propre à la faune** (un troupeau au repos, sans prédateur ni humain proche, ne
  pas qu'une heure sur six, et se réveille sur un événement : exigence « temps à plusieurs cadences », I.2). Gain
  attendu ×10 à ×20 : **déduit, à mesurer** ; il suffirait pour 1 an par jour, pas pour 10. **La cadence change le
  modèle, pas seulement le coût** (taux de rencontre proie-prédateur) et le réveil sur un événement demande une
  recherche de voisins (ce qui rend le coût sur-linéaire) : la mesure porte sur le coût **et** les effectifs, 4 seeds,
  avec et sans meutes, ce levier seul.
- **B. Agrégée loin des humains** : une densité par maille et par espèce, qui évolue par jour avec ses ressources et
  ses prédateurs (coût de l'ordre de la microseconde par maille-jour, ≈ 0,01 µs par km²-heure) ; elle s'individualise
  quand un humain approche (troupeaux tirés de la densité, déterministes) et se ré-agrège quand il part. Coûts à
  mesurer : le réveil d'une maille, et l'écart entre la nature agrégée et la nature individuelle sur la même surface
  (la règle G.4 : on ne garde l'individuel que là où l'agrégé fausserait une décision humaine).
- **Recommandé** : mesurer d'abord **A** sur la scène M3 (le levier cadence seul, puis l'index), parce qu'elle est
  préférée et plus courte ; si elle n'atteint pas le budget de la vitesse choisie en Q2, construire B. Les deux
  mesures sont des chantiers de la session sim (domaine `faune`), avant J2.

---

## 6. Le terrain en volumes (G.11)

- **Recommandé** : l'altitude reste la donnée principale ; s'y ajoute une **couche de volumes clairsemée par chunk**
  (cavités, surplombs, falaises franches : la liste des cellules creuses ou des arêtes verticales), produite par
  `worldgen` **en fonction de la seed seulement**. Le client la régénère comme le reste du terrain (rien sur le fil) ;
  la simulation la perçoit comme des lieux à propriétés (une grotte abrite de la pluie et du vent : I.2, abris).
- Les modifications humaines (creuser, empiler) vivront dans le store comme le reste de la terre mutable.
- Le détail (résolution, génération) se tranche **avec le générateur du globe (J2)**, pas ici.
- **Ce qui réfuterait** : une forme de terrain voulue que la couche clairsemée ne peut pas porter (une arche, un
  réseau de galeries étendu) sans devenir un champ 3D dense.

---

## 7. Le portage de la 3D (session web)

Recommandation de la session web (ARCHI-WEB §1) : **B, le moteur JavaScript de la maquette nourri par le WASM**, la
préparation (blocs, niveaux de détail, instances, figures, rejeu de la loupe) restant en Rust, l'agencement des
tampons écrit une fois et vérifié par un test. Raisons : les cadences mesurées appartiennent à ce code-là ; une
retouche ne demande pas de build WASM sur une machine partagée à 2 vCPU. Réfutée si la frontière coûte plus de 1 ms
par image sur le téléphone, ou si le JavaScript se met à dupliquer de la logique du Rust (au-delà de ≈ 1 500 lignes).
**Avis de la session sim** : d'accord ; rien de la simulation n'en dépend.

---

## 8. Le journal typé et les sorties de J0 et J1

Recommandation de la session web (ARCHI-WEB §2) : une crate **`journal`** hors du protocole (le journal est un format
de fichier, écrit aussi par J1 qui ne dépend pas de `sim`) : événement, coût par modèle, verdict de T0, run de J1,
point d'une série ; JSON Lines en ajout seul ; événements suivis par git, séries et détails hors de git.
**Ajouts de la session sim** :
- **le champ `machine` est obligatoire** dans chaque enregistrement (§2 : un verdict n'a de sens que rapporté à la
  machine qui l'a produit) ;
- **un fichier par machine** (VM, Pi), fusionnés à la lecture : pas deux écrivains sur un même fichier ;
- l'empreinte des paramètres (§4) dans chaque run ;
- la **feuille de route structurée** que demande `/api/suivi/feuille` (un fichier de jalons : état, critère, commit)
  est tenue par la session sim, tirée de `PLAN.md`.

---

## 9. Ce que ce projet a pu manquer

- **Le client WASM est une troisième machine** : il régénère le terrain et rejoue la marche avec la bibliothèque
  mathématique de Rust pour WASM, différente des deux glibc. La loupe tient au bit près aujourd'hui (P10) parce que la
  marche n'utilise que `sqrt` et un test de signe sur l'altitude ; tout ce que le client rejouera de plus (la 3D, le
  décor) hérite de la décision du §2. Le terrain que le client régénère passe déjà par une fonction transcendante
  (`worldgen/src/wind.rs:62`, `sin` de l'enveloppe du vent) : il peut différer au bit près de celui du serveur (non
  mesuré) ; la façade le règle. **Vérification retenue** (proposée par la session web, après la façade) : l'empreinte
  du terrain d'une seed et d'une marche, calculée en WASM sous node, comparée au natif.
- **Le WASM est une machine 32 bits** : tout `usize` qui entre dans un hachage ou un tirage change de largeur. Si la
  marche, J1 ou le laboratoire (F.2) tournent dans le navigateur, un test qui hache une marche et un run de J1 se
  passe en WASM (node ou wasmtime) et se compare au natif, avant de s'y fier.
- **Le climat couplé aux humains et aux animaux** (G.9) : rien à construire maintenant ; ce qui le rend possible est
  que le climat lise ses entrées par maille (flux de chaleur, fumées, broutage), comme le milieu (I.2), et pas les
  êtres un par un.
- **La perception** (G.1) n'a pas d'interface ici : les emprunts explicites du §0 en sont la couture, et le coût
  humains × troupeaux (M2b) sera son premier canal à mesurer.
- **Les humains en masse** (G.8) ne sont pas traités : la question la plus difficile, pas à résoudre maintenant ; la
  voie B du §5 (agréger puis individualiser) en serait un premier essai sur la faune.
- **Le multijoueur** (G.10) n'est empêché par rien ici, à condition que les gestes des joueurs entrent dans le monde
  comme des événements datés au pas, dans un ordre fixé, et soient gardés avec les instantanés.
- **Le coût de la perception** (I.4) n'est pas mesuré ; il pèsera sur le budget du §5 dès que les humains percevront
  au lieu de lire le monde.

## Débat (2026-11-24, contre-lecture, premier tour)
1. La façade laisse les `f32` sans garde. — **Retenu, mesuré** : `tan`, `atan2`, `asin`, `acos` en `f32` diffèrent
   entre les deux glibc, la crate `libm` en `f32` non (DET) ; la façade et la règle clippy couvrent les `f32` (§2).
2. « Le comportement, non » est déduit ; le coût pèsera sur la faune, pas sur T0. — **Retenu** : `acceptation` 4 seeds
   avant et après, coût sur T0 et M3 à 1 000 km² ; version de `libm` épinglée (§2). La prédiction 2 de DET supposait
   un `worldgen` plein de fonctions transcendantes : faux, il n'en a qu'une (`wind.rs`) ; `core` en a deux dans le
   tirage gaussien (`rng.rs`) — corrigé dans DET.
3. Q2 isole la nature ; le tableau minore le facteur. — **Retenu** : Q2 devient un couple (vitesse, humains) ; le haut
   des fourchettes vaut pour le globe ; les bonds dans le temps demandent des modèles agrégés quoi qu'il arrive (§5).
4. La cadence de la faune change le modèle. — **Retenu** : la mesure de la voie A porte sur les effectifs aussi (§5).
5. Listes fermées dans les types de J1 ; la performance d'un besoin fixerait la valeur d'un objet. — **Retenu** :
   propriétés en table ouverte, gestes en primitives physiques, performance par la conséquence pour le corps,
   contre-épreuve des gestes sans nom (§1). À reprendre avec la session web avant le code de J1.
6. Instantanés incohérents et sous-testés. — **Retenu** : versions de Rust et `libm` dans l'en-tête, trois jours de
   rechargement, taille par maille, un binaire par version publique (§3).
7. G.9, la perception (G.1) et les abris non couverts. — **Retenu** : `Abri` réservé au §1 ; G.9 et la perception
   nommés au §9 (rien à construire maintenant).
8. Le WASM est 32 bits. — **Retenu** au §9, comme vérification avant de faire tourner du modèle dans le navigateur.
- Axes : nature de chaque constante avant de la passer en données — **retenu** (§4) ; témoin de la nature seule —
  **retenu** (§2) ; fonctions correctement arrondies — **gardé en repli** (§2), pas avant qu'une montée de `libm`
  casse le rejeu.

Pas de second tour : aucun point ne renverse une recommandation ; tous en précisent la mesure.
