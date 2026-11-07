# VEN — qui sent l'autre d'abord : le vent

Ouvert le 2026-11-06 depuis CAP 3.3, correction (2) (`CAP.md`). Conception validée par
l'utilisateur le 2026-11-06 (`../CONTEXTE.md`), humains compris ; GRP-1c d'abord.

## Lecture (référence : le réel, `../SOURCES.md` « Loup et proie : qui voit l'autre d'abord »)

- Le code : un troupeau repère **toute** menace (meute ou humain) dans un disque fixe
  (`Species::flee_radius` : cerf 0,7 km, renne 0,6, aurochs 0,4, gazelle 1,0), de jour comme de
  nuit, sous tout vent (`fauna.rs:1410`). Une meute ne prend pour proie que ce qui est dans son
  disque d'odorat, 0,4 km (`PACK_SMELL_TILES`, `fauna.rs:2161`).
- Conséquence : 0,7 > 0,4, **la proie voit toujours la première**. Une meute n'acquiert une proie
  fraîche que par accident (troupeau qui arrive sur elle) ; d'où ~7 rencontres par meute et par
  an au lieu d'une douzaine par prise (CAP.md, correction (1)).
- Le réel : l'odorat porte **dans le sens du vent**. Un loup sent un orignal à ~275 m à bon vent
  (Mech 1966) ; la proie qui a le prédateur sous le vent ne le sent pas, et ne le voit qu'à portée
  de vue. Qui détecte l'autre d'abord dépend donc du vent du jour et de l'angle d'approche — c'est
  un tirage de la nature, pas un réglage.
- Le monde n'a qu'un **vent dominant** de worldgen (`wind.rs`, fonction de la latitude seule,
  sans variation dans le temps). Pas de vent du jour.

Classement : **modèle** (perception parfaite et isotrope), en amont de toute la chasse.

## Conception proposée

### VEN-1 — le vent du jour (observation seule, rien ne s'en sert encore)
- `sim::weather::wind(seed, jour, position) -> (direction, force)`, fonction pure de la seed :
  la direction dominante de worldgen, plus un **écart persistant** tiré jour après jour (marche
  aléatoire amortie, d'une persistance de quelques jours, comme les situations météo), plus des
  **jours calmes**. Uniforme dans l'espace à cette échelle (une scène fait ≤ 40 km).
- Chiffres à sourcer avant d'écrire (`sourceur`) : part du temps où le vent souffle du secteur
  dominant aux latitudes moyennes, persistance d'une direction (jours), fréquence des calmes.
- Test : la distribution des directions sur 10 ans suit le dominant ; déterminisme bit à bit.
- Visible : une colonne « vent » dans `cap_nature` et `longue` ; une flèche dans le client
  plus tard.

### VEN-2 — la détection selon le vent (le changement mesuré)
- Chaque espèce garde **deux portées** : l'odorat, sous le vent de la cible (le cerf : sa
  portée actuelle, 0,7 km ; le loup : 0,27-0,4 km), et la **vue/ouïe**, dans toutes les
  directions (à sourcer : cerf et loup en forêt ; ~200 m en forêt d'après GRP).
- Portée effective vers une cible : la vue, ou l'odorat si la cible est au vent (dans un cône
  autour de la direction d'où vient le vent), la plus grande des deux. Un jour calme : la vue
  seule. **La forme du cône (demi-angle) est un choix non sourcé** : à dire comme tel.
- S'applique **à toutes les menaces**, meutes et humains (la nature reste la nature : une biche
  ne sent pas mieux un loup qu'un homme sous le même vent). Les humains ne choisissent pas encore
  leur angle d'approche : ils subissent le vent au hasard ; approcher sous le vent est une
  technique qui devra s'apprendre (plus tard, par la culture, jamais posée).
- La meute non plus ne choisit pas son approche dans VEN-2 (le loup réel chasse souvent vent de
  face : ce serait VEN-3, un comportement, mesuré à part).

### Prédictions (à écrire en détail avant le code, même régime que GRP-1b)
- Acquisitions **fraîches** des meutes ×2 au moins ; issue des rencontres dans 8-33 % (réel) ;
  loups vivants à l'an 1 sur plus de seeds qu'après GRP-1b (1/4).
- Prises humaines en hausse (les humains sont détectés à 0,7 km seulement s'ils sont au vent) :
  voisin à surveiller, `longue` 42 tempéré.
- Réfuterait : acquisitions fraîches inchangées (la portée de vue, pas le vent, domine) ;
  gibier effondré (prédation sans frein).

## Ce que j'ai pu manquer
- Nuit et jour : la vue la nuit est presque nulle, l'odorat non ; le modèle de VEN-2 n'en tient
  pas compte (piste VEN-4).
- La portée de vue dépend du biome (forêt contre steppe) ; une seule valeur par espèce la fige.
- Le défaut de dissolution de GRP-1b (bête seule effacée sous `HERD_MIN`, `GRP.md`) est en amont
  et biaise toute mesure d'effectifs : à corriger avant ou à part.

## VEN-1 — réalisé (observation seule)

Sources maigres (`../SOURCES.md` « Vent et portées ») : seuls les calmes sont sourcés (~6 %).
Choix non sourcés, dits comme tels dans le code (`weather.rs`) : persistance d'une direction
3 jours (processus AR(1), ρ = e^(−1/3)), écart-type de la direction 60° autour du dominant.
Le vent est une fonction pure de la seed et du jour (aucun état, rien à sauvegarder). Test
`le_vent_du_jour_suit_le_dominant_et_persiste` (10 ans : calmes, moyenne, autocorrélation,
écart-type). Rien ne s'en sert encore : les bancs doivent être identiques au bit près.

**Pourquoi les choix non sourcés pèsent peu** : la meute erre à cap aléatoire et les proies sont
partout autour d'elle ; l'angle d'approche relatif au vent est donc déjà uniforme, quel que soit
le vent. Persistance et dispersion ne comptent que pour ce qui est fixe dans le paysage (un camp,
un domaine vital) — à vérifier par une variante (vent constant) si VEN-2 bouge.

## VEN-2 — conception détaillée et prédictions (écrites avant le code)

- **Odorat** (portée de l'espèce, inchangée : cerf 0,7 km, renne 0,6, aurochs 0,4, gazelle 1,0 ;
  loup 0,4) : ne porte que si la cible est **au vent** de l'observateur, dans un cône de demi-angle
  45° autour de la direction d'où vient le vent. Un jour calme : pas d'odorat. **Demi-angle 45° :
  choix non sourcé** (non trouvé).
- **Vue et ouïe** : dans toutes les directions, bornées par le couvert du lieu de l'observateur.
  Forêts (tempérée, tropicale, taïga) : 200 m (`GROUP_CONTACT_TILES`, portée de perception en
  forêt, Pays et al.) ; milieu ouvert : pas de borne propre (la portée de l'espèce, comme
  aujourd'hui). Donc **en milieu ouvert rien ne change** ; le vent compte sous le couvert, comme
  le dit le réel (distance de fuite plus courte en végétation dense, Wildlife Biology 2004).
- Toutes les menaces (meutes et humains) passent par la même règle. Les humains ne perçoivent pas
  le gibier autrement qu'aujourd'hui.

Prédictions (Pi, grande scène boîte, forêt, j135, 1 an, 4 seeds ; témoin GRP-1c sur la Pi) :
- acquisitions **fraîches** (`acq_fresh`) ×2 au moins sur 4 seeds ; réfutée sous ×1,3 ;
- succès par attaque inchangé (8-33 %, il ne dépend pas de la détection) ;
- loups vivants à j180 sur plus de seeds que le témoin ; si non, la détection n'était pas le
  goulot (dire lequel) ;
- têtes du carré : pas d'effondrement (≥ 70 % du témoin) ;
- `longue` 42 tempéré 1 an : prises humaines (têtes chassées) en hausse, ×1,1 à ×2 ; réfutée si en
  baisse (les humains seraient vus plus tôt, ce qui contredirait la conception).

### VEN-2 — tests rouges et code (2026-11-06)

Tests rouges vus échouer sur leur seconde moitié (la menace / la proie **sous le vent** était
perçue) : `en_foret_un_troupeau_ne_sent_que_la_menace_au_vent` (menace à 500 m),
`en_foret_une_meute_ne_sent_que_la_proie_au_vent` (proie à 300 m). Code : `fauna::perceives`,
`sight_tiles`, `SCENT_CONE_COS` ; `weather::wind_toward` (l'écart du jour se tire une fois par
tour). Suite : 319 verts, rouges connus `les_curieux…` et `un_territoire…` (inchangés).

### VEN-2 — mesure (Pi, `out/bin/ven2/` = `38d8ca3`, `out/ven2/`, 2026-11-07)

Grande scène boîte, forêt, j135, 1 an, 4 seeds. Témoin `grp1c` (`0473a2d`, Pi) → `ven2` :

| seed | acq. fraîches | acq. essoufflées | attaques | prises | succès | loups j90/180/360 | têtes totales | carré fin (têtes/km²) |
|---|---|---|---|---|---|---|---|---|
| 42 | 126 → 2 602 | 281 → 49 | 407 → 2 651 | 42 → 544 | 10 → 21 % | 8,5/0/0 → 35/30/26 | 14 817 → 14 228 (−4,0 %) | 13,1 → 12,7 |
| 7 | 273 → 2 961 | 57 → 9 | 330 → 2 970 | 30 → 474 | 9 → 16 % | 7,7/0/0 → 24/22/35 | 14 369 → 13 756 (−4,3 %) | 12,9 → 12,5 |
| 1337 | 119 → 2 231 | 1 240 → 425 | 1 359 → 2 656 | 247 → 513 | 18 → 19 % | 22/10/7,6 → 37/29/23 | 11 409 → 11 150 (−2,3 %) | 10,2 → 10,1 |
| 2024 | 411 → 2 781 | 37 → 15 | 448 → 2 796 | 24 → 443 | 5 → 16 % | 7,1/0/0 → 24/22/34 | 13 674 → 13 061 (−4,5 %) | 12,2 → 11,7 |

Deux compteurs : Δ têtes = Σ flux à ±2 partout.

- Acquisitions fraîches ×2 au moins : **tenue**, ×7 à ×23.
- Succès par attaque dans 8-33 % : **tenu** (16-21 %) ; il **monte** sur 42, 7, 2024 (5-10 → 16-21 %),
  contre la prédiction « inchangé » : une attaque sur une proie fraîche ne réussit pas moins ici,
  et le partage frais/essoufflé a basculé. À relire : `attack_success` ne dépend que de la meute
  et de l'espèce ; la hausse vient-elle de meutes plus grosses (plus de loups) ? Non vérifié.
- Loups vivants à j180 : **tenue**, 4 seeds sur 4 (contre 1) ; 23 à 35 loups à l'an 1 sur
  1 024 km², 0,02-0,03 /km² (réel : ≤ 0,05).
- Têtes ≥ 70 % du témoin : **tenue** (95-98 %).
- **Validation contre le réel, non visée** : ~440-540 prises par an pour ~25-35 loups, soit
  ~15-20 cerfs par loup et par an — l'ordre de grandeur réel (~18, `CAP.md`), sans qu'aucune
  constante n'ait été réglée vers lui.
- `longue` 42 tempéré : gibier en fin d'an 427 têtes (`grp1c` 206, perturbé par l'abandon du
  jour 60) ; prises humaines : attendre `out/longue4/` (4 seeds × 3 variantes).

### `longue` tempéré, 1 an, 4 seeds (Pi, `out/longue4/` ; seed 42 dans `out/{grp1b,grp1c,ven2}/`)

| seed | têtes chassées par les humains (grp1b / grp1c / ven2) | gibier en fin d'an | abandons (têtes) | loups en fin d'an |
|---|---|---|---|---|
| 42 | 272 / 226 / **396** | 471 / 206 / 427 | 119 / 630 / 129 | 34 / 30 / 26 |
| 7 | 100 / 120 / **120** | 375 / 300 / 300 | 331 / 426 / 426 | 5,4 / 1,5 / 1,5 |
| 1337 | 234 / 239 / **357** | 151 / 158 / 81 | 228 / 71 / 208 | 4,4 / 5,4 / 0 |
| 2024 | 86 / 119 / **118** | 753 / 604 / 300 | 150 / 105 / 373 | 6,4 / 7,0 / 8,3 |

- Prises humaines en hausse ×1,1-×2 : **tenue sur 42 (×1,75) et 1337 (×1,49)**, **nulle sur 7 et
  2024** (×1,00 et ×0,99). Sur 7, la run `ven2` est **identique** à `grp1c` (mêmes chiffres partout) :
  aucune perception n'y a changé, donc aucune rencontre sous couvert forestier — cohérent avec un
  foyer en milieu ouvert, où VEN-2 ne change rien par construction (non vérifié sur la carte).
  Pas de baisse : la prédiction n'est réfutée nulle part.
- Le gibier autour des humains n'a pas de sens commun sur 4 seeds (règle 7) : il est dominé, à un
  an, par les dérives du camp et les abandons d'un coup (jusqu'à 630 têtes). Pas de conclusion.
- 1337 `ven2` : loups éteints en fin d'an, gibier 158 → 81 ; un seul tirage.

## Débat (2026-11-07, contre-lecture, `contradicteur`)

1. Le banc ne sépare pas le vent de la borne de vue à 200 m (qui, seule, ôte à la proie son avance)
   → **retenu** : variante `calme` (borne, jamais d'odorat), 4 seeds, prédiction ci-dessous.
2. Hors forêt rien ne change (vue infinie ⇒ portée de l'espèce isotrope) : en steppe et toundra la
   proie voit toujours avant le loup, sous tout vent → **retenu comme question de vision** (voir
   la réponse à l'utilisateur) ; pas de banc steppe : `grp1c` et `ven2` y sont identiques par
   construction.
3. 200 m vient de la portée de contact entre groupes, pas d'une distance de détection d'un
   prédateur ; elle règle aussi la fusion ; la borne ne se lit qu'au biome de l'observateur
   (lisière inversée) ; pas de nuit → **retenu** : constante propre et sourcée à créer (VEN-3),
   sensibilité 100/300 m sans toucher la fusion ; lisière et nuit notées.
4. Succès 5-10 → 16-21 % non expliqué → **déjà expliqué** (taille de meute pondérée 3,3-3,7 →
   5,1-7,7, plateau à 4 loups), ajouté plus haut.
5. Un an montre une phase, pas un cycle ; « 15-20 cerfs par loup » lu pendant une montée → **retenu**
   : la validation se refait sur 3-5 ans sans humains (clôture de CAP 3.3), minimum et médiane.
6. GRP-1c : (a) une prise sur un reste de 0,3 tête compte une prise entière → **retenu, mineur** :
   compter Σ têtes des `Kill` contre `kills` ; (b) une bête seule met bas seule → **écarté** : le
   modèle est en espérance (la fécondité par adulte inclut le sexe-ratio), une biche seule pleine
   met bas ; la remise à une tête met à l'échelle ce qu'elle portait déjà.
7. Humains vus à 200 m, leur propre perception du gibier inchangée → **retenu** : voisin à lire
   (portée de perception des chasseurs) ; biome des foyers 7 et 2024 à vérifier.
8. 42 « réfutée de justesse », explication venue après → **retenu** : ventiler `dissolved`.

### Variante `calme` — prédiction (écrite avant)
Même banc que VEN-2, `wind = None` partout (borne de vue seule, pas d'odorat en forêt). Si les
acquisitions fraîches y montent de ×5 ou plus contre `grp1c` sur 4 seeds, c'est la borne qui porte
l'effet, et le vent n'ajoute que l'anticorrélation. Si elles restent sous ×2, c'est le vent.
Attendu (déduit des surfaces : proie 31 %, meute 44 % de l'ancienne détection avec le cône ;
avec la borne seule, les deux à 200 m) : fraîches ×3 à ×10, entre les deux — la borne porte une
grande part, l'odorat de la meute au vent le reste.

### Voisin relevé (point 7) : la vue du chasseur humain
`brain.rs:65` `HERD_SIGHT_TILES` = 2 km (× la lumière du jour) : un humain repère du gibier à 2 km,
**forêt comprise** (« une bête de plusieurs centaines de kilos dans un paysage ouvert »). Depuis
VEN-2, en forêt, le cerf ne voit l'humain qu'à 200 m quand il n'est pas au vent, mais l'humain voit
le cerf à 2 km : l'asymétrie qu'on vient de corriger pour le loup est posée pour l'humain, à
l'avantage du chasseur. Le couvert doit borner la vue de tous (la nature reste la nature) →
proposé dans VEN-3 avec la constante sourcée.

### Sensibilité au demi-angle du cône (Pi, branches `ven2-cone30`/`ven2-cone60`, `out/cone/`)

Même banc. `ven2` (45°) → 30° / 60° : acquisitions fraîches 2 231-2 961 → 1 934-2 723 (30°) et
2 239-3 013 (60°) ; prises 443-544 → 405-538 / 463-562 ; loups vivants à l'an 1 sur 4 seeds sur 4
dans les deux ; têtes à ±1 %. **Le choix non sourcé du cône pèse ~±10 %** : il ne porte pas la
conclusion. Ce qui la porte est soit l'odorat au vent lui-même, soit la borne de vue — la variante
`calme` tranche.

### Variante `calme` — mesure (Pi, branche `ven2-calme`, `out/calme/`)

Borne de vue seule (jamais d'odorat), contre `grp1c` ; `ven2` rappelé :

| seed | acq. fraîches grp1c → calme (ven2) | prises grp1c → calme (ven2) | loups j180 / j360 calme (ven2) |
|---|---|---|---|
| 42 | 126 → 698 (2 602) | 42 → 121 (544) | 1,2 / 0 (30 / 26) |
| 7 | 273 → 1 206 (2 961) | 30 → 176 (474) | 6,1 / 4,0 (22 / 35) |
| 1337 | 119 → 572 (2 231) | 247 → 173 (513) | 8,7 / 5,3 (29 / 23) |
| 2024 | 411 → 1 341 (2 781) | 24 → 122 (443) | 11 / 0 (22 / 34) |

- Prédiction ×3 à ×10 : **tenue** (×3,3 à ×5,5). La borne de vue seule rend à la meute une partie
  des rencontres ; l'odorat au vent les **double à quadruple** encore (×2,2 à ×3,9 de `calme` à
  `ven2`) et c'est lui qui fait vivre les loups l'année : 2 seeds sur 4 à j360 sans odorat, 4 sur 4
  avec.
- Point 1 du débat : **les deux leviers comptent**, le vent le plus. La conclusion de VEN-2 tient,
  avec cette répartition.

### Le vent en terrain ouvert (question de l'utilisateur, 2026-11-07)
Sources (`../SOURCES.md` « Chasse en terrain ouvert et vent ») : rien de chiffré sur qui voit
l'autre d'abord en terrain ouvert chez le loup ; le lion de Schaller ne choisit pas le vent ; un
fort vent semblerait aider le chasseur (bruit, odeurs brouillées), non lu. **Aucun chiffre ne
justifie de changer le modèle en terrain ouvert** : il reste tel quel. Piste distincte, à part :
la poursuite en terrain découvert (le loup réel teste un troupeau qui l'a vu ; ici, une proie qui
voit la meute détale de 2 km et la rencontre s'arrête).

## VEN-3 — la vue sous couvert, pour tous (validé le 2026-11-07)

En trois changements séparés (règle 4) :
- **VEN-3a** (refactor, neutre) : `COVER_SIGHT_TILES` propre à la détection, distinct de
  `GROUP_CONTACT_TILES` (fusion), même valeur 200 m. Neutre par construction (même constante,
  même usage).
- **VEN-3b** : le chasseur humain repère le gibier à `HERD_SIGHT_TILES` (2 km × la lumière),
  **borné par le couvert de sa tuile** (`fauna::sight_tiles`), comme le cerf et le loup. Mesuré
  en `longue` 4 seeds contre `ven2`.
- **VEN-3c** : la valeur. Sources maigres (loup : leurre vu à ~70 m ; fuites à 40-65 m) : variantes
  100 / 200 / 300 m sur la grande scène, sans toucher la fusion ; on ne retient une valeur que si
  la conclusion (loups vivants, prises par loup) en dépend.

### VEN-3b — test rouge et prédictions (écrites avant la mesure)
Test rouge `sous_le_couvert_le_chasseur_ne_voit_pas_a_cinq_cents_metres` (un adulte en forêt à
midi, un troupeau à 500 m qui ne le sent pas) : avant, le troupeau était repéré
(`mem.game` rempli) ; après, non. Code : `AgentCtx::cover_sight`, `brain::nearest_herd` borné.

Prédictions (`longue` tempéré 1 an, 4 seeds, Pi, contre `ven2`) :
- têtes chassées **en baisse de 10 à 60 %** sur 42 et 1337 (les seeds où VEN-2 a joué) ; les pistes
  (`Track`) compensent une part — réfutée si elles montent ;
- 7 et 2024 : à ±5 % (foyers en milieu ouvert, d'après VEN-2), identiques si aucun chasseur ne se
  tient jamais en forêt ;
- pas de mort de faim nouvelle à un an (morts `ven2` : 0, 0, 1, 0).

### VEN-3b — voisins dans la suite (2026-11-07)
- Trois tests posaient un troupeau « à vue » à 600 m ou 1,5 km d'un humain de la seed 5, dont le
  foyer est en forêt : prémisse de scène, le troupeau est rapproché à 160 m de l'humain (les tests
  portent sur la mémoire et les scores, pas la portée).
- `la_chasse_nourrit_mieux_que_la_cueillette` (30 jours d'affamés au foyer, 4 seeds) : têtes prises
  1, 7, 2, 10 → **0, 7, 0, 10** ; il demande ≥ 3 seeds avec une prise : **rouge**, laissé tel quel
  (le seuil n'est pas réglé pour passer). Les deux seeds forestières ne prennent plus rien en un
  mois. **Question ouverte** : le réel des chasseurs de forêt passe par le pistage (et les chiens,
  les filets) ; ici le pistage ne lit une piste qu'à 15 m. Le gibier de forêt est-il devenu
  introuvable pour les humains ? La `longue` sur 4 seeds le dira à l'échelle d'un an.
- Suite : 319 verts, rouges `les_curieux…`, `un_territoire…`, `la_chasse_nourrit…`.

### VEN-3b — mesure (`longue` tempéré 1 an, 4 seeds, Pi, `out/bin/ven3b/` = `4fb201c`, `out/ven3b/`)

| seed | têtes chassées ven2 → ven3b | chemin des foyers (km/an) | foyer → départ (km) | morts | gibier en fin d'an |
|---|---|---|---|---|---|
| 42 | 396 → **67** (−83 %) | 441 → 133 | 12,4 → 4,1 | 0 → 1 | 427 → 616 |
| 7 | 120 → 120 (identique) | 885 → 885 | 12,1 → 12,1 | 0 → 0 | 300 → 300 |
| 1337 | 357 → **73** (−80 %) | 338 → 59 | 43,3 → 3,1 | 1 → 0 | 81 → 343 |
| 2024 | 118 → 102 (−14 %) | 819 → 667 | 20,6 → 6,3 | 0 → 1 | 300 → 656 |

- Baisse de 10 à 60 % sur 42 et 1337 : **réfutée par excès** (−80 à −83 %, sous les niveaux d'avant
  VEN-2 : `grp1c` 226 et 239).
- 7 identique : **tenue** (foyer en milieu ouvert). 2024 : −14 %, hors de ±5 % — une part de forêt.
- Aucune mort de faim : la cueillette compense. **Voisin** : les foyers bougent 3 à 6 fois moins
  (chemin 59-133 km/an au lieu de 338-441) — la chasse menait les déménagements.
- Lecture : en forêt, le chasseur humain ne trouve presque plus de gibier ; ni le pistage (piste lue à
  15 m) ni la quête ne compensent la vue perdue. Question de vision posée à l'utilisateur
  (2026-11-07) : est-ce le bon sens, ou faut-il un pistage plus réaliste (chantier à part) ?

### VEN-3b — comparaison au réel (sources : `humain/alimentation/SOURCES.md` « Rendements de la chasse »)

Viande chassée par personne et par jour (`kcal_chasse_j` / pop / 1 200 kcal par kg ; `longue` 1 an) :

| seed | milieu (d'après VEN-2) | ven2 | ven3b | réel |
|---|---|---|---|---|
| 42 | forêt | 1,35 kg | **0,23 kg** | Cree (forêt boréale) 0,40 kg par adulte |
| 1337 | forêt | 1,27 kg | **0,25 kg** | idem |
| 7 | ouvert | 2,40 kg | 2,40 kg | Hadza (savane) 0,7 kg |
| 2024 | surtout ouvert | 2,25 kg | 2,05 kg | idem |

- En forêt, VEN-3b ramène la viande **dans l'ordre de grandeur réel** (0,23-0,25 kg contre 0,40 chez
  les Cree), un peu en dessous ; VEN-2 seul la portait à 3 fois le réel.
- En milieu ouvert, la viande est **3 fois le réel** (2,0-2,4 kg contre 0,7 chez les Hadza), avant
  comme après — non lié au vent : un défaut à part (taille des proies ? l'aurochs de 700 kg sur 7 ?
  consommation contre prises ?), à lire.
- `la_chasse_nourrit…` (0 prise en 30 jours pour 20 affamés en forêt) reste plus bas que le réel
  (Hadza : un gros animal pour ~30 jours de chasseur, soit ~20 prises attendues pour 600 jours-
  chasseur en savane) — mais une scène de 30 jours, deux seeds, en forêt et non en savane.
- **Conclusion** : le pistage n'est pas le plus urgent ; l'écart le plus grand au réel est la
  chasse **trop** productive en milieu ouvert. Sources de seconde main, une année, 4 seeds.
