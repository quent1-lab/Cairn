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
