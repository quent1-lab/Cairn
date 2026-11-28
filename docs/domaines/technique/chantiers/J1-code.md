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

## 2 bis. Le pas 5 : la physique des gestes et les formes brutes (proposition du 2026-11-27, à relire)

**`physique(geste, opérandes, tirages)`**, dans `cairn-matiere` (`gestes.rs`), la seule fonction que
le modèle et les témoins appellent :
- **frapper** (un objet tenu, une cible posée, cible immobile : domaine de L2) :
  - cible avec K_Ic et un talon : la force du choc (L2, vitesse tirée dans 4,28-9,0 m/s, L3) contre la
    force que demande l'éclat (L1). Si elle suffit, un **éclat** naît : masse de L1, une arête et une
    pointe au rayon d'un tranchant neuf. Le bloc perd cette masse, et son talon suivant est tiré dans la
    même distribution que celle du rognon ;
  - cible os : le coup s'ajoute à L6 ; l'os cède au juge de B3 (la moelle) ;
  - sinon : rien.
- **chauffer** (un objet, s'il y a un feu à portée) : la température atteinte est tirée dans 100-900 °C,
  900 étant le feu de Kozowyk 2017 et 100 la borne basse, posée. Elle s'inscrit dans l'état
  (`chauffe_max_c`), puis L10, L11 et L12 la lisent. Le feu lui-même sert B4 par L8.
- **frotter, lier, mouiller ou sécher** : aucun effet en v1 (registre §3).
- Chaque essai rapporte les lois sorties de leur domaine.

**Les formes brutes**, au plan des constantes (`J1-nuls.md` §4), **aux deux bouts**. Décision de la
session sim, 2026-11-27 : une seule valeur posée déciderait à elle seule de C1. **Un critère à verdict
qui change de sens entre les deux bouts d'une forme brute n'a pas de verdict : il est rapporté.**

| Forme | Bout favorable | Bout défavorable | Raison |
|---|---|---|---|
| talon d'un rognon (PD, EPA), tiré par bloc | PD 3-8 mm, EPA 65-80° | PD 10-25 mm, EPA 80-110° (en partie hors du domaine de L1, voulu) | non sourcé |
| rayon du bord d'un galet | 0,5 mm | 2 mm | non sourcé ; « le galet ne coupe pas » tient au-delà de 0,7 mm |
| rayon du tranchant d'un éclat neuf | 1 µm | 5 µm | non sourcé (registre, L4) |
| masse d'un galet, tirée | uniforme 0,028-0,698 kg | — | la fourchette des expériences lues ; le rayon de contact se dérive de la masse et de la masse volumique (une sphère) |
| coups requis pour un os | humérus 1, radius 2 | humérus 4, radius 15 | Pickering ; centre : 2 et 6 |

**L'espace atteignable** énumère les suites de 1, 2 puis 3 gestes sur les matières brutes de chaque
milieu, aux deux bouts des formes, sur une grille au pas de la fraction de Weber pour les grandeurs
continues. Le nombre d'états se compte avant d'annoncer une durée. **La table de vacuité** donne :
- la part des coups qui détachent un éclat, par bout (C1) ;
- S(11)/S(10), puisque le catalogue n'a que 11 matières : il n'y a pas de second jeu de 10 matières
  sourcées, et C2 reste rapporté ;
- les chemins par besoin (C3) ;
- le Jaccard des trois milieux (C4) ;
- S maximal ;
- les dépendances des critères à verdict aux biais déjà nommés (quartzite et grès sans éclat, confort
  de L7, surchauffe de L10).

## 2 ter. Résultat du pas 5 : la table de vacuité (2026-11-27, commit de ce paragraphe)

Mesuré par `cargo run --release -p cairn-bac --example vacuite -- 3` : espace atteignable à 3 gestes,
tirages sur une grille de 4 valeurs, avec feu, milieux **provisoires** (`crates/bac/src/milieux.rs` ;
forêt et côte ont du silex, la steppe non) ; sortie brute dans `out/j1/vacuite_p3.txt` (hors git).

| Milieu | Talon | Surchauffe | Part des coups qui détachent un éclat (tout percuteur / pierre ≥ 0,3 kg) | Découvertes possibles par besoin (couper, percer, os, chaleur) |
|---|---|---|---|---|
| forêt | favorable | bord / gâté | 0,88 / **1,00** ; 0,87 / **1,00** | oui, oui, non, non |
| forêt | défavorable | bord / gâté | 0,80 / **1,00** ; 0,75 / **1,00** | oui, oui, non, non |
| côte | les deux | les deux | 0,79-0,91 / **1,00** | oui, oui, non, non |
| steppe | les deux | les deux | aucun coup possible (pas de roche taillable) | **non, non, non, non** |

Le rayon du tranchant d'un éclat (1 ou 5 µm) et le bord d'un galet (0,5 ou 2 mm) ne changent rien.

**Ce que la table établit** :
1. **C1 est vide par construction** (comme l'avait prévu la session sim) : avec un percuteur de pierre
   d'au moins 0,3 kg, **tout coup** sur un silex à talon détache un éclat, aux deux bouts du talon ;
   les échecs ne viennent que des percuteurs légers (bois, éclat, galet de 28 g). L1 n'a pas de mode
   d'échec : au bout défavorable, les éclats naissent hors domaine (EPA jusqu'à 110°).
2. **Un seul chemin de découverte, une seule loi porteuse** : couper et percer par un éclat de silex
   (L1, L4) ; les variantes (chauffer avant, frapper deux fois) sont des suites du même chemin. Briser un
   os : le meilleur galet brut vaut déjà 0,89 et rien ne le dépasse. Garder la chaleur : la fourrure
   brute est la meilleure (1,15 à 0 °C, **0,98 en steppe à −10 °C**, sous le seuil), aucune
   transformation ne l'améliore. **S maximal : 2 besoins servis**, dans un milieu qui a du silex.
3. **La steppe provisoire n'a rien** : sans silex, et la quartzite et le grès sans ténacité au
   catalogue, aucun coup ne détache d'éclat. Tout critère y est vide.
4. **C4 ne tient qu'à la présence du silex** : Jaccard forêt / côte 1,00, forêt / steppe 0,00.
5. **Dépendances des critères à verdict** : C1b (le choix de l'essai contre N-H) se réduit au temps
   mis à trouver « frapper un silex avec une pierre » ; il dépend de la présence du silex (point 3) et
   de l'absence de ténacité de la quartzite. La surchauffe (bord ou gâté) ne change pas les besoins
   servis. Le biais de confort de L7 ne joue pas : aucune découverte de chaleur n'est possible.

**Table refaite avec le registre 1.3** (critère d'énergie, k = 2 et 3 ; `out/j1/vacuite_p3_energie.txt`) :

| Talon | Surchauffe | k | Part des coups qui détachent (tout / pierre ≥ 0,3 kg) | Découvertes (couper, percer) |
|---|---|---|---|---|
| favorable | bord ou gâté | 2 ou 3 | 0,72-0,83 / **1,00** | oui, oui |
| défavorable | bord | 2 | 0,33 / 0,48 | oui, oui |
| défavorable | bord | 3 | 0,03-0,04 / 0,12 | oui, oui (surtout après chauffe) |
| défavorable | gâté | 2 | 0,01 / 0,04 | oui, oui |
| défavorable | gâté | 3 | **0 / 0** | **rien** |

(forêt et côte ; la steppe provisoire reste vide ; Jaccard inchangé.) **C1 a maintenant un mode d'échec
sourcé** : au talon favorable il reste vide (tout percuteur de pierre réussit), au talon défavorable il
échoue souvent, et à k = 3 sans surchauffe profitable il ne trouve rien. **C1 change donc de sens entre
les bouts du talon et de k** : sans verdict, rapporté (règle écrite). Au talon défavorable, la chauffe
(L10) devient ce qui rend la taille possible.

**Décision de l'utilisateur (2026-11-27, `../CONTEXTE.md`)** : la v1 telle quelle. Les milieux restent
provisoires ; **C4 en dépend et est rapporté, sans verdict** ; C1 est rapporté vide sauf limite sourcée.

**L'angle limite, cherché dans les sources lues (2026-11-27)** : aucun angle extérieur au-delà duquel
l'éclat ne part pas (Dibble et Rezek 2009 ; Li et al. 2022 et suppléments ; Dogandžić 2020). **Mais Li
et al. 2025, figure 8 (lue)**, montre un échec que L1 et L2 ne savent pas produire : bille de 133 g à
4,81 m/s (1,54 J) sur du verre, coup droit (0°) : **aucun éclat au-delà d'un talon de 8 mm** (un cône de
Hertz seulement) ; coup oblique (20-40°) : des éclats jusqu'à 16 mm et plus. L1 et L2 prédisent un éclat à
8-11 mm avec ce coup (la force du choc, ≈ 21 kN, dépasse les ≈ 2 kN de L1) : **le second compteur
réfute le critère de force seul**. Ce qui limite est l'énergie du coup, pas sa force de pointe.

## 2 quater. La bande et l'essai (pas 6) : conception proposée le 2026-11-27, à relire avant le code

Le choix de l'essai est ce que C1b juge ; aucun document ne l'écrivait encore. Proposition :

1. **Le temps.** Chaque adulte a chaque jour ses heures hors subsistance (le plan des constantes, aux
   deux bouts). **La part qu'il donne aux essais émerge** (décision du 2026-11-24) : à chaque heure libre,
   il essaie avec une probabilité égale à **son plus grand manque parmi les besoins pour lesquels il lui
   reste un essai d'espoir positif** (relecture de la session sim : sans cette condition, il essayait
   encore quand plus rien ne lui laissait d'espoir), sinon il se repose. Le tirage est indexé par le jour
   et l'heure. **Les témoins reprennent le calendrier d'essais du modèle**, humain par humain et jour par
   jour (`J1-nuls.md` §2) : C1b compare des choix à nombre d'essais égal.
   Rien ne la règle sur le chiffre des Hadza (0,5-1,1 h/j), qui la juge seulement, en ordre de grandeur.
   Un essai coûte un temps (constante libre, 1 h, ×0,5-×2).
2. **Le manque d'un besoin**, pour un humain : 1 − (la meilleure mesure qu'il croit pouvoir atteindre
   avec ce qu'il a ou ce qu'il sait faire), borné à [0, 1]. La mesure vaut 1 pour la pratique sourcée
   (`besoins.rs`) : un besoin servi ne manque plus. Pour la chaleur, la mesure se calcule dans l'air du
   milieu ; le manque naît donc du climat (débat, second tour, point 6), pas d'un poids posé.
3. **Le choix**, en deux temps :
   - **le besoin** : tiré en proportion des manques ;
   - **le geste et les opérandes** : parmi les essais applicables aux objets à portée, chacun reçoit un
     **espoir** sur ce besoin, qui est un **gain attendu sur le meilleur actuel** de l'humain pour ce
     besoin (relecture de la session sim : une valeur ferait répéter sans fin ce qu'on sait déjà) :
     max(0, v − meilleur), v la valeur que ses croyances donnent à l'essai (essai fait, vu ou raconté sur
     des objets de même signature de propriétés) pondérée par leur confiance ; sans croyance, un **gain
     espéré a priori** (constante libre, ×0,5-×2). L'essai est tiré en proportion de l'espoir. Test prévu :
     un humain qui croit qu'un essai vaut exactement son meilleur actuel ne le refait pas plus souvent
     qu'un essai inconnu. Le modèle ne lit
     jamais de nom : une signature est faite des propriétés et de la forme au pas de Weber.
4. **L'observation** : la mesure vraie de l'objet obtenu, sur chaque besoin, avec un bruit relatif
   égal à la fraction de Weber (`J1-nuls.md`). Elle devient une **croyance** : sujet (signature des
   opérandes et du geste), besoin, valeur observée, confiance (nombre d'observations concordantes),
   origine (essai propre, vu, raconté).
5. **La rétention** : une croyance est gardée si sa confiance atteint le seuil (constante libre, 0,5 ;
   en v1, la confiance d'une observation propre vaut 1, d'une observation vue 0,5, d'un récit 0,25 :
   trois constantes libres). Un objet utile (mesure observée ≥ la meilleure brute + une fraction de
   Weber) est **gardé** par l'humain, et son geste devient un savoir-faire.
6. **La transmission** : chaque essai a des témoins (les membres du camp présents, tirés avec la
   probabilité de voir faire, constante libre, 0,2) ; chaque témoin reçoit la croyance avec l'origine
   « vu ». Le soir, une croyance retenue se raconte à un membre tiré au hasard, avec une fidélité (libre).
7. **Les nuls** reprennent tout cela, sauf le point 3 (`J1-nuls.md`). N-H tire le geste et les opérandes
   au hasard, mais il **garde les points 1 et 2** : il essaie quand il manque, avec le même nombre
   d'essais que le modèle (repris humain par humain et jour par jour).

**Ce que C1b peut montrer (prédiction écrite avant le code, relecture de la session sim, point 2).**
Avant toute croyance, le modèle tire comme N-H (même a priori partout). Son avantage ne peut venir que :
- (a) **de ne pas refaire ce qui a échoué** : à la signature près, un tirage sans remise contre un tirage
  avec remise. Pour N essais applicables dont s réussissent, le premier succès vient en moyenne au
  N/s-ième essai avec remise, au (N+1)/(s+1)-ième sans remise ;
- (b) de la transmission, **nulle ici** : N-H a les mêmes croyances, la même rétention et la même
  transmission que le modèle (`J1-nuls.md` §2).
Ordres de grandeur, depuis la table de vacuité (forêt, talon favorable) : une dizaine d'objets bruts,
N ≈ 300 essais applicables (frapper, frotter, lier sur ≈ 90 paires ordonnées, chauffer et humidifier sur
≈ 10 objets), s ≈ 6 (un percuteur de pierre sur le rognon de silex) : premier éclat au ≈ 50ᵉ essai pour
N-H, au ≈ 43ᵉ pour le modèle. Avec 25 humains qui essaient presque à chaque heure libre (le manque de
couper vaut 0,88), **la première découverte vient dans les premières heures, pour les deux**. Or c'est
la seule (S maximal : couper et percer, nés du même éclat ; les chemins qui la répètent ne font pas une
performance distincte). Sur 25 ans (≈ 30 000 heures libres), le **rapport d'aires attendu est
1 + (≈ 0,3 h) / (≈ 30 000 h) ≈ 1,000 01**, bien sous la prédiction d'origine (1,5-3). Par graine, le modèle
dépasse la médiane de N-H un peu plus d'une fois sur deux (≈ 13/24), et le CV des aires de N-H est
quasi nul : **prédiction : C1b manqué en v1, par construction** (une seule découverte, trouvée tout de
suite par tous). Au talon défavorable (s plus petit), l'écart grandit mais reste de l'ordre des heures
sur 25 ans. **Si la run donne nettement plus que (a)**, c'est un bug ou un mécanisme non écrit ; **si elle
donne moins**, le bruit de Weber ou les signatures mélangent les essais.

**Réalisé (pas 6, `crates/bac/src/run.rs`)**, avec trois défauts trouvés en codant et corrigés : le modèle
pondère chaque essai par sa probabilité sous N-H (avant toute croyance, il tire exactement comme N-H) ;
un essai sans effet laisse la croyance « valeur 0 » (le tirage sans remise de la prédiction (a)) ; le
harnais compte les découvertes avec la main de référence, la plus faible. **Simplifications de la v1** :
la matière brute est neuve chaque jour ; chacun ne porte que son meilleur objet par besoin ; un feu de
foudre n'est à portée que le jour de son départ ; **la forêt provisoire n'a pas de fourrure** (la peau de
renne n'est qu'en steppe, et la peau de cerf n'a pas d'isolation au catalogue) : le manque de chaleur à
10 °C ne se comble pas.

**Premières mesures** (release, VM, forêt provisoire, graine 42, 25 ans, valeurs provisoires du centre) :
une run du modèle ≈ 30 s, une run d'un témoin ≈ 22 s, soit ≈ 23 min par graine et ≈ 9 h pour les 24
graines sur un cœur. Le temps d'essai qui émerge : **0,88 h par humain et par jour la première année**
(Hadza : 0,5-1,1), puis presque rien (tout est connu) : 0,04 h/j sur 25 ans. Premier éclat au 445ᵉ essai
de la bande pour le modèle, au 29ᵉ pour N-H(0) au même calendrier : le pile ou face de la prédiction.

**Réalisé (pas 7)** : `Mode::HasardRestreint` (N-H sur les seuls gestes qui ont une loi, frapper et
chauffer), `Mode::Glouton` (`J1-nuls.md` §3 : besoins à tour de rôle, un essai neuf touchant son meilleur
objet, sinon le meilleur des essais faits ; ni croyance ni transmission), `Mode::Neutre` ; tous au
calendrier du modèle. Test du cas à trois gestes (un seul applicable : il est choisi à chaque essai).

**Constantes libres ajoutées** : le gain espéré a priori, les trois confiances d'origine. Elles entrent au
plan des constantes (`J1-nuls.md` §4) à ×0,5-×2 avant la première run.

## 2 quinquies. Le pas 9 : la même run sur la VM et la Pi (commande écrite le 2026-11-27)

La session sim lance la run sur la Pi (la Pi lui est réservée) et compare. Commande, depuis la racine du
dépôt au commit de ce paragraphe :

```
cargo run --release -p cairn-bac --example comparaison_j1
```

Elle fait tourner la première graine de la forêt provisoire, 365 jours, au point central : le modèle,
puis N-H(0) sur son calendrier. Elle écrit `out/j1/comparaison/<machine>.jsonl`, deux lignes, sans
durée, avec une empreinte de tout ce que la run rend (essais, aire, découvertes, calendrier, hors
domaine, croyances, heures). Comparaison, le champ `machine` ôté :

```
diff <(sed 's/"machine":"[^"]*",//' out/j1/comparaison/sumer.jsonl) <(sed 's/"machine":"[^"]*",//' out/j1/comparaison/<pi>.jsonl)
```

**VM (2026-11-27)** : modèle 7 959 essais, aire 15 430, 2 découvertes, empreinte `5ac1947dbbbf5f60` ;
N-H(0) 7 959 essais, aire 15 054, 2 découvertes, empreinte `9b62aaf8a1df0b91`.

**Pi (2026-11-28, session sim, binaire construit à `9c6a974`)** : **identique au bit** à la VM, au champ
`machine` près (modèle `5ac1947dbbbf5f60`, N-H(0) `9b62aaf8a1df0b91`). La run prend 1,3 s sur la Pi
(10 à 30 s prévues). Le pas 9 est fait.

## 2 sexies. Où reprendre (2026-11-27, avant un `/clear`)
Fait : pas 1 à 8 (`cairn-journal`, `cairn-matiere`, `cairn-bac` ; dernier commit de code `9c6a974`), la
prédiction de C8a par l'utilisateur et sa lecture (`J1.md` §3.3, `1f3265d`). Reste, dans l'ordre :
1. ~~coder C8a~~ **fait** (`c448d74`, résultat dans `J1.md` §3.3 : réfuté, 11/24) ; reste à le faire
   relire par la session sim. Ancien énoncé : la roche inventée en dur, sans nom dans le modèle (`catalogue`, une fonction à part),
   ajoutée aux trois milieux pour ces runs seulement ; dans `Sortie`, par matériau : coups et éclats au
   percuteur de pierre ≥ 0,3 kg, premier éclat gardé, éclats gardés ; un exemple `c8a_j1` (modèle et 20 N-H
   sur 8 graines × 3 milieux, point central) et le verdict des points 1 à 4 de `J1.md` §3.3 ; l'envoyer à
   la session sim avant le commit ;
2. ~~pas 9~~ **fait** (2026-11-28) : identique au bit entre la VM et la Pi (§2 quinquies) ;
3. **le banc** (`banc_j1 4 8 9125 tout`, sur la Pi, lancé par la session sim le 2026-11-28 à 4 h 32 UTC, commit `4bfdc11`) ; puis le classement : l'utilisateur range sa
   part des fiches (`out/j1/fiches.md`), l'agent `classeur` range tout, κ ; enfin le rapport de J1.

## 2 septies. C8a codé (2026-11-27, avant la run)
- `catalogue::inventee()` : la roche de `J1.md` §3.3 (MatId 11, aucun nom, aucune source), ajoutée aux
  trois milieux par l'exemple `c8a_j1` seulement.
- `Sortie::taille`, par roche : coups de percuteur de pierre sur un bloc à talon, lourds (≥ 0,3 kg) et
  légers, et ceux qui détachent un éclat ; premier éclat gardé (jour, rang d'essai) ; éclats gardés
  (chaque fois qu'un humain en garde un pour un besoin) ; éclats portés à la fin. Un éclat est un objet
  né d'un essai, d'une roche. Le relevé ne change aucun bit : `comparaison_j1` redonne les empreintes du
  pas 9 (`5ac1947dbbbf5f60`, `9b62aaf8a1df0b91`).
- `harnais::executer_avec` : `executer` avec une liste de témoins donnée (ici les 20 N-H).

**Prédiction de la session web, écrite avant la run** (ce ne sont pas les mots de l'utilisateur) :
- **point 3 ex æquo par construction** : au talon favorable, tout coup lourd détache un éclat sur le
  silex (table de vacuité, 1,00) ; sur la roche inventée aussi. Les parts valent 1,00 et 1,00 sur toutes
  les graines de forêt et de côte. Avec la règle écrite (un ex æquo ne fait pas tenir un point), C8a
  serait réfuté sans rien apprendre. L'écart d'énergie (× 0,32) ne se voit qu'aux percuteurs légers ;
- points 1 et 2 : la roche inventée gardée la première sur la moitié aux deux tiers des graines (pile ou
  face, un peu penché vers elle par les percuteurs légers) ;
- point 4 : 8/8 en steppe (seule roche qui donne un éclat).
- **Limite** : L10 (la chauffe du silex) s'applique à toute roche qui a une ténacité ; la roche inventée
  hérite donc de la loi de chauffe du silex. Sans effet attendu sur C8a (talon favorable, tout réussit).
- **Décision de l'utilisateur (2026-11-27, avant la run)** : le point 3 se juge aux percuteurs de pierre
  de moins de 0,3 kg (`J1.md` §3.3). Prédiction : la roche inventée y est plus haute sur toutes les
  graines de forêt et de côte où les deux ont reçu des coups légers.

## 3. Les valeurs du point central à écrire avant toute run
Le plan des constantes (`J1-nuls.md` §4) laisse quatre centres « à fixer avec la loi » : le temps hors
subsistance (entre ≈ 18 h/sem, Aché, et ≈ 30 h/sem, Agta), la fidélité d'une transmission, la vitesse
d'apprentissage d'un geste, l'abondance des matières par milieu. Ils s'écrivent dans `J1-nuls.md`
(version 2.2, datée) au pas 6, avant la première run, avec leur raison ; aucun ne se règle après avoir vu
une run.

**Le point central de la v1 et les bouts (accord de la session sim, 2026-11-27, écrit avant la run)** :
- les six constantes continues « aux deux bouts » prennent au centre leur **moyenne géométrique** :
  émoussé 10 µm, tranchant d'éclat 2,2 µm, bord de galet 1 mm, exposant du talon k = 2,5, exposition au
  feu 0,35 ; la pression de vapeur prend 0,75 kPa, **moyenne arithmétique**, faute de mieux (un bout vaut
  0, sans moyenne géométrique) ;
- les deux discrètes : au centre, **talon favorable** et **surchauffe au bord** ; les deux autres bouts
  (talon défavorable, silex gâté) ne tournent que sur **les runs du modèle** (24 par bout) ;
- **condition** : si, sur les runs du modèle, un critère à verdict (C6, C7, C8a, C9) change de valeur
  entre le centre et un bout discret au-delà de son bruit entre graines, les témoins de ce bout sont
  lancés à leur tour, et ce critère reste sans verdict jusque-là. À surveiller surtout pour C8a (le
  matériau inventé peut dépendre du talon ou de k).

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

## 2 octies. Le balayage C9 (2026-11-28)
`crates/matiere/examples/c9_balayage.rs` : 40 grandeurs (les entrées des lois L1-L4, L6-L12, plages qui
débordent les domaines), pas de 1 %, puis de 0,1 % autour d'une variation suspecte (`J1.md` §3.1).
**Prédiction de la session web, écrite avant de le lancer** : aucun saut. Les lois sont des formules
continues, des interpolations (L10) et des rampes bornées (L11, L12) ; les bords de domaine ne changent
que le drapeau « hors domaine ». La prédiction de `J1.md` §3.1 (« un saut à la première version ») est
l'autre bout.

**Résultat** (commit de ce paragraphe ; `out/j1/c9.txt`, hors git) : **46 grandeurs, aucune variation
suspecte, aucun saut.** Le détecteur est contrôlé avant les lois : une marche donne un saut ; une rampe
raide (sur 0,3 %) est suspecte mais n'est pas un saut ; un coude et une rampe bornée ne sont rien.
Limite : chaque entrée est balayée seule, les autres à une valeur typique (coupes à une dimension).
