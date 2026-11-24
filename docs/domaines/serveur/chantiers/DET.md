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
