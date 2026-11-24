# DET — le déterminisme entre machines (mesure préalable à l'architecture (d), ouverte le 2026-11-24)

**Question** (`docs/PLAN.md` §4.2, cadrage I.2 et I.4) : la VM (x86_64) rejoue-t-elle au bit près le monde de la Pi
(aarch64) ? La réponse choisit entre deux voies : discipline des flottants (le monde se rejoue partout), ou
instantanés qui font foi, rejoués sur la machine qui les a produits.
**Type** : vérification (pas un chantier au sens de la règle 11) ; elle alimente la décision 2 de l'architecture.

## Ce que le code fait (lu le 2026-11-24, `a0bac92`)
- `core`, `worldgen`, `sim` appellent la bibliothèque mathématique de la plateforme (libm de glibc) en ≈ 300 endroits :
  `powi` 98, `hypot` 57, `cos` 43, `sin` 36, `exp` 30, `powf` 28, `ln` 6, `atan2` 3, `tan` 2, `asin` 1, `acos` 1.
  `powi` passe par le compilateur (multiplications), les autres par glibc.
- Les opérations de base (+ − × ÷ √) sont exactes au sens IEEE 754 sur les deux machines ; Rust ne contracte pas
  `a*b+c` en FMA de lui-même. L'écart possible vient donc de la libm : glibc 2.39 (Ubuntu, x86_64, variantes FMA
  choisies à l'exécution selon le processeur) contre glibc 2.41 (Debian, aarch64). Ses fonctions ne sont pas
  garanties correctement arrondies : deux implémentations peuvent différer d'une unité au dernier chiffre.

## Mesure
Le témoin T0 (`docs/domaines/performance/chantiers/T0.md`) rejoué sur la VM, binaire de `a0bac92` (même code de
simulation que `cbe1db8`, vérifié sur la Pi), comparé aux empreintes de la Pi (`out/j0/t0/ref_*.csv`, copiées).
Régime : scène de référence, départ j135, 90 jours, capacité 16 384 ; seeds 42 et 7 × tempéré, froid (4 runs, un à la
fois sur la VM ; les 4 autres seeds si les 4 premières sont identiques).

## Prédictions (écrites avant)
1. **Au moins un des 4 runs diverge avant le jour 90** : ≈ 270 appels à une libm différente, des millions d'appels
   par jour simulé, un système chaotique ; une seule unité au dernier chiffre qui franchit un seuil suffit.
2. Si un run diverge, **il diverge tôt** (jour 1 à 10) : le terrain (`worldgen`, plein de `sin`, `cos`, `exp`, `powf`)
   est lu dès le premier pas, et la faune tire des `exp` et des `hypot` à chaque pas.
- **Ce qui réfuterait (1)** : 4 runs sur 4 identiques sur 90 jours. Alors les deux libm rendent les mêmes valeurs sur
  ce que le monde leur demande, au moins dans ce régime.
- **Seuil de décision** (pour la décision 2 de l'architecture) :
  - **8 runs sur 8 identiques** : le rejeu entre machines tient aujourd'hui ; l'architecture peut retenir « le monde
    se rejoue partout », gardé par T0 rejoué sur chaque machine à chaque montée de glibc ou de Rust ;
  - **une divergence** : on situe la première (terrain seul, ou simulation) ; l'architecture choisit alors entre une
    libm portable embarquée (les fonctions utilisées, en Rust pur, mêmes résultats partout) et les instantanés qui
    font foi. Le coût de la première se mesure avant de choisir.

## Mesuré (VM, 2026-11-24, 8 h 15-8 h 40, heure de Paris ; binaire `temoin_j0` de `a0bac92` ; sorties `out/det/`)
| run | humains | société | faune | terre | effectifs, chunks |
|---|---|---|---|---|---|
| 42 tempéré | jour 9 | jour 4 | = | = | = |
| 42 froid | jour 2 | jour 3 | = | = | = |
| 7 tempéré | jour 24 | = | = | = | = |
| 7 froid | jour 9 | jour 53 | = | = | = |
(« = » : identique à la Pi sur les 90 jours.)

1. **Tenue** : 4 runs sur 4 divergent avant le jour 90. Seuil atteint (une divergence) : les seeds 1337 et 2024 n'ont
   pas été lancées.
2. **Tenue en partie** : trois runs divergent entre le jour 2 et le jour 9, le quatrième au jour 24.
3. **Non prédit** : la faune, la terre, les effectifs et les chunks restent **identiques sur 90 jours dans les 4
   runs**. L'écart reste confiné aux humains et aux clans : de petites différences (une distance au dernier chiffre)
   qui n'ont pas encore franchi de seuil qui change un geste sur la terre ou une chasse. Ce qui concorde avec
   `cap_nature` (faune seule) identique entre les deux machines (`docs/COMMANDES.md`).

### Où : la première valeur qui diffère (`TEMOIN_DUMP=4`, `2e8f819`, 42 tempéré, VM et Pi)
Tous les humains identiques au jour 4 ; une seule valeur diffère dans les clans : la distance de la bande en chemin à
son lieu choisi (`CampLedger::heading`, posée par `camp::lift` ou `settle_on_the_way`),
**2584,4821706097614 (VM) contre 2584,482170609762 (Pi)** : une unité au dernier chiffre, calculée par `hypot`.

### Les fonctions mathématiques, une à une (programme isolé, 2 millions d'entrées pseudo-aléatoires, `rustc -O`)
- **glibc, VM contre Pi** : `hypot`, `sin`, `cos`, `tan`, `exp`, `ln`, `powf`, `atan2`, `asin`, `acos` en `f64`
  **diffèrent toutes** ; `sqrt`, `powi` et les fonctions `f32` testées (`exp`, `powf`, `sin`) sont identiques.
- **La crate `libm`** (0.2, Rust pur, portage de musl ; celle qu'utilise la bibliothèque standard de Rust pour
  WASM) : **les 10 fonctions identiques entre VM et Pi**. Elle diffère de la glibc sur 1 à 18 % des entrées.
- Coût par appel, `libm` contre glibc (ns) : VM — `hypot` 26/37, `sin` 53/65, `exp` 51/45, `ln` 30/20, `powf` 142/54,
  `atan2` 75/117 ; Pi — `hypot` 14/14, `sin` 29/27, `exp` 21/8, `ln` 18/10, `powf` 87/23, `atan2` 41/37. Plus lente
  pour `exp`, `ln`, `powf` (×1,1 à ×3,8), égale ou plus rapide pour les autres.

## Conclusion (pour la décision 2 de l'architecture)
Le monde ne se rejoue pas entre machines aujourd'hui. La première cause trouvée est la libm de la plateforme, dont
toutes les fonctions transcendantes `f64` diffèrent entre les deux machines ; qu'il n'y en ait pas d'autre reste à
montrer (T0 rejoué sur les deux machines après le changement). Une libm portable (la crate `libm`) rend le même résultat sur les deux machines : la discipline des flottants est
**possible**, au prix d'un changement de tous les bits du monde (nouveau témoin T0) et d'un coût à mesurer sur le pas
(`exp` et `powf` plus lents).

**Ce que j'ai pu manquer** : l'identité de la crate `libm` entre machines est montrée sur un programme isolé, pas sur
le monde ; le compilateur peut contracter ou précalculer autrement selon la cible (constantes repliées par LLVM). Seul
T0 rejoué sur les deux machines après le changement le prouvera. Le client WASM n'est pas mesuré.
La prédiction 2 supposait le terrain plein de fonctions transcendantes : faux (relevé du contradicteur) ; `worldgen` n'en
a qu'une (`wind.rs`), `core` deux dans le tirage gaussien (`rng.rs`). C'est sans doute pourquoi la terre ne diverge pas.

### Les fonctions `f32` (après la contre-lecture, même programme isolé)
glibc VM contre Pi : `tan`, `atan2`, `asin`, `acos` **diffèrent** ; `hypot`, `sin`, `cos`, `exp`, `ln`, `powf`
identiques. Crate `libm` (`tanf`, `atan2f`…) : les 10 identiques. La façade doit donc couvrir les `f32` aussi.

---

# DET-2 — la façade `libm` (chantier, ouvert le 2026-11-24)

**Décision** (`docs/CADRAGE.md` §27.1, `docs/ARCHITECTURE.md` §2) : les fonctions transcendantes de `core`, `worldgen`
et `sim` passent par la crate `libm`, version épinglée, en `f64` et en `f32` ; les méthodes de la plateforme sont
interdites par clippy. Conditions : coût sur T0 et M3 ≤ +5 % ; distributions d'`acceptation` qui ne bougent pas dans
le même sens sur 4 seeds ; sinon retour à la glibc.
**Type** : changement de conception difficile à défaire (tous les bits du monde changent) ; un changement à lui seul.

## Ce que le code fait (lu le 2026-11-24, `3741197`)
- Appels à remplacer : `core` 1 (`rng.rs`, tirage gaussien : `ln`, `cos`), `worldgen` 1 (`wind.rs`, `sin`), `sim`
  169 dans `src/` et 61 dans les bancs (`examples/`, dont la pose des scènes) : `hypot`, `sin`, `cos`, `tan`, `exp`,
  `ln`, `powf`, `atan2`, `asin`, `acos`, `sin_cos`. Restent hors façade : `sqrt` (exacte IEEE 754 partout) et `powi`
  (le compilateur, pas la libm ; identique entre les deux glibc, DET).
- Le client (28 appels) et le serveur (1) affichent : territoire de la session web, hors de ce chantier ; le terrain
  que le client régénère passe par `worldgen`, donc par la façade.
- Forme retenue : un trait `cairn_core::math::Portable` implémenté pour `f64` et `f32`, méthodes suffixées `_p`
  (`x.exp_p()`, `dx.hypot_p(dy)`). Une méthode d'un trait ne peut pas porter le nom d'une méthode propre de `f64` (la
  méthode propre gagne) ; le renommage `.exp(` → `.exp_p(` ne touche ni l'ordre ni la priorité des opérations, là où
  des fonctions libres (`exp(x)`) obligeraient à réécrire 230 expressions à la main.
- Crate `libm` : `=0.2.16` (en cache local).

## Prédictions (écrites avant)
1. **Rejeu entre machines** : T0 (8 runs de référence et `c1024`) rejoué au commit de la façade sur la VM et sur la Pi :
   **9 runs sur 9 identiques ligne à ligne sur 90 jours** (30 pour `c1024`).
2. **Le monde change** : le nouveau T0 diffère de l'ancien sur la Pi dans les 9 runs ; les humains divergent avant le
   jour 30 (en DET, entre les jours 2 et 24 pour un écart d'une unité au dernier chiffre ; la crate `libm` diffère de la
   glibc sur 1 à 18 % des entrées). La faune et la terre peuvent rester identiques un temps, comme en DET.
3. **Coût** (Pi calme, binaires avant `3741197` et après, `--features profile`, lancés en alternance) : `cout` 40
   humains, 1 foyer, été, 20 + 20 jours, 4 seeds (le régime de T0) ; `cout_nature` carré de 31,6 km, été, 10 + 20 jours,
   seeds 42 et 7 (M3 à 1 000 km²). **Écart des ms par pas entre −3 % et +3 % sur chaque run** : l'appel coûte plus pour
   `exp` (×2,6 sur la Pi), `ln` (×1,8), `powf` (×3,8), autant pour `hypot`, `sin`, `cos`, `atan2`, et ces appels ne
   sont qu'une petite part d'un pas (choix non mesuré : leur part dans le pas n'est pas connue).
4. **Distributions** (`acceptation 1 135 42,7,1337,2024 4`, Pi, avant `3741197` et après) : **aucun critère ne bouge
   dans le même sens sur les 8 runs** (4 seeds × 2 scènes). Avant et après sont deux trajectoires sans lien une fois
   divergées : chaque paire est un tirage ; au hasard, un critère bouge dans le même sens sur les 4 seeds d'une scène
   une fois sur 8, sur les 8 runs une fois sur 128.
5. **Garde** : `cargo clippy -p cairn-core -p cairn-worldgen -p cairn-sim --all-targets` échoue avant la façade sur les
   ≈ 230 appels (`disallowed_methods` en erreur), passe après, et échoue de nouveau si l'on remet un `.exp()`.
- **Ce qui réfuterait** : (1) une divergence entre machines (autre cause : `powi`, constantes repliées autrement par
  LLVM selon la cible, un chemin oublié) ; (3) un run au-delà de +5 % ; (4) un critère qui bouge dans le même sens
  sur les 8 runs.
- **Seuil de décision** (écrit avant) :
  - **(1) 9/9 identiques, (3) aucun run au-delà de +5 %, (4) aucun critère sur 8/8** : la façade est gardée, le nouveau
    T0 est figé sur la Pi (il devient le témoin de J1), et la vérification entre machines entre dans `verif.sh` ;
  - **(1) diverge** : on situe le premier écart (`TEMOIN_DUMP`) ; si la cause est trouvée et se corrige dans la façade,
    on recommence (1) ; sinon retour à la glibc ;
  - **(3) un run entre +5 % et +8 %** : la paire est relancée deux fois ; au-delà de +5 % en moyenne, retour à la glibc ;
  - **(4) un critère sur 8/8** : relancé sur 4 autres seeds (1, 2, 3, 4), avant et après ; s'il bouge encore dans le
    même sens sur les 8, un seuil du modèle tient à un bit : défaut à lire avant de décider (règle 9), et la décision
    revient à l'utilisateur.

## Débat (2026-11-24, pré-mortem)
1. Le coût se mesure sur deux trajectoires qui divergent (la faune divergera tôt, et le coût suit le nombre de
   troupeaux) : un écart de 5 % peut venir de la trajectoire. — **Retenu** : trois binaires au même commit, features
   de la façade (`crates/core/src/math.rs`) : `math-glibc` (la plateforme, l'ancien monde), `+ math-double-glibc`
   (chaque appel calculé une seconde fois par la plateforme, résultat jeté), `+ math-double-libm` (une seconde fois par
   `libm`). Même trajectoire ; **coût de la façade = (T(double-libm) − T(double-glibc)) ÷ T(glibc)**. La trajectoire
   réelle (`libm` seule) est rapportée en second, par troupeau-heure et par humain-heure.
2. Le critère 8/8 s'écarte de la décision (« 4 seeds ») ; égalités non traitées ; sur 1 an seul un effet énorme passe ;
   pas de base nulle. — **Retenu en partie** : une égalité compte comme « pas dans le même sens » ; le nombre K de
   critères comparés est écrit avec le résultat ; base nulle si la VM le permet (`acceptation` glibc sur la VM, 1 fil,
   contre la Pi : deux trajectoires écartées d'un bit) — l'écart `libm`/glibc se lit contre l'écart VM/Pi. La lecture
   « 8 runs sur 8, confirmée sur 4 autres seeds » est **validée par l'utilisateur** (2026-11-24, `CONTEXTE.md`).
3. `powi` hors façade (deux exposants variables, `disease.rs:191`, `demography.rs:433` ; LLVM replie les constantes
   avec le `pow` de la machine qui compile). — **Retenu** : `powi_p` dans le même changement (`puissance_entiere`,
   carrés successifs dans un ordre écrit), `f64::powi` et `f32::powi` interdits par clippy ; T0 ne se refige qu'une fois.
4. Compilateur non épinglé. — **Vérifié** : rustc 1.98.1 (48a229cea) sur la VM et sur la Pi ; la version est écrite
   dans chaque sortie. Épingler (`rust-toolchain.toml`) touche les deux sessions : hors de ce changement, noté pour les
   instantanés (`docs/ARCHITECTURE.md` §3).
5. T0 à 90 jours (j135-j225) ne voit ni l'hiver ni la faune. — **Retenu** : en plus de T0, `temoin_j0` 365 jours (seed 42,
   tempéré et froid) et `cap_nature` (seed 42, forêt, 1 an) rejoués sur les deux machines.
6. Le coût visé est celui de la voie A, où la part de `exp` et `powf` peut monter. — **Écarté pour ce chantier** : les
   binaires « double calcul » donnent le coût à trajectoire égale sur n'importe quelle scène ; ils se relancent après
   la voie A, sans compteur à ajouter.
7. La garde clippy est par crate. — **Retenu** : une nouvelle crate de la simulation copie `clippy.toml` et
   `[lints.clippy]` (écrit dans `math.rs` et à reporter dans `docs/ARCHITECTURE.md` §2) ; les macros externes échappent
   à `disallowed_methods` (aucune n'en appelle aujourd'hui).
8. Inlining entre crates, `sin_cos`. — **Retenu** : `#[inline]` sur chaque méthode ; `sin_cos_p` = (`sin_p`, `cos_p`),
   figé. Le `Simplex` de `noise` (le terrain) n'appelle aucune fonction transcendante (lu dans la crate).

## Prédictions, après le pré-mortem (remplacent 1 et 3 ; 2, 4, 5 inchangées)
0. **Le passage par la façade ne change rien d'autre** : sous `math-glibc`, T0 sur la Pi est identique aux empreintes
   figées (`out/j0/t0`), 9 runs sur 9.
1. **Rejeu entre machines** (façade `libm`) : T0 (9 runs), `temoin_j0` 365 jours (42 tempéré, 42 froid) et
   `cap_nature` (42, forêt, 1 an) identiques entre la VM et la Pi, 12 sur 12.
3. **Coût à trajectoire égale** (Pi calme ; `cout` 40 humains, 1 foyer, été, 20 + 20 jours, 4 seeds ; `cout_nature`
   31,6 km, été, 10 + 20 jours, seeds 42 et 7) : (T(double-libm) − T(double-glibc)) ÷ T(glibc) **entre −3 % et +3 %**
   sur chaque run ; refus au-delà de +5 % en moyenne.

## Mesuré
### Coût, premier relevé (Pi, 2026-11-24 matin ; binaires de `a8e4b8d` ; sorties `out/det2/cout/` sur la Pi) — **instrument faussé**
ms par pas ; glibc = `math-glibc`, gg = `+ math-double-glibc`, gl = `+ math-double-libm`, libm = la façade seule.
| run | glibc | gg | gl | libm | (gl − gg) ÷ glibc |
|---|---|---|---|---|---|
| `cout` 40 h, seed 42 | 43,3 | 53,3 | 61,4 | 45,6 | +18,7 % |
| seed 7 | 47,8 | 59,5 | 68,4 | 50,3 | +18,6 % |
| seed 1337 | 22,1 | 27,7 | 32,3 | 26,7 | +20,8 % |
| seed 2024 | 41,3 | 52,5 | 61,6 | 52,6 | +22,0 % |
| `cout_nature` 31,6 km, seed 42 | 15,4 | 16,3 | 16,3 | 15,6 | 0 % |
| seed 7 | 16,5 | 17,5 | 17,7 | 16,7 | +1,2 % |
- Les trois binaires glibc suivent bien la même trajectoire (mêmes bêtes, mêmes chunks au chiffre près) ; l'écart
  gl − gg est presque tout dans l'exécution des humains.
- **Deux compteurs en désaccord** (règle 5) : à trajectoire égale +19 à +22 %, en trajectoire réelle +5 % (seeds 42 et 7)
  à +21-27 % (1337, 2024, autres troupeaux).
- **Où** (`math-compte`, `a6a16bb`, VM, seed 42, 40 humains, trajectoire glibc) : **1,85 million d'appels par pas**,
  dont `hypot_p` 0,95 M (`fauna.rs:1899`, 0,92 M) et `powi_p` 0,85 M, presque tous des carrés de distance
  (`fauna.rs:3043` 311 k, `fauna.rs:1676` 258 k, `brain.rs:940` 172 k, `memory.rs:309` 47 k) ; `exp`, `ln`, `powf` :
  moins de 5 000 par pas. Le calcul jeté passait l'exposant par `black_box` : la boucle de `puissance_entiere` n'était
  plus déroulée, alors que dans le vrai binaire `powi_p(2)` se réduit à `x*x` (mêmes bits que `powi(2)`). **Le relevé
  mesure l'instrument** ; corrigé dans `fa3a28e` (exposant laissé constant), second relevé à suivre.

### Témoins (Pi et VM, 2026-11-24 ; Pi : binaires de `a8e4b8d`, `out/det2/` ; VM : `15d36c8`, même code, `out/det2/vm/`)
rustc 1.98.1 (48a229cea) sur les deux ; glibc 2.41 (Pi, aarch64) et 2.39 (VM, x86_64).
- **Préd. 0, tenue** : sous `math-glibc`, T0 sur la Pi est identique aux empreintes figées de J0, **9 runs sur 9** : le
  renommage et la façade ne changent rien d'autre que les fonctions appelées.
- **Préd. 2, tenue** : avec la façade, les 9 runs diffèrent de l'ancien T0 dès le jour 1 (humains au jour 1, faune au
  jour 2 ; la terre reste égale les premiers jours).
- **Préd. 1** : **T0 (9 runs) et `cap_nature` (42, forêt, 1 an) identiques entre la VM et la Pi, 10 sur 10** (comparés
  avec `cmp`). Les deux runs de 365 jours : à suivre.

### Distributions (`acceptation 1 135 42,7,1337,2024 4`, Pi ; avant `3741197`, après `a8e4b8d` ; `out/det2/acc_*.txt`)
- **Préd. 4, tenue** (au sens écrit : aucun effet systématique détectable sur 8 runs d'un an, pas « rien ne bouge ») :
  sur **K = 45** grandeurs (chaque nombre d'une cellule, dont une quinzaine constantes dans les deux
  bancs), **aucune ne bouge dans le même sens sur les 8 runs**. Deux bougent sur les 4 seeds d'une scène :
  kcal/j des moins de 3 ans en tempéré (+0,4 %, 7 hausses et une égalité sur 8) et kcal/j des hommes en froid
  (−0,4 %) ; le hasard en donne environ 4 sur 30 grandeurs qui varient. Tout le reste dans le bruit des seeds
  (survie 49,5 → 50,5 en tempéré, 67 → 70,5 en froid ; morts de maladie en froid 3 → 1,25 ; absorptions 1 → 0,25).
- La base nulle (glibc VM contre Pi) n'a pas tourné : 8 runs d'un an à 1 fil sur la VM partagée, plusieurs heures ;
  le test des signes suffit au seuil écrit.
- **Préd. 1, complète** : les deux runs de 365 jours (42 tempéré, 42 froid, hiver compris) identiques entre la VM et la
  Pi : **12 sur 12, tenue**.

### Coût, second relevé (Pi, 2026-11-24, 10 h 40-11 h 40 ; binaires de `fa3a28e` ; `out/det2/cout2/` sur la Pi)
| run | glibc | gg | gl | libm | (gl − gg) ÷ glibc | libm ÷ glibc (trajectoire réelle) |
|---|---|---|---|---|---|---|
| `cout` 40 h, seed 42 | 43,3 | 51,6 | 58,9 | 45,6 | **+16,9 %** | +5,3 % |
| seed 7 | 47,2 | 56,4 | 64,3 | 50,3 | **+16,7 %** | +6,6 % |
| seed 1337 | 22,3 | 26,5 | 30,8 | 26,7 | **+19,3 %** | +19,7 % |
| seed 2024 | 41,6 | 50,1 | 59,2 | 53,5 | **+21,9 %** | +28,6 % |
| `cout_nature` 31,6 km, seed 42 | 15,4 | 16,3 | 16,1 | 15,7 | −1,3 % | +1,9 % |
| seed 7 | 16,5 | 17,3 | 17,2 | 16,4 | −0,6 % | −0,6 % |
- **Préd. 3, réfutée** pour les humains : +17 à +22 % à trajectoire égale, au-delà du seuil de +5 % ; tenue pour la
  faune seule (M3, −1 à 0 %). Corriger l'exposant de `powi_p` n'a retiré que ≈ 1 ms sur 8 : le biais était réel mais
  petit. Les deux compteurs concordent maintenant en sens et en ordre de grandeur : la trajectoire réelle donne, sur la
  phase des humains, +7 % (42), +24 % (7), +28 % (1337), +24 % (2024), avec d'autres troupeaux.
- **D'où** : les appels autres que `hypot` et `powi` pèsent moins de 0,3 ms par pas (`exp`, `powf`, `sin`… : quelques
  milliers d'appels) ; `powi_p(2)` se déroule en `x*x` dans les deux binaires. Le surcoût est donc `hypot`, dont
  0,92 million d'appels par pas viennent d'**un seul lieu** : `segment_distance` (`fauna.rs:1899`), appelé par
  `crossed_trail` (le pisteur : la marche d'un humain croise-t-elle une piste fraîche ?), pour tous les segments de
  toutes les pistes proches, à chaque pas de marche. ≈ 7,5 ns de plus par appel sur la Pi pour `libm::hypot` que pour
  celui de la glibc 2.41, alors que le programme isolé de DET les donnait égaux (14 ns) : la plage des entrées, ou
  l'appel hors ligne, diffère dans le monde.
- **Ce qui la réfuterait encore** : rien ne la sauve sur la Pi telle quelle. Le relevé sur la VM (x86_64, où `libm::hypot`
  était plus rapide en isolé : 26 ns contre 37) est en cours.

### Coût sur la VM (x86_64, 2026-11-24, 11 h 50-13 h ; binaires de `fa3a28e` ; `out/det2/vmcout/`, machine partagée, un passage)
| `cout` 40 h | glibc | gg | gl | libm | (gl − gg) ÷ glibc | libm ÷ glibc |
|---|---|---|---|---|---|---|
| seed 42 | 94,1 | 121,9 | 118,7 | 90,8 | −3,4 % | −3,5 % |
| seed 7 | 105,6 | 141,2 | 134,3 | 101,1 | −6,5 % | −4,3 % |
| seed 1337 | 46,2 | 58,0 | 63,5 | 47,2 | +11,9 % | +2,2 % |
| seed 2024 | 96,0 | 122,2 | 122,6 | 102,7 | +0,4 % | +7,0 % |
- Sur x86_64, la façade ne coûte rien **en moyenne** (+0,6 % à trajectoire égale, −6,5 à +11,9 % selon le run : un seul
  passage sur la VM partagée ne résout pas mieux que ±10 %) : `libm::hypot` y est plus rapide que celui de la glibc 2.39, comme en DET.
  Le surcoût est propre à la Pi (aarch64, glibc 2.41, dont `hypot` est plus rapide que celui de `libm`).

## Conclusion
- **Le rejeu entre machines tient** : 12 témoins sur 12 identiques entre la VM et la Pi (T0, 1 an, nature seule).
- **Aucun effet systématique détectable sur les distributions** (aucun critère sur 8/8, 8 runs d'un an).
- **Le coût dépasse le seuil sur la Pi** (+17 à +22 % par pas avec 40 humains ; rien sur la faune seule), **pas sur la
  VM** (≈ 0). Il vient presque tout de `hypot` dans `segment_distance` (le pistage, 0,92 M d'appels par pas), qui
  compare une distance à une portée : une comparaison des carrés (sans racine) supprimerait ces appels quelle que soit
  la bibliothèque (changement de coût séparé, à mesurer à part ; il change des bits à la frontière de la portée).
- La condition écrite (+5 % au plus sur la Pi) est réfutée. **Décision de l'utilisateur (2026-11-24)** : garder la façade,
  alléger le pistage dans un chantier séparé (DET-3), puis remesurer le coût de la façade sur la Pi (`CONTEXTE.md`).

**Ce que j'ai pu manquer** : le relevé VM est un seul passage sur une machine partagée ; le coût à 160 et 500 humains
(M2b) n'est pas mesuré (le pistage croît avec humains × pistes) ; pourquoi `libm::hypot` est plus lent dans le monde
qu'en isolé sur la Pi n'est pas expliqué ; le client WASM n'est pas vérifié (empreinte du terrain sous node, §9).

---

# DET-3 — le pistage sans racine (chantier de coût, ouvert le 2026-11-24)

**Décision** : `docs/domaines/serveur/CONTEXTE.md` (2026-11-24). **Type** : coût ; le modèle ne change pas.

## Ce que le code fait (lu le 2026-11-24, `2f10cb0`)
`execution.rs:104` : à chaque pas de marche d'un humain, `fauna::crossed_trail` cherche si le segment marché croise une
piste fraîche ; pour chaque piste proche, `segment_distance` (`fauna.rs:1889`) calcule la distance entre le segment
marché et chaque segment de la piste (quatre distances point-segment, chacune un `hypot`), et la compare à la portée
`TRAIL_READ_TILES`. La distance elle-même ne sert qu'à cette comparaison.

## Changement
`segment_distance(…) <= reach` devient une comparaison des carrés : `segment_distance2(…) <= reach * reach`, où la
distance point-segment au carré est `dx*dx + dy*dy` (même `t`, même test de croisement). Plus aucun `hypot` dans la
boucle. Le tri grossier par piste (`fauna.rs:1877`, 34 k appels par pas) reste tel quel : un changement, une chose.
`segment_distance` reste dans les tests comme référence.

## Prédictions (écrites avant)
1. **Appels** (`math-compte`, VM, seed 42, 40 h) : `hypot_p` passe de 0,95 M à moins de 40 k par pas.
2. **Le monde ne change pas** : `d ≤ r` et `d² ≤ r²` ne diffèrent que si `d` tombe à une unité au dernier chiffre de
   `r` (≈ 10⁻¹⁶ par comparaison, ≈ 2 × 10⁹ comparaisons sur un T0 : ≈ 2 × 10⁻⁷ bascule attendue). **T0 identique 9/9**
   aux empreintes de J0 sous `math-glibc`, et identique 9/9 au T0 `libm` de DET-2 (`out/det2/t0libm`).
3. **Coût** (Pi, même protocole que DET-2, 4 variantes en alternance) : phase des humains **−15 à −25 %** en glibc ; coût
   de la façade (gl − gg) ÷ glibc **entre −3 % et +5 %** sur chaque run.
- **Ce qui réfuterait** : (2) une divergence de T0 = une bascule à la frontière, ou une erreur (le test d'équivalence
  la départage) ; (3) la façade encore au-delà de +5 % = un autre lieu chaud, à relever par `math-compte`.
- **Seuil de décision** : (2) tenue et (3) sous +5 % → T0 `libm` figé sur la Pi, DET-2 et DET-3 clos ; (3) au-delà →
  retour à l'utilisateur avec le nouveau relevé.

## Mesuré (2026-11-24 ; Pi, binaires de `2d6e17f`, `out/det2/det3/` ; VM `out/det3/`)
- **Préd. 1, tenue** : `hypot_p` passe de 0,95 M à **37 k appels par pas** (VM, seed 42, 40 h, même trajectoire :
  2 807,3 troupeaux).
- **Préd. 2, tenue** : **18 sur 18** — T0 sous `math-glibc` identique à celui de J0 (9/9), T0 `libm` identique à celui
  de DET-2 (9/9). Le changement ne bouge pas un bit du monde.
- **Préd. 3, tenue** (ampleur un peu au-delà en glibc) :
| `cout` 40 h, Pi | glibc avant → après (ms par pas) | humains, glibc | gg | gl | libm | (gl − gg) ÷ glibc |
|---|---|---|---|---|---|---|
| seed 42 | 43,3 → 37,3 | 26,8 → 20,8 (−22 %) | 40,1 | 39,9 | 35,2 | **−0,5 %** |
| seed 7 | 47,2 → 40,9 | 23,4 → 17,1 (−27 %) | 44,3 | 45,1 | 38,6 | **+2,0 %** |
| seed 1337 | 22,3 → 18,7 | 13,6 → 10,0 (−26 %) | 20,0 | 20,1 | 19,8 | **+0,5 %** |
| seed 2024 | 41,6 → 34,9 | 23,6 → 16,9 (−28 %) | 38,2 | 37,7 | 40,9 | **−1,4 %** |
- Colonnes : glibc = `math-glibc` (l'ancien monde), gg = `+ math-double-glibc`, gl = `+ math-double-libm`, libm = la
  façade seule (trajectoire réelle).

### Trajectoire réelle, après DET-3 (Pi, binaires de `2d6e17f`, `out/det2/det3/` ; comptes : VM, `2d6e17f`, `out/det3/`)
| `cout` 40 h | libm ÷ glibc, ms par pas | par humain-heure | par bête-heure | troupeaux glibc → libm |
|---|---|---|---|---|
| seed 42 | −5,6 % | −13,0 % | −7,4 % | 2 807 → 2 753 |
| seed 7 | −5,6 % | −0,4 % | −7,1 % | 3 802 → 3 459 |
| seed 1337 | +5,9 % | +5,4 % | +1,9 % | 1 563 → 1 620 |
| seed 2024 | +17,2 % | +1,5 % | +33,6 % | 3 336 → 3 550 |
- Deux trajectoires différentes : l'écart mêle la façade et le monde. `math-compte` sur le seed 2024 (VM, 40 h, 20 +
  20 jours) : **1,17 M appels par pas en `libm` contre 1,14 M en glibc**, mêmes lieux dans le même ordre (`powi_p` des
  carrés de distance en tête, `hypot_p` du tri des pistes à 42-43 k) : aucun lieu chaud propre au monde `libm`.

## Décision (seuil écrit avant, tenu)
La façade `libm` reste ; **T0 `libm` figé sur la Pi** (`out/j0/t0/`, empreintes de DET-2 ; l'ancien T0 glibc de J0
dans `out/j0/t0_glibc_J0/`) ; `verif.sh` le rejoue tel quel. Le rejeu entre machines est acquis sur 12 témoins.
DET-2 et DET-3 clos.

**Ce que j'ai pu manquer** : le coût à 160 et 500 humains (M2b) n'est pas remesuré ; le pistage croît avec humains ×
pistes et pèsera plus, l'écart de la façade aussi si un autre `hypot` chaud apparaît (`math-compte` le dira) ; le tri
grossier par piste (34 k `hypot` par pas) reste ; le client WASM n'est toujours pas vérifié (§9 de l'architecture :
empreinte du terrain sous node, à demander à la session web) ; `verif.sh` ne rejoue pas encore sur la VM (rejeu entre
machines à chaque montée de Rust ou de `libm`, axe du contradicteur).

## Débat (2026-11-24, contre-lecture de DET-2 et DET-3)
1. En trajectoire réelle, la façade coûte −5,6 à +17,2 % sur la Pi après DET-3 : les deux compteurs ne concordent pas ;
   un lieu chaud propre au monde `libm` n'est pas exclu. — **Retenu, mesuré** (tableau « Trajectoire réelle, après
   DET-3 ») : rapporté à l'unité, `libm` contre glibc donne −13 %, −0,4 %, +5,4 %, +1,5 % par humain-heure (moyenne −1,6 %). L'écart du seed 2024 est dans la faune
   (+34 % par bête-heure, avec 6 % de troupeaux en plus). `math-compte` sur ce seed (VM, `2d6e17f`) : **1,17 M appels
   par pas en `libm` contre 1,14 M en glibc**, même mélange, mêmes lieux, aucun nouveau lieu chaud. Le surcoût de ce
   run est dans la trajectoire (la faune), pas dans la façade, qui ne coûte rien à la faune à trajectoire égale (M3).
2. T0 (90 jours d'été) figé pour J1 garde l'angle mort de l'hiver ; les témoins d'un an ne sont ni figés ni rejoués
   après DET-3. — **Retenu, mesuré** : `temoin_j0` 365 jours (42 tempéré, 42 froid) et `cap_nature` rejoués à `2d6e17f`
   sur la Pi, **identiques à DET-2, 3 sur 3** ; ils sont figés avec T0 dans `out/j0/t0/` (`an_42_*`,
   `nature_42_foret`). Les ajouter à `verif.sh` : à faire avec le rejeu sur la VM (point 8).
3. Le rejeu n'est prouvé que pour les fonctions que les témoins appellent ; `tan`, `atan2`, `asin`, `acos` en `f32`
   différaient entre glibc. — **Retenu** : dans la simulation, ces quatre fonctions ne sont appelées qu'en `f64`
   (`climate.rs`, `weather.rs`, `fauna.rs:2834`) ; les `f32` appelés sont `exp` et `powf`. `bits_figes` couvre
   désormais **chaque méthode du trait en `f64` et en `f32`** (26 cas, `f25c8f7`), **identiques sur la VM et la Pi**.
4. « Les distributions ne bougent pas » est trop fort ; la cellule kcal < 3 ans est peut-être un 7/7. — **Retenu pour la
   formulation** (corrigée). La cellule : l'égalité est froid 2024 (442 avant et après) ; 7 hausses de +1 à +3 kcal sur
   420-449 (+0,2 à +0,7 %). Pas d'alerte au sens de la règle validée (8/8) ; non relancé.
5. DET-3 « ne bouge pas un bit » n'est établi que sur T0 ; les demi-tuiles donnent des distances exactes à la portée.
   — **Retenu** : les témoins d'un an aussi (point 2) ; le test du pistage vérifie trois cas exacts (7,5 ; 0), (4,5 ; 6)
   et (−4,5 ; −6) à la portée de 7,5 tuiles : les deux comparaisons concordent (`f25c8f7`).
6. Coût mesuré dans un seul régime (40 humains, été, un foyer). — **Écarté pour ce chantier** : noté dans « Ce que j'ai
   pu manquer » ; les bancs de la voie A et de M2b passeront avec `math-compte`.
7. « ≈ 0 sur la VM » ne se résout pas sous ±10 %. — **Retenu** (formulation corrigée ; sans objet depuis DET-3).
8. Compilateur non épinglé, `verif.sh` sur la Pi seulement. — **Retenu comme suite** : un rejeu court sur la VM dans
   `verif.sh` (T0 et témoins d'un an), à chaque montée de Rust ou de `libm` ; épingler rustc touche les deux sessions,
   à proposer avec les instantanés (§3 de l'architecture).
