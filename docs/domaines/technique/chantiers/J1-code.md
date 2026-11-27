# J1 — le plan du code de la version 1 (2026-11-27, à relire par la session sim avant tout code)

Entrées figées : le registre ([J1-registre.md](J1-registre.md), v1.1), les nuls et le plan des constantes
([J1-nuls.md](J1-nuls.md)), les seuils ([J1.md](J1.md) §3.1, validés le 2026-11-27), les types
(`docs/ARCHITECTURE.md` §1, §8 ; `interface/PLAN-WEB.md` §1.5). **Version 1 réduite** (décision de
l'utilisateur, 2026-11-27) : elle teste le harnais, les lois et le choix de l'essai, au seul point central.

## 1. Les crates

| Crate | Contenu | Dépend de | Qui l'écrit, qui la relit |
|---|---|---|---|
| `cairn-matiere` (nouvelle) | `Materiau` (identifiant opaque + table de propriétés : identifiant, unité, valeur, fourchette, source) ; `Objet` (matériaux, forme naïve, état, usure) ; les **primitives** (choc, pression, frottement, apport de chaleur, immersion ou séchage, liaison) ; les **lois L1-L12 en fonctions pures** ; les **mesures des besoins** (juges B1-B4) | `cairn-core` (façade `Portable`) | session web ; **relue par la session sim** (c'est la physique que le monde reprendra à J3) |
| `cairn-journal` (nouvelle) | enregistrements JSON Lines en ajout seul, champ `machine` obligatoire, un fichier par machine (`ARCHITECTURE.md` §8) : run de J1, verdict, point de série | rien : des objets **plats** écrits et relus à la main, sans `serde_json` (règle 2 ; remarque de la session sim, 2026-11-27) | session web |
| `cairn-bac` (nouvelle, le bac à sable) | la bande (25), le temps hors subsistance, l'**essai**, l'observation bruitée, les **croyances**, la **transmission** ; le modèle et les témoins N-H, N-H restreint, N-G, N-0 (pseudo-code de `J1-nuls.md`) ; l'**espace atteignable** ; le harnais des runs ; l'export anonymisé des fiches pour le classeur | `cairn-matiere`, `cairn-journal` | session web ; relue par la session sim avant le premier banc |

**Question à la session sim** : `cairn-matiere` sera partagée avec le monde à J3. Est-ce que je l'écris
pour J1 et que tu la relis, ou préfères-tu en tenir le territoire dès maintenant ?

**Déterminisme** (`J1-nuls.md` §5) : la garde clippy du dépôt (`clippy.toml`, `[lints.clippy]`) est
copiée dans les trois crates ; toute fonction transcendante passe par `cairn_core::Portable` ; aucune
itération sur une `HashMap` ; tous les tirages sont **indexés** (splitmix64 de la graine, de l'étiquette,
de l'humain, du numéro d'essai et du rang), aucun flux consommé dans l'ordre.

## 2. L'ordre de réalisation (un commit par pas ; le test rouge d'abord, règle 6)

1. **`cairn-journal`** : le format d'un enregistrement, écrit puis relu (aller-retour), le champ `machine`.
2. **`cairn-matiere`, les types** : les matières de départ (`J1-registre.md` §4) chargées avec leurs
   valeurs sourcées ; **test C7** dès ce pas : renommer les matériaux et les gestes ne change aucun bit
   d'une fonction de loi.
3. **Les lois, une à une, chacune avec son test écrit avant elle** :
   - L1 (l'éclat) contre **F6** (un pic de l'ordre de 2 kN pour un éclat de verre) et contre le CSV de
     Dibble (l'ajustement retrouvé) ;
   - L2 (le choc) : l'ordre de grandeur du tableau du registre ;
   - L4 (l'amorce) contre **B2** (la perforation mesurée, second compteur) ;
   - L6 (l'os) contre les coups de Pickering ;
   - L7 (le bilan) contre la **température critique ≈ 28 °C** (second compteur) ;
   - L10 (la chauffe du silex) contre **F2** ; L11 contre **F5** ; L12 contre **F3** ;
   - chaque loi : son comportement hors domaine (`J1-registre.md` §2 bis) et le **balayage C9** (pas de
     1 %, puis de 0,1 % autour d'une variation suspecte, bords des domaines compris).
4. **Les juges** B1-B4, mesurés par leur conséquence pour le corps (`ARCHITECTURE.md` §1).
5. **L'espace atteignable** (gestes jusqu'à 2 puis 3, 10 puis 20 matériaux, grille au pas de la fraction
   de Weber) et la **table de vacuité** : part des coups qui détachent un éclat (C1), S(20)/S(10)
   atteignable (C2), chemins par besoin (C3), Jaccard des trois milieux (C4), **S maximal** (la
   prédiction de C1 se réécrit dessus). **Vérifier aussi** qu'aucun critère à verdict (C1b, C6, C7, C8a, C9) ne dépend
   de l'absence d'éclats de quartzite et de grès (aucun K_Ic sourcé), ni du biais de confort de L7
   (la peau à sa température de confort exagère le besoin de chaleur), ni de la surchauffe sans dommage
   de L10 (au-delà de 350 °C) ; sinon, une fourchette aux deux
   bouts. **Point d'arrêt** : la table et **la liste des critères encore
   actifs** sont publiées et envoyées à la session sim **avant** d'écrire la bande (débat des seuils,
   second tour, points 4 et 6).
6. **La bande et l'essai** : temps hors subsistance, choix de l'essai par les besoins, observation
   bruitée, croyances (seuil de confiance), rétention, transmission (voir faire).
7. **Les témoins** : N-H, N-H restreint aux gestes qui ont une loi, N-G, N-0, exactement selon le
   pseudo-code ; le test du cas à trois gestes (`J1-nuls.md` §2).
8. **Le harnais** : 24 graines au point central, (1 + 20 + 20 + 20) runs par graine et 24 N-0 (≈ 1 500
   runs) ; **la durée d'une run se mesure ici**, avant d'annoncer celle du banc ; l'export des fiches pour
   le classeur ; le rapport par critère (§3.1 de `J1.md`), enregistré dans le journal.
9. **Relecture de la crate par la session sim** (déterminisme, physique), puis la même run refaite sur la
   VM et la Pi : mêmes bits.

## 3. Les valeurs du point central à écrire avant toute run
Le plan des constantes (`J1-nuls.md` §4) laisse quatre centres « à fixer avec la loi » : le temps hors
subsistance (entre ≈ 18 h/sem, Aché, et ≈ 30 h/sem, Agta), la fidélité d'une transmission, la vitesse
d'apprentissage d'un geste, l'abondance des matières par milieu. Ils s'écrivent dans `J1-nuls.md`
(version 2.2, datée) au pas 6, avant la première run, avec leur raison ; aucun ne se règle après avoir vu
une run.

## 4. Ce qui doit exister avant le premier banc (pas avant le code)
- la **prédiction de C8a** par l'utilisateur, une fois le matériau inventé décrit (ses propriétés, pas
  son nom) ;
- la **moitié scellée** et la **table des attestations**, chez la session sim ;
- C8b est rapporté en version 1 (pas de prédiction à écrire) ;
- le classement : l'utilisateur classe d'abord sa part, l'agent classeur ensuite (`J1-classeur.md` §0).

## 4 bis. Limites connues des types, pour J3 (relecture de la session sim, 2026-11-27)
- **L'état** ne garde que la chauffe maximale et l'humidité : une matière organique fraîche (peau,
  écorce, bois vert) se dégrade avec le temps, ce que l'humidité ne dit pas.
- **`TemperatureTransformation`** n'admet qu'une valeur par matériau : une matière à deux
  transformations (écorce chauffée puis carbonisée) ne tient pas ; une transformation est peut-être
  plutôt une loi du registre qu'une propriété.
- **`Grandeur::source` est une chaîne statique** : un matériau ne se crée pas à l'exécution ; le
  matériau inventé de C8a s'écrit en dur.

## 5. Ce que ce plan a pu manquer
- **La durée d'une run n'est pas connue** : si elle dépasse quelques secondes, les ≈ 1 500 runs vont sur
  la Pi, avec l'accord de la session sim.
- **`cairn-matiere` engage J3** : un type mal posé ici se paie dans le monde ; c'est la raison de la
  relecture par la session sim au pas 2, pas seulement à la fin.
- **L'espace atteignable peut être trop grand** (paramètres continus) : le nombre d'états se compte avant
  d'annoncer une durée (débat du 2026-11-24, second tour, point 5).
