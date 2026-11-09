# CHA-5 — le gibier perçu suit la nature, pas l'histoire de la boîte

Ouvert le 2026-11-01 depuis la lecture de « suivre le gibier » (MAR.md, section CHA-5 : la
bande ne vide pas son pays ; le gibier n'existe que dans le périmètre de 8 km autour des
humains, et ce périmètre reste coincé en bas sur 5 runs sur 8).

**Décision de l'utilisateur (2026-11-01)** : la faune d'abord. Le gibier qu'un humain perçoit
doit suivre le climat et la surface (règle 10, « la nature reste la nature »), pas l'histoire
de la zone simulée autour de lui. Voisin : D9 (CODE.md §2, immigration placée près d'un humain).

## Lecture du code (`main` 3c42b52)

- Densité naturelle du modèle : chaque maille de 2 km produit un fourrage fixé par son biome
  (`Rangeland::production`, kg/jour) ; la natalité équilibre la mortalité quand la demande
  (têtes × ration) égale la production (`zone_satiation`). La capacité d'une maille est donc
  production / ration : c'est la référence « nature » interne au modèle.
- Le périmètre : un troupeau ne peut pas faire un pas qui l'éloigne au-delà de 8 km de tout
  humain (bord à flux nul, `crosses_perimeter`) ; abandonné au-delà de 16 km ; immigration
  d'un troupeau de 25 têtes avec une chance de 0,15 par jour, autour d'un humain tiré au
  hasard, si aucun troupeau à 3 km et biomasse ≥ 40 ; meutes de même, autour d'un troupeau
  (0,06 par jour).
- Le bord à flux nul suppose « dehors, la même densité qu'ici » : un effondrement de la
  boîte vaut effondrement du pays.

## Instrument (observation seule)

`Sim::fauna_flows` (`fauna::FaunaFlows`) : croît (naissances − mortalité de fond, fissions
remises), prises demandées par les meutes et par les humains, têtes réellement ôtées, restes
dissous sous `HERD_MIN`, abandonnés, immigrés, prédateurs immigrés. Banc `longue` :
`<out>.faune.csv` par jour, avec les mailles du périmètre, la production et la demande de
fourrage qui s'y trouvent (occupation = demande / production, 1 = capacité), la satiété
moyenne pondérée par les têtes, les têtes à 4,5 et 10 km du camp principal.
Identité de la trajectoire : `longue` seed 42 tempéré, 1 an, binaire `main` contre
instrumenté (`out/cha5/id_*`).

## Témoin — prédictions (écrites avant la mesure)

Banc : `longue` 5 ans, 4 seeds × 2 scènes, départ jour 135, `main` + instrument. Régime : une
bande de départ, la scène d'acceptation ; statistiques des ans 3 à 5.

- **P1 bilan** : tetes(j) − tetes(j−1) = croît − ôté − dissous − abandonnés + immigrés, à
  1 % près des flux cumulés, sur 8/8. Sinon il manque un flux : on le trouve avant de lire
  quoi que ce soit.
- **P2 deux régimes** : sur ≥ 3/8 runs, occupation < 0,1 (« en bas ») ; sur les autres > 0,4.
  Réfutée si toutes les occupations sont dans une même bande.
- **P3 la cause du bas** : sur les runs en bas, la prédation pèse ≥ 3 fois la chasse humaine,
  et l'immigration fait ≥ 50 % des entrées brutes (croît + immigrés) : la boîte vit
  d'immigration, pas de reproduction. Réfutée si l'occupation basse va avec une satiété basse
  (< 0,5 : le pays est pauvre, pas la boîte piégée).
- **P4** : la chasse humaine fait < 5 % des sorties de têtes sur 8/8 (l'épuisement par la
  chasse est exclu).
- **Seuil de décision** : P2 et P3 tenues → le défaut est le piège de la boîte fermée ; on
  propose à l'utilisateur la forme de l'échange au bord (avant tout code). P3 réfutée par la
  satiété → le pays est pauvre là où vit la bande, et la question revient côté humains (suivre
  le gibier, chasser sans faim).

**Amendement de P2, avant le témoin** (vu au contrôle d'identité, seed 42 tempéré, jour 1) :
le périmètre initial (82 mailles, 328 km²) produit 52 000 kg de fourrage par jour pour une
demande de 1 663 kg : **l'état initial occupe 3 % de la capacité** (554 têtes pour ~17 000 cerfs
possibles, ~52 par km²). Les seuils de P2 étaient posés sans cette échelle. P2 révisée : en bas
= occupation < 0,05 (sous l'état initial), en haut > 0,15. Bilan de l'instrument sur 74 jours :
résidu 2,7 têtes pour 646 têtes de flux (0,4 %), P1 tient en vue.

## Témoin — mesuré (`longue` 5 ans × 8, binaire `longue-instr` = f255a73, départ j135 ; ans 3 à 5)

Sorties : `out/cha5/t5_<scène>_<seed>.csv.faune.csv`. Têtes : médiane ; /km² sur l'aire du
périmètre ; p/P = têtes par prédateur ; flux cumulés sur les trois ans ; imm % = immigrés /
(immigrés + croît) ; ch % = chasse humaine / sorties (ôté + dissous + abandonnés).

| run | résidu % | occupation | têtes | /km² | prédateurs | p/P | satiété | croît | immigrés | imm % | prédation | chasse | ch % | abandonnés |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| f1337 | 0,6 | 0,209 | 1 317 | 4,57 | 16,3 | 96 | 0,62 | 3 433 | 625 | 15 | 871 | 486 | 25,6 | 520 |
| f2024 | 0,3 | 0,001 | 78 | 0,08 | 14,6 | 6 | 0,81 | 746 | 3 525 | 83 | 630 | 200 | 4,3 | 3 793 |
| f42 | 0,2 | 0,051 | 855 | 3,09 | 19,4 | 45 | 0,87 | 6 776 | 2 225 | 25 | 1 011 | 58 | 0,6 | 8 320 |
| f7 | 0,3 | 0,004 | 55 | 0,14 | 8,4 | 12 | 0,78 | 1 023 | 3 225 | 76 | 361 | 57 | 1,3 | 3 819 |
| t1337 | 0,4 | 0,024 | 288 | 0,83 | 8,4 | 43 | 0,87 | 2 676 | 1 625 | 38 | 435 | 1 608 | 37,5 | 2 150 |
| t2024 | 0,1 | 0,085 | 4 410 | 9,07 | 30,2 | 143 | 0,77 | 22 565 | 1 200 | 5 | 1 621 | 55 | 0,2 | 21 816 |
| t42 | 0,2 | 0,040 | 1 189 | 2,02 | 19,6 | 72 | 0,81 | 8 655 | 1 250 | 13 | 981 | 1 198 | 18,0 | 4 460 |
| t7 | 0,2 | 0,028 | 119 | 0,33 | 11,3 | 42 | 0,78 | 2 945 | 2 600 | 47 | 524 | 80 | 1,3 | 5 457 |

**Verdicts :**
- **P1 tenue** : résidu du bilan ≤ 0,6 % sur 8/8.
- **P2 réfutée dans sa forme** : pas deux modes, un continuum — 5/8 sous 0,05, une seule run
  au-dessus de 0,15 (f1337), deux entre (f42 0,051, t2024 0,085). Toutes très au-dessous de la
  capacité de fourrage.
- **P3 réfutée** : la prédation ne domine pas (≥ 3 fois la chasse sur 3/5 runs basses
  seulement) ; l'immigration fait ≥ 50 % des entrées sur 2/5. La satiété est haute partout
  (0,62-0,87) : le pays n'est pas pauvre, et les meutes ne piègent pas la boîte.
- **P4 réfutée** : la chasse humaine fait 18 à 38 % des sorties sur 3/8 (t1337, f1337, t42).
  Sur `main`, la chasse pèse donc dans certains pays (≠ la lecture faite sur l'ancien binaire
  `moyenne`).

**Ce qui domine, et que je n'avais pas prédit : l'abandon.** La première sortie de têtes, sur
7/8 runs, est le retrait des troupeaux laissés à plus de 16 km de tout humain
(`FAUNA_ABANDON_TILES`) : 2 à 13 fois la prédation (t2024 21 816 têtes abandonnées pour 1 621
prises par les meutes ; f42 8 320 pour 1 011). Sur t2024, l'abandon avale chaque année ce que
le gibier a fait naître (an 4 : 10 661 abandonnés, 7 147 de croît). t7 : un abandon tous les
dix jours environ, 53 têtes en moyenne. La bande se déplace dans son domaine vital (camp à
1,1 km/jour en moyenne) ; le gibier qu'elle laisse derrière elle **sort de la simulation**, et
celui du pays où elle revient n'est plus que ce que l'immigration (25 têtes, une chance de 0,15
par jour) a remis.

C'est l'écart à la règle 10 sous sa forme la plus nette : le périmètre de simulation décide du
gibier qu'un humain perçoit. Et c'est exactement la plainte de départ de CHA-5 (« la chasse
baisse dans un pays fixe »), avec une autre cause : le pays n'est pas épuisé, il est **effacé**
quand on s'en éloigne.

**Ordres de grandeur réels** (SOURCES.md, de seconde main) : cerf élaphe 12,7 /km² avec loups
(Białowieża) ; wapiti 2-9 ; orignal 2,5 ; renne 0,8-3 ; rapport orignaux / loup 15:1 (anormal)
à 40-50:1. Ici : 0,08 à 9 têtes /km², p/P de 6 à 143. Les runs basses (f2024, f7, t7, t1337)
sont sous toute densité réelle d'ongulés trouvée, sauf le bison et le saïga.

**Ce que j'ai pu manquer** : (1) le régime — une bande de départ, 5 ans ; à deux foyers ou plus
le périmètre est plus large et l'abandon plus rare ; (2) l'abandon peut aussi venir de la
dispersion (un isolé qui part loin emmène le bord et le ramène), pas seulement des levées du
camp — non séparé ; (3) la capacité de fourrage (~52 cerfs /km²) est au-dessus des densités
réelles sans prédateurs (10-35) : si l'on rend au pays sa densité « naturelle », celle du
modèle sans humains n'est pas encore connue.

## Débat (2026-11-01, contre-lecture du témoin, contradicteur Opus)

1. Être la première sortie ne veut pas dire fixer le niveau ; il faut le taux par tête et une
   variante sans abandon. → **Retenu** : taux par tête calculé (abandonnés / an / tête
   médiane : f2024 ~16, f7 ~23, t7 ~15 ; t42 ~1,3, f1337 ~0,1) ; variante de diagnostic
   `FAUNA_ABANDON_TILES` = ∞ (jamais un correctif), prédiction ci-dessous.
2. Deuxième fuite : l'immigration a un plafond par jour, pas par surface (D9). → **Retenu,
   vérifié** sur les CSV (ans 3-5) : arrivées par jour f2024 0,130, f7 0,119, t7 0,096 pour un
   plafond de 0,15 ; f1337 0,023, t2024 0,044. Les runs basses vivent au plafond ; f2024 a le
   plus grand périmètre (1 023 km² contre ~280-590). Écart à la règle 10 distinct de l'abandon.
3. L'abandon peut venir d'isolés, de chasseurs, de fissions qui emmènent le bord puis
   rentrent ; immigrés éphémères ? → **Retenu** : trace de chaque abandon (âge, origine, humain
   le plus proche en clan ou non, distance au foyer le plus proche), `<out>.abandons.csv`.
4. Porte tout ou rien sans délai. → Noté ; à juger avec la trace (âges courts = aller-retour).
5. Occupation et /km² dépendent d'un périmètre qui gonfle. → **Retenu** : on juge sur les têtes
   à 10 km du camp (anneau fixe, 314 km²) : f2024 0,08 /km², f7 0,17, t1337 0,78, t7 1,0, f42
   2,0, t42 2,4, f1337 4,3, t2024 6,9 — même ordre.
6. Régime d'une seule bande. → Noté : la scène à deux foyers avant de généraliser.
- Pièges des options (sommeil + rattrapage : forme close sur un système qui oscille, meutes à
  rattraper aussi, mémoire, réveil par un isolé ; repeuplement à l'arrivée : calibration cachée,
  pays neuf à chaque levée, l'épuisement local disparaît) → à porter dans la question à
  l'utilisateur. Axes proposés : une référence sans humains (densité et p/P par biome) ; un
  champ grossier par maille hors périmètre, intégré pas à pas, qui garde l'histoire ;
  l'immigration proportionnelle à la surface.

## Diagnostics — prédictions (écrites avant)

`longue` 2 ans × 8, départ j135. Binaires : `longue-trace` (instrument de trace, même
trajectoire que `main` — vérifié en comparant aux deux premières années des runs `t5`) et
`longue-sansabandon` (le même + `FAUNA_ABANDON_TILES` = ∞, diagnostic non committé).
- **T1** : sur les runs basses (f2024, f7, t7), ≥ 50 % des têtes abandonnées viennent de
  troupeaux immigrés, âge médian à l'abandon < 90 jours.
- **T2** : l'humain le plus proche au moment de l'abandon est membre d'un clan dans ≥ 70 % des
  abandons (la bande qui se déplace, pas les isolés).
- **S1** : sans abandon, têtes à 10 km du camp (moyenne de l'an 2) ×3 au moins sur les runs
  basses (f2024, f7, t7, t1337) ; dans ±50 % sur f1337 et t2024. Réfutée si < ×1,5 sur 3 des
  4 basses : l'abandon ne fixe pas le niveau.
- Seuil : S1 tenue → l'effacement du gibier hors périmètre est le défaut principal, et la
  question à l'utilisateur porte sur ce que devient le gibier hors de vue. S1 réfutée → c'est
  l'immigration (point 2) qu'on lit d'abord.

## Diagnostics — mesurés (`longue` 2 ans × 8, `longue-trace` = bca63c3 et `longue-sansabandon`)

Identité : `longue-trace` reproduit à l'octet près les deux premières années des runs `t5`
(t42, f7, t2024 comparées).

**S1 tenue sur les runs basses** — têtes à 10 km du camp, moyenne de l'an 2 :

| run | avec abandon | sans abandon | rapport | têtes simulées en fin (avec / sans) | troupeaux | tps 30 j |
|---|---|---|---|---|---|---|
| f2024 | 51 | 1 748 | ×34 | 388 / 17 516 | 10 / 282 | 25,6 / 14,1 |
| f7 | 116 | 1 175 | ×10 | 74 / 44 914 | 3 / 742 | 40,7 / 21,4 |
| t7 | 84 | 3 591 | ×43 | 519 / 43 594 | 12 / 716 | 44,1 / 16,9 |
| t1337 | 54 | 2 357 | ×44 | 154 / 20 399 | 5 / 329 | 55,7 / 24,1 |
| f42 | 367 | 3 869 | ×10,5 | 443 / 17 930 | 8 / 299 | 82,7 / 27,0 |
| f1337 | 223 | 981 | ×4,4 | 528 / 5 027 | 10 / 84 | 36,6 / 31,9 |
| t2024 | 379 | 613 | ×1,6 | 1 449 / 24 810 | 27 / 420 | 36,2 / 29,8 |
| t42 | 1 549 | 452 | ×0,3 | 1 174 / 21 526 | 19 / 353 | 41,5 / 24,8 |

×3 au moins sur les 4 runs basses (×10 à ×44) : **l'effacement du gibier hors périmètre fixe le
niveau du gibier perçu**. La partie « ±50 % sur les runs hautes » est réfutée (f1337 ×4,4,
t2024 ×1,6, t42 ×0,3 : sans abandon, les meutes montent aussi, 10 → 48 sur t42). Sans abandon, la
faune croît sans borne le long du chemin de la bande (5 000 à 45 000 têtes en 2 ans) et le débit
tombe de moitié : l'abandon est une garde de coût, et c'est elle qui décide de ce qu'on voit.

**T1 tenue en partie** : immigrés 55 % (f2024), 60 % (f7), 43 % (t7) des têtes abandonnées ; âge
médian à l'abandon 42, 45, 63 jours. Les fissions font l'essentiel du reste (23-84 %) : le gibier
qui naît près de la bande est effacé à son tour.
**T2 tenue** : l'humain le plus proche est membre d'un clan dans 94-100 % des abandons sur 7/8
(f7 63 %) ; le foyer le plus proche est à moins de 20 km dans 50-93 % — c'est la bande qui
s'éloigne de son gibier, pas des isolés.

**Conclusion du jalon** : le gibier ne s'épuise pas, il est effacé quand la bande s'éloigne de
plus de 16 km, puis remplacé au compte-gouttes par une immigration plafonnée par jour. Deux
écarts à la règle 10, le premier dominant. Question de vision à l'utilisateur : ce que devient
le gibier hors de vue.

**Décision de l'utilisateur (2026-11-01, soir)** : le champ par maille. Hors du périmètre, chaque
maille de 2 km garde un compte de têtes qui évolue chaque jour selon les mêmes lois (fourrage,
prédation) et garde l'histoire (chasse, abandon) ; les troupeaux en redeviennent quand des humains
approchent, et y retournent quand ils s'éloignent.

## Avant le champ : à quelle densité mène la nature du modèle ? (2026-11-01)

Le champ fera évoluer les têtes hors de vue selon les lois du modèle ; sa densité sera donc celle
que ces lois atteignent sans le périmètre. Deux lectures :

1. **Mesuré** (`longue-sansabandon`, fin de l'an 2, têtes ÷ aire du périmètre — minorant, les
   troupeaux laissés derrière sont hors de l'aire) : f42 56 /km², f7 55, f2024 32, t7 94,
   t1337 67, t2024 80 ; satiété 0,58-0,70, **encore au-dessus de l'équilibre (0,5) : la
   croissance continue**. Les meutes (plafond 0,05 /km², celui d'un loup réel) ne freinent pas.
2. **Calculé** (capacité de fourrage = fourrage accessible du biome ÷ ration, `fauna.rs`) :
   forêt tempérée 55 cerfs /km² ; taïga 37 ; toundra 26 rennes ; steppe 23 aurochs ou 274
   gazelles ; prairie 41 aurochs ; savane 740 gazelles ; forêt tropicale 100.

Réel (SOURCES.md, seconde main) : cerf 10-35 /km² sans prédateurs, 12,7 avec loups ; wapiti
2-9 ; renne sauvage 0,8-3 ; bison 0,3-0,5 ; saïga 0,5-0,8. La capacité du modèle est de ×2-5
(cerf en forêt) à ×10-30 (renne) et ×50-1 000 (milieux ouverts) au-dessus. Le périmètre la
cachait : il effaçait le gibier avant qu'il n'y monte.

Classement : **modèle, en amont du champ** (le champ en hérite). Les fractions de fourrage
accessible sont écrites comme « point de départ, pas mesure » ; l'hiver ne borne que par la
pâture de la tuile ; les meutes, au plafond d'un loup réel, prélèvent 0,01 tête /km²/jour.
Question à l'utilisateur : l'ordre.

**Décision de l'utilisateur (2026-11-01, soir)** : la capacité d'abord (chantier **CAP**,
`CAP.md`), le champ par maille ensuite. CHA-5 en pause : instrument et diagnostics faits,
conception du champ à écrire après CAP.

## Le champ par maille — conception proposée (2026-11-08, `main` 05f9ce7, à valider)

Reprise après la clôture de CAP 3.3. Lu dans le code : `fauna.rs` (`Herd`, `herd_life_tick`,
`Rangeland`, périmètre, immigration), `sim.rs:1587-1795` (passe faune, abandon, immigration),
`scenario::populate`.

**Ce qui sert tel quel.** La vie d'un troupeau est déjà une fonction pure sans position ni hasard
(`herd_life_tick(herd, food, spring)`) ; le fourrage d'une maille de 2 km est déjà un stock
rejoué jour par jour (`Rangeland::stock`, `graze`, `spring`). Une maille dormante peut donc porter
un `Herd` agrégé (têtes, jeunes, réserves, naissances à venir, espèce) que l'on fait vivre avec
**la même fonction et le même fourrage** que les troupeaux vivants. La fusion de deux troupeaux
(`sim.rs`, mêlée des réserves à proportion des têtes) donne la règle d'agrégation.

**Proposition (étape A, un changement)** :
1. *Dormir* : un troupeau sauvage laissé au-delà de `FAUNA_ABANDON_TILES` (16 km) n'est plus
   retiré : ses têtes rejoignent le compte de sa maille (règle de la fusion). Le bilan
   `abandoned` devient un flux vers le champ, plus une sortie.
2. *Vivre hors de vue* : une maille dormante est rejouée **à la demande** (quand on la réveille
   ou qu'on y dépose des têtes), jour par jour depuis sa dernière date : le stock de fourrage
   avance d'un jour, la demande du jour est broutée, puis 24 ticks de `herd_life_tick`. Aucun
   hasard : déterministe, et le coût ne se paie qu'au réveil (~0,4 ms par maille et par année de
   sommeil, ordre de grandeur à mesurer).
3. *Se réveiller* : une maille dont le centre passe à moins de `FAUNA_PERIMETER_TILES` (8 km)
   d'un humain rend ses têtes en troupeaux vivants (écart de 8 à 16 km entre réveil et sommeil :
   pas de va-et-vient). Taille des groupes au réveil : celle du placement initial
   (`spawn_heads`, groupes de 5 posés par sites de 25) ; la scission et la fusion de GRP-1b
   refont ensuite la taille réelle.
4. *Les mailles jamais vues* : une maille qu'on rencontre pour la première fois naît au jour 0
   avec la règle du placement initial (`populate` : 25 têtes par site de 1,5 km de biomasse
   > 40, espèce du biome) et est **rejouée depuis le jour 0** : elle a l'âge du monde, pas celui
   de la visite (sinon chaque levée trouverait un pays neuf — piège relevé au débat du
   2026-11-01). `populate` devient le réveil des mailles autour du foyer de départ.

**Ce que l'étape A ne change pas** (un changement, une chose ; étapes suivantes) : le bord à
flux nul (8 km) reste ; l'immigration de gibier (plancher par jour, D9) reste — elle devient
probablement inutile, mais son retrait se mesure à part (étape B) ; l'immigration des meutes
reste.

**Ce qui n'est pas tranché — questions de vision :**
- **Q1, les loups hors de vue.** L'acquis négatif (`ETAT.md`) : un couple proie-prédateur ne se
  grossit pas (six biais, +59 à +953 % sur les prédateurs). Trois voies :
  (a) le champ sans prédation : les meutes laissées au-delà de 16 km dorment aussi, figées, et
  se réveillent avec leur maille ; le gibier dormant suit la loi sans loups. Biais connu et
  mesuré (CAP 3.3) : sans loups, le gibier vaut ~120 % de ce qu'il vaut avec, à 4 ans ;
  (b) une prédation moyenne dans le champ (prises par loup et par jour, réponse fonctionnelle
  tirée du modèle fin) : c'est le grossissement d'un couple, l'acquis négatif ;
  (c) les meutes restent vivantes partout (comme aujourd'hui, jamais abandonnées) : il faudrait
  réveiller le gibier autour de chacune, et la simulation suivrait les loups au lieu des humains.
  **Recommandation : (a)**, avec le biais écrit et vérifiable.
- **Q2, le renne qui migre** (`migrates_in_winter`) : une maille dormante ne bouge pas. Le renne
  dormant passerait l'hiver sur place. Accepter pour l'étape A (limite écrite), ou faire suivre
  la migration au champ (chantier à part) ?
- **Q3, le coût.** Rendre au gibier perçu sa densité naturelle (11 têtes /km² au départ, jusqu'à
  la capacité de fourrage ensuite, 26-55 /km² en forêt et taïga) dans un rayon de 8 km, c'est
  ~2 000 à 11 000 têtes vivantes autour d'une bande, en groupes de ~3 : de l'ordre de 700 à
  3 700 troupeaux, contre 3 à 27 aujourd'hui (runs `t5`). Ordre de grandeur de CAP : ~4 500
  groupes = ~25 min de Pi par année de jeu. Le rayon de réveil peut devenir le réglage de coût
  (un chasseur voit à ~2 km ; le loup sent à 2 km) **sans fausser ce qu'un humain perçoit**,
  puisque le champ garde l'histoire : réveil à 4 km et sommeil à 8, par exemple. À décider
  avec la mesure, ou dès maintenant ?

## Pré-mortem du champ (2026-11-08, contradicteur Opus) et réponses

1. **Rejeu paresseux sur un stock de fourrage partagé** : un troupeau vivant qui broute une maille
   dormante avance la date du stock ; au réveil, les dormants ne mangent rien ou mangent 365 fois
   un jour ; l'oubli à 360 jours contredit un rejeu exact. → **Retenu** : l'état est **par maille**
   (dormante ou vivante, d'un bloc) ; une maille dormante est rejouée avant tout broutage vivant ;
   pas d'oubli pour une maille dormante. Test rouge : maille dormante + 30 jours de broutage d'un
   troupeau vivant + réveil = maille restée vivante.
2. **Un agrégat n'est pas la somme** (faim convexe en la réserve : Jensen ; habitat lu par tuile ;
   l'agrégat échappe à `HERD_MIN` et au tirage entier de GRP-1c). → **Retenu** : un agrégat par
   (maille, espèce) ; banc pur N troupeaux hétérogènes contre leur agrégat, 2 ans, deux régimes
   (fourrage jamais limitant, hiver limitant), 4 seeds ; seuil écrit avant : **5 % sur les
   têtes**. Au-delà, l'agrégat garde une distribution (classes de réserves) au lieu d'une moyenne.
3. **Maille jamais vue rejouée depuis le jour 0** : sa densité dépend de la date de première
   visite, puisque rien n'est à l'équilibre en 5 ans ; grille ancrée sur le foyer → crénelage.
   → **Retenu pour la grille** (grille globale, alignée sur les mailles). **Sur la date** : c'est
   ce que les lois du modèle donnent à cet âge du monde ; l'absence d'équilibre est un défaut du
   modèle (CAP), pas du champ. Mesurer la densité au réveil selon l'âge et le biome contre le
   témoin sans loups de CAP au même âge. Question à l'utilisateur (Q4).
4. **Q1 (a), le biais se creuse** (96 % du témoin à l'an 1, 82-84 % à l'an 4) ; une maille jamais
   vue n'a jamais eu de loups : chaque levée réveille une impulsion de proies sans prédateurs ;
   figer les meutes est une mécanique de plus. → **Retenu** : chiffres corrigés ; l'étape A ne
   touche pas aux meutes ; mesurer meutes/gibier dans les 60 jours après un réveil. Q1 reste à
   l'utilisateur.
5. **L'immigration devient une pompe vers le champ** (25 têtes de nulle part, abandonnées puis
   dormantes, s'accumulent d'une levée à l'autre). → **Retenu** : instrumenter les têtes immigrées
   déposées dans le champ. Mon avis : l'étape A rend l'immigration sans objet ; la garder fausse
   ce qu'on mesure. Proposer à l'utilisateur de retirer l'immigration de gibier **dans la même
   étape** (le réveil la remplace), mesuré comme un seul changement : « le champ remplace
   l'abandon et l'immigration ».
6. **Le rayon de réveil n'est pas qu'un réglage de coût** (part exposée aux loups, à la fuite, à
   la chasse ; les isolés réveillent le long de leur trajet). → **Retenu** : réveil à 8 km pour
   l'étape A ; 4 contre 8 km mesuré ensuite (têtes à 10 km, prises humaines, 4 seeds).
7. **Coût** : 0,4 ms par maille-an est une estimation ; le vrai coût est dans les centaines de
   troupeaux vivants, `merge_plan`, les cascades fusion-scission au réveil. → **Retenu** : profil
   30 jours après une levée ; tailles de groupes 30 jours après un réveil.
8. **Validation** : deux compteurs — bilan vivants + dormants = croît − ôté − dissous (+ immigrés)
   à 1 % ; un jumeau (maille forcée vivante, sans humains ni loups, contre son rejeu dormant).
   Prédiction jugée sur la **pente** selon l'âge (règle 8). `longue` ne voit pas : mailles jamais
   revisitées, plus de 5 ans, deux foyers, renne (Q2). → **Retenu**.

**Décision de l'utilisateur (2026-11-08)** : recommandations acceptées — Q1 (a) les mailles
dormantes vivent sans loups, les meutes ne sont pas touchées à l'étape A ; l'immigration de gibier
est retirée dans la même étape (« le champ remplace l'effacement et l'immigration ») ; une maille
jamais vue est rejouée depuis le jour 0 ; le renne dormant ne migre pas (limite écrite).
« Fais attention au coût. » Question posée : l'apparition de gibier près des humains est-elle
réaliste ? Non : le code la dit garde de performance (`fauna.rs`, commentaire de
`IMMIGRATION_MIN_RADIUS_TILES`) ; dans le réel, un pays se repeuple par les bêtes des pays voisins
qui y entrent — ce que le réveil des mailles rend.

## Étape A0 — l'agrégat suit-il la somme ? (prédictions écrites avant, 2026-11-08)

Banc pur `champ_agregat` (même construction que `cap_demo`) : une maille réelle, 2 ans, sans
espace ni prédateur. Côté « troupeaux » : 12 groupes hétérogènes (têtes, réserves 0,3-1, part de
jeunes 0-0,4), même fourrage de maille, règle GRP-1c sous une tête, dissolution. Côté « agrégat » :
un seul `Herd`, fusion des 12 (règle de `sim.rs`), sa propre copie du fourrage. Régimes : départ
11 /km² (fourrage jamais limitant) et 1,5 × la capacité annuelle (hiver limitant). Biomes forêt
tempérée (cerf) et taïga (renne) ; 4 seeds de conditions initiales.
- **Prédiction** : écart des têtes agrégat / somme à 2 ans < 3 % sur 16/16 ; les réserves des
  groupes convergent en ~100 jours (même ration, remplissage en 120 j), d'où l'écart faible.
- **Seuil** (pré-mortem) : 5 %. Au-delà, l'agrégat garde des classes de réserves.
- Réfuterait : un écart systématique > 5 % dans le régime limitant (Jensen sur la faim).

### A0 — mesuré (`champ_agregat`, 2 ans, seeds 1-4, `main` 05f9ce7 + le banc ; `out/cha5/a0.txt`)

| cas | écart agrégat / somme à 2 ans | pire relevé mensuel |
|---|---|---|
| forêt, 11 /km² | +0,17 à +0,42 % | 0,52 % |
| forêt, 1,5 × capacité (312 têtes) | −0,50 à −1,92 % | 2,31 % |
| taïga, 11 /km² | +0,05 à +0,35 % | 0,35 % |
| taïga, 1,5 × capacité (222 têtes) | **−9,9 à −22,7 %** | 22,4 % |

- **Prédiction réfutée sur 4/16** (taïga limitante). Lecture de la trace (seed 2) : les deux
  courbes se suivent à 1 % près pendant tout l'effondrement d'hiver (300 → 29 têtes du jour 300 au
  jour 420) ; les réserves des 12 groupes sont identiques dès le jour 90 (même ration) : **pas
  d'effet de Jensen**. L'écart naît sous 10 têtes (jour 450-480) : 7 bêtes entières (règle GRP-1c)
  contre 5,5 têtes continues dans l'agrégat. C'est la discrétisation à l'extinction : 1,5 tête sur
  une maille, 0,7 % du départ.
- **Décision (dans la conception validée)** : un agrégat par (maille, espèce), qui applique la
  règle d'une bête entière sous une tête (GRP-1c), comme demandé au pré-mortem. Pas de classes de
  réserves : elles ne servent à rien quand la maille nourrit tout le monde à la même part.
- Ce que A0 ne voit pas : le facteur d'habitat lu par tuile (lisière de biome), deux espèces dans
  une maille, et l'arrivée de groupes venus d'ailleurs pendant le sommeil (impossible par
  construction : une maille dormante ne reçoit que les abandons, à l'endormissement).

## Étape A — implémentation (2026-11-08, non commitée au moment de la mesure de coût)

`crates/sim/src/field.rs` (le champ), `Sim::field_pass` (passe quotidienne : endormir, déposer
les égarés, réveiller), `Rangeland::{initial_stock, grow_day, take_stock, put_stock}`, immigration
de gibier retirée (`daily_immigration` et ses 5 tests), `populate` ne place plus de gibier dans un
monde ouvert, sel `FIELD` (ancien `IMMIGRATION`), `Sim::fauna_reach` (rayon du bord, 8 km par
défaut ; variable `FAUNE_KM` du banc `longue` pour le diagnostic de coût).
Choix non sourcé : une maille neuve porte au jour 0 la densité du placement d'une scène
(11,1 têtes /km²) sur **toute terre qui porte du fourrage** — `populate` exigeait une biomasse de
tuile > 40, ce qui laissait la toundra (25) sans renne pour toujours.
Approximation écrite : à l'endormissement et au réveil, la maille perd environ un jour de vie
(23 ticks à l'endormissement, 1 tick au réveil).

**Test rouge** `le_gibier_laisse_au_loin_revient_quand_les_humains_reviennent` (deux mondes, l'un
avec 30 cerfs de plus à 20 km ; l'humain revient au bout de 10 jours ; écart des têtes de la
maille et de ses voisines) : **0,0 tête sur `main`** ; vert avec le champ (28,5-30,5). Premier
essai à 20,2 : le test ne comptait qu'une maille, et 9 cerfs avaient passé la limite le premier
jour (défaut du test, corrigé en comptant les voisines).

**Coût mesuré** (`longue` seed 42 tempéré, départ j135, 40 humains, binaire `out/bin/champA/`,
machine de dev, bord à 8 km) :

| jour | troupeaux | têtes | chunks | tps | RSS Mo |
|---|---|---|---|---|---|
| 1 | 1 054 | 3 651 | 9 520 | 2,5 | 625 |
| 2 | 1 646 | 5 654 | 16 384 (plafond) | 2,7 | 1 065 |
| 4 | 2 266 | 7 311 | 16 384 | 4,3 | 1 077 |
| 6 | 2 524 | 8 469 | 16 384 | 4,2 | 1 081 |

Sur `main` : 25-80 tps (runs `t5`). **×10 à ×20 plus lent**, et le cache de chunks plein dès le
2ᵉ jour (16 384 chunks de 128 m : l'aire de 8 km en demande ~12 000). ~90 µs par troupeau et par
tick, l'ordre de grandeur de CAP. Le gibier perçu revient à la densité de départ des scènes
(11 /km²) sur tout le rayon, au lieu de 3 % de la capacité autour du foyer.
Le test rouge coûte 146 s (2,3 s sur `main`) pour la même raison.

Bord à 4 km (`FAUNE_KM=4`, même binaire, même scène) : jour 1 321 troupeaux, 7,5 tps ; jours 6-10
1 380-1 530 troupeaux, 5 000-5 250 têtes, 6-10 tps ; chunks au plafond dès le jour 5. **Le gain
n'est que ×2 sur le débit, pas ×4** : les mailles ne s'endorment qu'au double du bord (8 km), et
la bande qui se déplace garde vivante une couronne de 4 à 8 km. Projection, à confirmer : le gibier
monte de 11 à ~26 /km² en 4 ans (CAP) ; à 8 km, ~6 000 troupeaux, ~1,7 tps ici, ~4 tps sur la Pi,
~35 min de Pi par année de jeu ; 8 runs de 5 ans, 4 en parallèle : une nuit.

### Où passe le temps (profil, `longue` seed 42 tempéré, 30 jours, bord 8 km, `1aa37f2`, machine de dev ; `out/cha5/champA/prof42.log`)

Troupeaux 1 054 → 2 995, têtes 3 651 → 12 120 en 30 jours ; 2,7-4,3 tps.
- Phase des troupeaux **74 %** du temps (145 s sur 197) ; exécution des humains 16 %.
- Dans les troupeaux : **pâture 80 s** (`best_pasture`, lecture des tuiles), broutage des tuiles 24 s,
  satiété 21 s (lecture du biome de la tuile pour la demande), fuite 1 s.
- **547 766 chunks régénérés par les troupeaux en 720 ticks, soit ~760 par tick** : le cache de
  16 384 chunks de 128 m ne tient pas les ~12 000 que couvre l'aire de 8 km plus le reste. Le coût
  n'est pas la logique d'un troupeau, c'est le monde qu'il lit à l'échelle de la tuile (2 m).
- Les têtes montent de ×3,3 en 30 jours : réveils le long des déplacements, et naissances.

Réalisme de la densité (SOURCES.md) : cerf en forêt ~10 /km² en moyenne sans loups, 20-30
localement (Highlands) ; 12,7 avec loups (Białowieża). Le modèle à l'an 4 (CAP 3.3) : 17-21 avec
loups, 19-26 sans, **toujours en croissance** (capacité de fourrage 55). Le champ hérite de ce
défaut de CAP (pas de régulation en 5 ans) et le rend visible autour des humains.

**Décision de l'utilisateur (2026-11-08, soir)** : ordre validé — (1) coût : les troupeaux lisent
le monde à l'échelle de la maille de 2 km ; (2) ce qui borne le gibier ; (3) validation du champ
sur 5 ans. Sur le bornage : « on revient toujours sur le bornage du gibier depuis quasiment le début
des chantiers, qui ont commencé par la performance. Le gibier doit se borner par plusieurs
processus ensemble — la flore, la chasse, les proies, la maladie, les saisons… le cycle de la vie
et la chaîne alimentaire comme dans la nature réelle. » Pas de borne unique ni de plafond : un
produit de processus réels (règle 10).

## Coût — les troupeaux lisent le monde sans le charger (prédictions écrites avant, 2026-11-08)

Lecture : un troupeau lit des tuiles à chaque tick — sa tuile (biome pour la vue, l'hiver, l'habitat),
9 sondes de `best_pasture` (eau, biomasse), la tuile de la demande ; il écrit 5 tuiles (`graze`).
Chaque lecture d'un chunk absent le **génère** (`World::tile` → `ensure_resident`) et en évince un
autre. Or la valeur d'une tuile non résidente est connue sans le chunk : baseline pur (comme
`compute_tile`, avec les coins d'humidité et le sel des sources, déjà en cache) plus son delta
d'éviction s'il existe — c'est déjà ce que fait `springs_for` pour les sources (« matérialiser
4 096 tuiles pour trouver 0,07 source ruinerait le LRU »). Et `graze` écrit
`population / 5` tronqué : **0 pour un groupe de moins de 5 têtes**, soit presque tous les groupes
sauvages depuis GRP-1b (2,7-3,3 têtes) — une écriture nulle qui charge et salit quand même le chunk.

Changement (coût, une chose) : `World::peek_tile` rend la valeur exacte d'une tuile sans rendre
son chunk résident ; les troupeaux lisent par elle ; `graze` n'écrit pas une consommation nulle.
Les valeurs lues sont identiques ; ce qui change est **la résidence des chunks** (la repousse se
met en pause pendant l'éviction, `world.rs`), donc la trajectoire n'est pas identique au bit.
- **C1** : chunks régénérés par les troupeaux, profil de 30 jours seed 42 : 547 766 → < 5 %.
- **C2** : débit sur ces 30 jours ×2,5 au moins (2,7-4,3 tps → ≥ 7-10).
- **C3** (rien d'autre ne bouge) : banc boîte CAP sans humains (`cap_nature`, forêt, 1 an, 4 seeds),
  têtes médianes de l'année et prises par loup dans ±5 % du témoin sur 4/4.
- Test : `peek_tile` = `tile` sur un chunk jamais généré, un chunk résident modifié, un chunk évincé
  avec delta ; et `peek_tile` ne rend pas le chunk résident.
- Réfuterait : C1 tenu sans C2 (le coût est ailleurs : `worldgen.biome`, vent, menaces).

### Lecture sans chargement — mesuré (profil 30 jours seed 42, binaire `out/bin/champB/`, dev)

| | avant (`1aa37f2`) | après (`peek_tile`) |
|---|---|---|
| chunks régénérés par les troupeaux | 547 766 | 95 513 (17 %) |
| temps des troupeaux | 145 s | 103 s |
| dont pâture / broutage / satiété | 80 / 24 / 21 s | 48 / 21 / 13 s |
| débit, jours 6-30 | 3,3-4,3 tps | 4,5-5,3 tps |
| chunks résidents | 16 384 (plafond) | 16 384 dès le jour 11 |

- **C1 réfutée** (17 %, pas < 5 %) et **C2 réfutée** (×1,3, pas ×2,5). Deux causes lues dans le code :
  (1) un troupeau réveillé naît en groupes de 5 têtes, et la fusion en fait de plus gros :
  `graze` écrit alors 1 par tuile et charge le chunk ; (2) une tuile lue hors cache est **calculée
  entière** (élévation, température, humidité, roche, gisement) : neuf sondes par troupeau et par
  tick paient le bruit du worldgen, chunk ou pas.
- Conclusion : lire la tuile, résidente ou non, coûte trop à cette densité de troupeaux. C'est
  l'échelle de lecture qu'il faut changer (ce que l'utilisateur a validé : la maille), pas le cache.

**Décision de l'utilisateur (2026-11-08)** : d'accord pour (1) le gibier sauvage erre dans son
domaine sans viser la tuile la plus verte, (2) il ne broute plus les tuiles (le cheptel ancré, oui).
Le broutage des tuiles devait servir à l'affichage du site ; vérifié : le client ne reçoit ni ne
dessine la biomasse des tuiles (terrain tiré du worldgen, points de faune seulement). Si l'on veut
montrer un pays brouté, c'est le fourrage sur pied de la maille (`Rangeland`) qu'il faudrait
transmettre : c'est ce que les bêtes mangent.

### Le sol à l'échelle du troupeau — prédictions (écrites avant)

Changement : `World::ground` (tuile de baseline au centre du chunk de 128 m, en cache) pour le biome,
la température et l'hiver d'un troupeau ; le gibier sauvage tire une des neuf sondes au hasard
(même tirage que `best_pasture` à terrain uniforme) et ne broute plus les tuiles.
- **C1'** : chunks régénérés par les troupeaux < 1 % de 547 766 (profil 30 j seed 42).
- **C2'** : débit ≥ ×2 celui de `peek_tile` (4,5-5,3 → ≥ 9 tps).
- **C3** : banc boîte CAP (`cap_nature` forêt, 1 an, 4 seeds, sans humains), médiane annuelle des
  têtes et prises par loup dans ±5 % du témoin `1aa37f2`, 4/4.

### Le sol à l'échelle du troupeau — mesuré (profil 30 j seed 42, binaire `out/bin/champC/`, dev)

| | `1aa37f2` | `peek_tile` | sol par chunk |
|---|---|---|---|
| chunks régénérés par les troupeaux | 547 766 | 95 513 | **0** |
| temps des troupeaux | 145 s | 103 s | **31 s** |
| pâture / broutage / satiété | 80 / 24 / 21 s | 48 / 21 / 13 s | 0,1 / 0 / 18 s |
| débit, jours 6-30 | 3,3-4,3 tps | 4,5-5,3 | **9,6-12,6** |
| RSS jour 30 | 1 081 Mo | 1 107 | **338** |

- **C1' tenue** (0 chunk) ; **C2' tenue** (×2,1-2,4 sur `peek_tile`, ×2,9 sur `1aa37f2`).
- Les troupeaux ne pèsent plus que 39 % du tick (l'exécution des humains, 43 %) ; ce qui reste chez
  eux : la satiété de maille (18 s : demande, broutage du `Rangeland`, saison, par tick et par maille).
- Par rapport à `main` d'avant le champ (25-80 tps avec 3-27 troupeaux), le champ à 8 km coûte
  encore ×3-8, pour ~3 200 troupeaux au lieu de 3-27.

**C3 — banc boîte CAP** (`cap_nature` forêt, scène par défaut 12 km, 1 an, avec loups, sans humains ;
témoin `out/bin/champA/cap_nature` = `1aa37f2`, variante `out/bin/champC/` ; `out/cha5/c3/`) :

| seed | têtes méd. /km² témoin → variante | prises par loup et par an | loups en fin d'année | durée |
|---|---|---|---|---|
| 42 | 3,2 → 3,2 (0 %) | 14,2 → 13,9 (−2 %) | 6,1 → 7,6 | 334 → 61 s |
| 7 | 4,4 → 3,5 (**−20 %**) | 11,9 → 12,9 (+8 %) | **0** → 5,3 | 320 → 62 s |
| 1337 | 4,7 → 4,9 (+4 %) | 15,2 → 14,7 (−3 %) | 7,6 → 7,3 | 197 → 40 s |
| 2024 | 3,5 → 3,7 (+6 %) | 12,4 → 12,7 (+2 %) | 7,4 → 6,7 | 293 → 63 s |

- **C3 réfutée dans sa lettre** (±5 % sur 4/4) : seed 7 hors bande, 2024 à +6 % sur les têtes. Lecture :
  sur seed 7 les loups du **témoin** s'éteignent dans l'année (0 en fin), d'où plus de cerfs ; la
  variante les garde. Les écarts n'ont pas de sens commun (têtes 0, −20, +4, +6 % ; prises −2, +8, −3,
  +2 %) : c'est le tirage d'un système chaotique (règle 7), pas un effet du changement. Rien ne
  montre que le gibier ou les loups se comportent autrement ; un an ne le prouve pas non plus.
- Le banc boîte va **×4,7 à ×5,5** plus vite.
- Ce que j'ai pu manquer : le gibier ne vise plus la tuile la plus verte — sans effet là où la
  biomasse est uniforme (forêt), mais près des feux, des lisières et des cueillettes il ne les
  évite plus à 40 m ; le biome lu au centre du chunk décale les lisières de 64 m au plus ; le
  cheptel ancré, seul à brouter encore les tuiles, n'est pas dans ce banc.

Suite des tests après `fddaa78` : 317 verts, 2 rouges déjà connus (`la_chasse_nourrit…`,
`les_curieux…`) ; **`un_territoire_ne_porte_qu_une_poignee_de_predateurs` est redevenu vert**
(rouge depuis qu'il attendait les combats entre meutes) — non expliqué, à lire avant de le compter
comme acquis. Suite complète : 357 s (681 s avant).

**Où en est CHA-5** (2026-11-08) : étape A (le champ) et le coût faits. Suivant (ordre validé) :
ce qui borne le gibier — plusieurs processus ensemble (flore, chasse, prédation, maladie, saisons),
puis la validation du champ sur 5 ans (8 runs, Pi).

## Ce qui borne le gibier — lecture (2026-11-08, `main` 20dbad8, proposition à valider)

Référence : la réalité sourcée (`../SOURCES.md`) ; règle 10, aucun plafond. Lu : `herd_life_tick`,
`herd_condition_step`, `Species::vital`, `Rangeland` (`stock`, `graze`, `grow_one_day`),
`apply_kills`, `climate.rs`, `weather.rs`. Point de départ mesuré (clôture de CAP 3.3) : avec ou
sans loups, +20-30 % par an pendant 4-5 ans, charge du pâturage 0,21 → 0,33 ; le fourrage ne
mord pas encore, les loups retiennent ~16 %.

**Ce que le code fait, processus par processus, contre le réel :**

1. **Démographie à pleine condition (amont de tout le reste).** Au reverdissement, les jeunes de
   l'an passé passent adultes **puis** la portée est calculée sur tous les adultes : un cerf met
   bas à 1 an. Réel : première mise bas du cerf à 2-4 ans (Rùm, plus tard à forte densité), bison
   gravide à 14 % à 2,5 ans, 71 % à 4,5 (Fuller, lu en entier). Mortalité des jeunes hors faim
   0,10 (choix) contre 19-35 % de faons morts avant 1 an à Rùm sans prédateurs (moyenne 28 %).
   Calculé (Leslie, recensement avant naissances) : modèle λ = 0,97 + 0,45 × 0,90 = **1,375** ;
   mêmes taux avec une première mise bas à 2 ans et 28 % de faons morts : λ ≈ 1,20 ; à 3 ans :
   λ ≈ 1,17 (réel sourcé : bison +14,5 %/an, λ 1,16 sans régulation). *(Corrigé le 2026-11-08 :
   le premier calcul décalait l'âge d'un an et donnait 1,17 et 1,15.)* Le modèle croît **deux fois
   plus vite** que le réel avant toute borne : chaque processus de régulation a deux fois plus à
   retenir. Calculé, pas mesuré.
2. **Faim : tout ou rien à la maille.** `graze` rend `min(demande, stock) / demande` : tant qu'il
   reste un kilo sur pied dans la maille de 4 km², chaque bête trouve sa ration entière. Réel :
   l'ingestion par heure baisse avec la biomasse par m² (taille de bouchée, temps de recherche —
   réponse fonctionnelle de l'herbivore, physique de la bouche et du temps ; à sourcer). Sans
   elle, la densité-dépendance n'arrive qu'à la maille vide, d'un coup.
3. **Hiver bénin.** Pas de neige dans le monde (`grep` : aucune) ; l'hiver ne fait qu'arrêter la
   pousse, et le stock d'été décroît sur 300 jours. Entretien constant toute l'année. Réel : la
   neige cache le fourrage (creusement surtout sous 20 cm, accès bloqué au-delà de ~50 cm pour le
   renne, sourcé) et coûte à la marche ; les morts de faons de Rùm se concentrent de janvier à mars.
4. **Toutes les années sont la même année.** `Climate::seasonal_offset` ne dépend que de la phase
   de l'année ; la météo (`weather.rs`) ne touche ni `Pasture` (en cache, pur) ni la saison. Réel :
   les hivers durs font les crises (Svalbard −78 % un hiver de pluie sur neige ; wapiti de
   Yellowstone −42 % en 1988-89, jusqu'à 25 % de mortalité un hiver sévère).
5. **La flore ne garde pas la mémoire du broutage.** `grow_one_day` ajoute la même pousse quel que
   soit ce qui reste sur pied : une maille rasée repousse comme une maille intacte l'année
   suivante. Réel : la repousse dépend de ce qui reste (réserves des plantes, jeunes pousses
   abroutis, lichen à 5 mm/an, sourcé) ; c'est le retard qui fait les dépassements et les
   effondrements. Sans lui, pas de rétroaction différée.
6. **Les prédateurs prennent au hasard des âges.** `apply_kills` ôte les jeunes à proportion des
   têtes. Réel : le loup prend surtout faons, vieux et affaiblis (à sourcer pour Białowieża) ; la
   condition de la proie ne joue pas. Et le loup est le seul prédateur : ni lynx, ni ours, ni
   prédation des nouveau-nés (renard, aigle, sanglier). Białowieża : le loup seul prélève
   0,57-1,05 cerf /km²/an, 9-13 % de la densité ; le modèle prélève un nombre voisin en absolu
   (15-20 par loup à 0,04-0,07 loup /km²), 3-5 % d'une densité plus haute.
7. **Aucune maladie de la faune.** Le module `disease` (exposition, virulence, clairance) ne
   touche que les humains. Réel : parasites dont la charge suit la densité et la condition ;
   épizooties. Peu de chiffres à attendre.
8. **Pas de sénescence.** 3 %/an à tout âge : espérance de vie adulte ~33 ans (réel 15-20).
   Second ordre devant 1.

**Proposition d'ordre** (amont d'abord, un changement mesuré à la fois, banc boîte `cap_nature`
forêt et taïga, 4 seeds, 2-4 ans, jugé sur la pente et la médiane annuelle, règle 8) :
- **(1) les âges** : maturité, mortalité des jeunes ; demande de sources au `sourceur` (âge de
  première mise bas du cerf et du renne, survie des faons par cause, sénescence) ;
- **(2)+(3)+(4) l'hiver** : la neige (accès et coût) et une variabilité d'une année à l'autre du
  climat — trois changements séparés, mais un même chantier ;
- **(5) la flore qui se souvient** et **(2) la réponse fonctionnelle** ;
- **(6) la sélection des proies** par âge et condition ;
- **(7) la maladie** en dernier, faute de chiffres.
Aucune prédiction chiffrée avant la validation de l'ordre.

**Ce que j'ai pu manquer** : le facteur d'habitat (`habitat_factor`) qui rabote la satiété hors de
la niche — non relu ; les fractions de fourrage non sourcées restent l'écart de niveau le plus gros
(capacité ×2-5 en forêt), et aucun des processus ci-dessus ne le corrige : ils changent la vitesse
et la forme de l'approche, la flore (5) seule touche au niveau.

**Décision de l'utilisateur (2026-11-08)** : ordre accepté (les âges d'abord, puis l'hiver, la flore
qui se souvient et la réponse fonctionnelle, la sélection des proies, la maladie). La variabilité
du climat d'une année à l'autre attend le résultat des deux premiers et ira probablement dans un
chantier à part.

**Décision de l'utilisateur (2026-11-08)** : la maturité suit les réserves (pas un âge fixe), malgré
la traduction réserves → probabilité non sourcée. Sources des âges : `../SOURCES.md`, section « Âges ».

## B1 — la maturité suit les réserves (prédictions écrites avant, 2026-11-08, `main` 200bc7b)

**Changement (un mécanisme)** : une troisième classe, les **subadultes** (nés il y a au moins un an,
pas encore reproducteurs). Au reverdissement, dans cet ordre : les subadultes mûrissent avec la
probabilité `c` (réserves du troupeau) — ceux qui ne mûrissent pas restent subadultes et retentent
l'année suivante ; puis les jeunes de l'année deviennent subadultes ; puis la portée est
`adultes × fécondité × c`. Une bête née au printemps n met donc bas au plus tôt au printemps n+2
(conçue à ~1,4 an, à son second automne) : la porte « pas avant 2 ans » est physiologique (un faon
ne conçoit pas à son premier automne ; bison : 1 gravide sur 21 de moins de 2 ans). En continu
(maille sans saison) : un subadulte mûrit au taux `c` par an, au moins un an après sa naissance.
Les subadultes meurent comme les adultes (mortalité de fond et seuil de faim de l'adulte).
Prises, scission, fusion, agrégat du champ : à proportion des têtes, comme les jeunes.

**Choix non sourcés** : la probabilité de mûrir vaut `c` (aucune constante nouvelle ; la même
condition que la fécondité, d'où `c²` pour une primipare : la classe la plus sensible à la
densité, ce que disent Rùm et Springer s10344-018-1251-5) ; la condition lue au reverdissement et
non au rut (choix déjà fait en 3.2) ; mortalité des subadultes = adultes.

**Attendu par construction** (modèle réduit à `c` fixe, recensement annuel) : λ à pleine condition
1,375 → **1,278** ; à c = 0,8 : 1,294 → 1,216 ; à c = 0,65 : 1,233 → 1,170 ; à c = 0,5 : 1,173 →
1,124. À c ≈ 0,5, la première mise bas tombe en moyenne à 3 ans (Rùm : 3, 4 à forte densité).

**Tests rouges (visent la grandeur)** : (a) cerfs repus (food 1), λ asymptotique entre 1,25 et 1,30
(aujourd'hui ~1,375) ; (b) à c = 0,5 tenue constante (food = entretien), λ entre 1,10 et 1,15
(aujourd'hui ~1,17) ; (c) l'année 2 d'un troupeau d'adultes repus, les naissances ne dépassent pas
0,45 × les adultes de départ survivants (les faons de l'an 1 ne mettent pas bas).

**Banc** (impact) : `cap_nature` boîte, scène 12 km, forêt et taïga × seeds 42, 7, 1337, 2024, avec
loups, sans humains, départ j135, **4 ans** (l'effet ne commence qu'au deuxième reverdissement,
vers le jour 460) ; témoin `200bc7b`, variante B1 ; Pi.
- **P1** an 1 : médiane du carré dans ±5 % du témoin (rien n'a encore changé), sauf tirage des loups ;
- **P2** an 4 : médiane du carré variante ÷ témoin entre **0,75 et 0,90**, sur 8/8 ;
- **P3** croissance annuelle du carré, ans 3-4 : plus basse de 4 à 10 points que le témoin, 8/8 ;
- **P4** prises par loup et par an dans ±15 % du témoin (moins de proies, assez encore).
Réfutée si l'an 4 dépasse 0,95 ou tombe sous 0,6 sur une run, ou si les sens divergent.
Seuil de décision : P2 et P3 tenues sur 8/8 → B1 gardé, on passe à B2 (l'hiver).
Ce que ce banc ne voit pas : l'équilibre (4 ans), les biomes sans saison (hors CAP), les humains.
Départ tout adultes : le régime transitoire des premières années n'a pas la structure d'âge stable.

### B1 — mesuré (Pi, `cap_nature` boîte 12 km, avec loups, sans humains, départ j135, 4 ans ; témoin `200bc7b`, variante `19f5a9b` ; `out/cha5/b1/`)

Carré, médiane de l'année (têtes/km²), témoin → B1 :

| biome | seed | an 1 | an 2 | an 3 | an 4 | an 4 B1 ÷ témoin | croissance ans 3-4, témoin → B1 |
|---|---|---|---|---|---|---|---|
| forêt | 42 | 11,4 → 11,5 | 14,6 → 14,1 | 17,8 → 15,8 | 21,8 → 17,2 | **0,79** | +22 % → +10 % |
| forêt | 7 | 10,1 → 10,1 | 12,3 → 12,4 | 15,3 → 14,4 | 18,8 → 16,4 | **0,87** | +23 % → +15 % |
| forêt | 1337 | 9,6 → 9,6 | 10,1 → 10,3 | 10,4 → 9,8 | 10,4 → 9,6 | **0,92** | +1 % → −3 % |
| forêt | 2024 | 9,9 → 9,9 | 12,3 → 12,3 | 14,4 → 13,6 | 17,3 → 15,3 | **0,88** | +18 % → +12 % |
| taïga | 42 | 5,9 → 5,9 | 6,8 → 6,8 | 8,0 → 7,9 | 10,1 → 8,5 | **0,84** | +22 % → +12 % |
| taïga | 7 | 6,2 → 6,2 | 6,8 → 6,8 | 7,7 → 8,6 | 9,2 → 8,4 | **0,91** | +16 % → +12 % |
| taïga | 1337 | 7,4 → 7,4 | 6,1 → 6,1 | 7,6 → 6,9 | 9,4 → 8,0 | **0,85** | +25 % → +15 % |
| taïga | 2024 | 5,7 → 5,7 | 6,5 → 6,5 | 8,1 → 6,8 | 9,9 → 8,5 | **0,86** | +24 % → +15 % |

Prises par loup et par an (ans 1-4), témoin → B1 : 14-21 → 14-22 là où les loups vivent ; taïga 1337 :
loups éteints à l'an 2 dans les deux ; taïga 2024 : éteints à l'an 3 avec B1, ~1 loup dans le témoin.

- **P1 tenue** (an 1 identique à ±1 %, 8/8).
- **P2 tenue en sens sur 8/8, dans la bande 0,75-0,90 sur 6/8** : forêt 1337 (0,92) et taïga 7 (0,91)
  juste au-dessus ; aucun seuil de réfutation atteint (> 0,95 ou < 0,6). Forêt 1337 : le témoin ne
  croît plus (charge 0,23 constante) et 29 mailles sur 49 y poussent toute l'année (`cap_scene`),
  où la maturité est continue : l'effet attendu y est plus faible. Taïga 7 : an 3 plus haut avec B1,
  tirage des loups (règle 7).
- **P3 tenue en sens sur 8/8** : la croissance des ans 3-4 baisse de 4 à 12 points (moyenne des deux
  ans ; une année seule est bruitée, de +13 à −21 points en taïga).
- **P4 tenue** là où les loups vivent.
- Décision : le seuil écrit (P2 et P3 sur 8/8) **n'est pas atteint dans sa lettre** (P2 6/8 ; P3 sort
  de sa bande sur forêt 42, −12 points). B1 gardé sur le sens 8/8 et les tests, décision prise après la
  mesure et soumise à l'utilisateur (relevé par la contre-lecture, point 3).

**Ce que j'ai pu manquer** : le gibier croît **encore** de 10 à 15 % par an en forêt 42, 7, 2024 et
en taïga (charge 0,24-0,32) : B1 ralentit, ne borne pas — attendu, ce n'était pas son rôle. Le départ
tout adultes cache la structure d'âge stable : les ans 3-4 portent encore le transitoire. Les
subadultes ne sont pas dans le CSV du banc (le compte des primipares n'est donc pas mesuré, seulement
son effet sur les têtes) ; l'âge moyen de première mise bas ne se lit que dans les tests.
Voisins non regardés : le champ (`field.rs`, mailles dormantes : même fonction, donc même effet,
non mesuré) ; la chasse humaine (moins de gibier autour des bandes) — à voir à l'acceptation.
Suite complète des tests (`19f5a9b`) : 320 verts, 2 rouges connus (`la_chasse_nourrit…`, `les_curieux…`).

**Décision de l'utilisateur (2026-11-08)** : B1 gardé ; contre-lecture par le contradicteur. **La
neige est un chantier à part entière** (« il faut qu'elle soit bien faite et réaliste ») : B2 ne
l'ajoute pas en passant.

## Débat (2026-11-08, contre-lecture de B1, contradicteur Opus)

1. **Les tests de λ ne distinguent pas « maturité selon c » d'un âge fixe de 2 ans** (λ = 1,142 à
   c = 0,5 avec un âge fixe, dans la bande du test b). → **Retenu** : test ajouté,
   `au_reverdissement_la_part_des_subadultes_qui_murissent_est_la_reserve` (vu échouer avec la
   maturité forcée à 1 : 100 % mûris à c = 0,3). Et dans le banc, la satiété du carré reste à
   0,82-0,98 (médiane 0,89-0,98) : c ≈ 1 au reverdissement, **le banc a mesuré l'année de retard,
   pas la dépendance aux réserves** — elle ne se verra que quand c baissera (flore, hiver).
2. **Maille sans saison : deux passages exponentiels** (jeune → subadulte à 1/an, puis → adulte à
   c/an) : ~26 % d'adultes avant 1 an à c = 1, calculé. → **Retenu**, défaut par construction ; hors
   du périmètre de CAP (mailles sans saison, chantier POU) mais présent en forêt 1337 (29/49 mailles).
   Question de vision posée : le rut des cervidés suit la durée du jour, pas la pousse.
3. **Seuil assoupli après la mesure** ; taïga 7 attribuée aux loups sans mesure, alors que la
   densité occupée donne 0,84 à l'an 4. → **Retenu** : verdict corrigé ci-dessus ; taïga 7 : c'est
   la statistique (médiane d'un carré ouvert), pas un tirage mesuré. Forêt 1337 : ce qui borne le
   témoin à 10,4 n'est pas lu.
4. **L'agrégat du champ n'est pas revalidé** (terme en c², part de subadultes). → **Mesuré,
   écarté** : `champ_agregat` 2 ans seeds 1-4 après B1 (`out/cha5/b1/agregat.txt`) : forêt
   +0,03 à +0,37 % et −0,16 à −1,01 % ; taïga 11 /km² +0,03 à +0,28 % ; taïga limitante −7 à −24 %
   sur 7-9 têtes restantes, la discrétisation à l'extinction déjà connue (A0).
5. **Cheptel domestiqué** (aurochs, renne ancrés) passé par la même fonction. → **Retenu comme
   voisin** : la première mise bas d'une vache est vers 2 ans (à sourcer) ; à regarder à
   l'acceptation (naissances du cheptel).
6. **Un reverdissement sauté coûte deux passages** (jeunes et subadultes bloqués un an). → **Retenu** :
   à instrumenter.
7. **Horizon et départ tout adultes** : une fois la borne atteinte, B1 change la vitesse d'approche,
   pas le niveau ; le rapport tendra vers 1. → **Retenu** : déjà écrit (« ralentit, ne borne pas ») ;
   le 0,79-0,92 de l'an 4 est une vitesse, pas un niveau.
8. **Instruments aveugles** : `adults_died` mêle subadultes et adultes, pas de colonne des subadultes,
   ni c au reverdissement, ni primipares. → **Retenu** : commit d'observation seule avant la
   prochaine étape mesurée. La mortalité des subadultes égale à celle des adultes reste un choix,
   à sourcer (yearlings plus vulnérables l'hiver ?).

**Décision de l'utilisateur (2026-11-08)** : B1 validé sur ce verdict ; la saison des naissances des
cervidés suit la durée du jour, pas la pousse (corrige aussi le point 2) ; ordre : instruments
(observation seule), puis la saison par la durée du jour, puis la flore qui se souvient, puis la
réponse fonctionnelle. La neige : chantier à part.

## Instruments de la démographie (observation seule, 2026-11-08)

`LifeFlows` gagne maturations, primipares, têtes et réserves au reverdissement, reverdissements
refusés (`BIRTH_INTERVAL_DAYS`) ; `update_herds` les rend, `FaunaFlows.life` les cumule ;
`cap_nature` écrit jeunes, subadultes, réserves moyennes et ces flux. Vérifié : 29 premières colonnes
identiques au bit, an 1 forêt 42, à la run B1 de la Pi (le déterminisme passe aussi l'architecture).

**Lu sur les 8 boîtes de B1** (Pi, `cap_nature` boîte, 2 ans, binaire `out/bin/instr/`, `out/cha5/instr/`) :

| boîte | reverdissements (jours) | c moyen au reverdissement | têtes refusées (2 ans) |
|---|---|---|---|
| forêt 42 | **aucun** (toutes les mailles poussent toute l'année : mode continu) | — | 0 |
| forêt 1337 | 355, 715 (une partie des mailles) | **0,27** | 0 |
| forêt 7, 2024 | 260-295, 620-655 | 1,00 | 414, 670 |
| taïga 42, 7, 1337, 2024 | 320-340, 680-700 | 1,00 (1337 : 0,91) | 135-1 160 |

- **Point 1 du débat confirmé par la mesure** : c = 1,00 au reverdissement sur 6 boîtes sur 8 — le
  banc B1 a mesuré l'année de retard, pas la dépendance aux réserves.
- **Forêt 42, le plus fort effet de B1 (0,79), est entièrement en mode continu** : ce chiffre est
  celui des deux passages exponentiels (point 2), pas de la physiologie. La saison par la durée du
  jour (décidée) le changera.
- **Forêt 1337** : réserves à 0,27 au reverdissement (sous le seuil de faim des jeunes, 0,5) :
  l'hiver y affame déjà. C'est probablement ce qui bornait son témoin à 10,4 /km² (point 3 du débat),
  à vérifier sur les morts de faim des jeunes.
- Reverdissements refusés : des troupeaux qui passent d'une maille déjà reverdie à une maille qui
  reverdit 5 à 20 jours plus tard (une portée par an, voulu). Non séparé : la fusion, qui prend le
  `since_birth_season` le plus petit, peut aussi priver de saison la part d'un troupeau qui ne l'a
  pas eue.

## B1b — la saison des naissances suit la durée du jour (conception proposée, 2026-11-08, à valider)

Référence : `../SOURCES.md`, « Saison des naissances et photopériode ». Défaut (lecture + instruments) :
la saison s'ouvre au reverdissement de la maille ; une maille qui pousse toute l'année met bas en
continu (forêt 42 entière) et fait mûrir par deux exponentielles (débat B1, point 2). Réel : le rut
des cervidés, du renne et du bison est calé par la durée du jour, la mise bas suit à gestation fixe.

**Mécanisme proposé** :
1. **Le rut** s'ouvre un nombre de jours fixe après le solstice d'été de la latitude (le signal est
   la décroissance du jour ; aucun seuil chiffré trouvé, la réponse est un délai propre à l'espèce).
   C'est là que se décident les conceptions : `adultes × fécondité × c_rut`, et la maturité des
   subadultes à `c_rut` — les sources lient la conception au poids d'**automne** (Reimers, Albon),
   pas au printemps. La gestation (constante physiologique, règle 10) fixe la date de mise bas.
2. **Les âges avancent à la mise bas** (une seule fois par an, plus de mode continu) : jeunes →
   subadultes, et les gestations en cours donnent les jeunes de l'année, étalés sur la fenêtre de
   mise bas (30 j aujourd'hui ; sources : 10 j à 3 semaines).
3. Le reverdissement ne sert plus aux troupeaux (la pousse continue de nourrir via le fourrage).
   Les meutes gardent le leur (hors de ce changement).

| espèce | délai solstice → rut (choix, d'après les dates) | gestation (source) | mise bas obtenue à ~50° N | réel |
|---|---|---|---|---|
| cerf | ~100 j (rut ~1ᵉʳ octobre) | 233 j | ~22 mai | fin mai-juin (Rùm, NZ ramené à l'hémisphère nord) |
| renne | ~115 j (mi-octobre) | 228 j | ~31 mai | 15 mai-14 juin |
| aurochs (bison) | ~45 j (début août) | 285 j | ~10 mai | médiane début mai |

**Choix non sourcés** : les délais (lus sur des dates de rut, pas sur un mécanisme) ; la même
fenêtre de mise bas (30 j) ; les conceptions perdues entre rut et mise bas : aucune hors la mort de
la mère (pas d'avortement de faim).
**Ce que ça change, attendu** : la mise bas tombe après l'hiver au lieu d'après le reverdissement
(quelques jours d'écart en pays à hiver) ; les mailles sans saison mettent bas une fois par an au
lieu d'en continu ; c lu en automne (haut) plutôt qu'au printemps (bas) : **la dépendance aux
réserves s'affaiblit là où l'hiver affame** (forêt 1337 : c = 0,27 au printemps) — c'est ce que disent
les sources (Svalbard : la graisse joue peu sur la conception), mais c'est un changement de sens
pour B1 ; les jeunes nés de mères affamées meurent ensuite par le seuil de faim des jeunes.
Prédictions chiffrées et test rouge après validation.

**Questions de vision** : (1) les cervidés des tropiques (chital, cerf de Timor : naissances toute
l'année avec un pic ; pas de signal de durée du jour à l'équateur) ; (2) la gazelle (Mongolie :
saisonnière ; Thomson : rien trouvé) — hors du périmètre de CAP (savane, steppe).

**Décision de l'utilisateur (2026-11-08)** : mécanisme validé ; cervidés des tropiques hors de B1b
(limite écrite : ils suivent aussi le solstice ; voie future : conception étalée, freinée par les
réserves) ; gazelle hors de B1b (sa saison suit la pousse).

### B1b — implémentation et prédictions (écrites avant le banc, 2026-11-08)

`Species::breeding` (cerf 100 + 233 j, renne 115 + 228, aurochs 45 + 285), `fauna::photo_day`
(jours depuis le solstice d'été de la latitude ; nord : mi-année, sud : début d'année), `Herd.pregnant`
et `since_rut` (partagés et fusionnés comme les naissances à venir ; une mère morte emporte sa
gestation). Mises bas obtenues, en jours après le solstice : cerf 333 (~20 mai), renne 343 (~30 mai),
aurochs 330 (~17 mai) — *la table de conception disait 22 mai, 31 mai, 10 mai : corrigée ici*.
Instruments : les colonnes `greenup_*` lisent désormais le **rut** pour ces espèces.

Tests rouges vus échouer (`breeding` neutralisé = comportement de B1) :
`sans_hiver_les_faons_ne_mettent_pas_bas_avant_deux_ans` (104,4 adultes au second rut pour 96,2
survivants de départ : ~8 faons mûris avant 2 ans) ; `les_cerfs_mettent_bas_une_gestation_apres_le_rut`
(660 jours de croissance hors de la fenêtre). Adaptés à B1b : les tests de réserves et de maturité
lisent le rut ; les tests du reverdissement passent à la gazelle (seule espèce qui le suit encore).
Calculé : λ de cerfs repus en mode continu sous B1 = 1,266, saisonnier = 1,278 — la fuite des deux
exponentielles **ne change presque pas la vitesse** : le 0,79 de forêt 42 n'en venait pas.

**Banc** : mêmes 8 boîtes, 4 ans, Pi, témoin = B1 instrumenté (`out/bin/instr/`), variante B1b.
- **Q1** boîtes à saison où c = 1 au reverdissement (forêt 7, 2024, taïga ×4) : an 4 B1b ÷ B1 entre
  0,90 et 1,05 (mise bas décalée de quelques semaines, réserves pleines au rut comme au printemps) ;
- **Q2** forêt 42 (sans saison) : entre 0,95 et 1,10 (λ 1,266 → 1,278 par construction) ;
- **Q3** forêt 1337 : ≥ 1,0, jusqu'à 1,3 (c au rut d'automne bien au-dessus du 0,27 de printemps ;
  confiance faible : les petits naissent ensuite après l'hiver qui affame) ;
- **Q4** c moyen au rut ≥ 0,9 partout sauf forêt 1337 ; les naissances (`born`) d'une année tombent
  toutes dans une fenêtre de 30 jours par boîte.
Réfutée si une boîte sort de 0,85-1,30, ou si des naissances tombent hors fenêtre.
Seuil de décision : B1b gardé si Q4 tient et qu'aucune boîte n'est réfutée ; B1b est d'abord une
correction de réalisme (sources), le banc vérifie qu'il ne déplace rien d'inattendu.

### B1b — mesuré (Pi, `cap_nature` boîte 12 km, avec loups, départ j135, 4 ans ; témoin B1 instrumenté `8e42348`, variante `c2ef91b` ; `out/cha5/b1b/`)

| boîte | médiane du carré an 1 → an 4, B1 | B1b | an 4 B1b ÷ B1 | c moyen à l'ouverture de la saison B1 → B1b (rut) |
|---|---|---|---|---|
| forêt 42 (sans saison) | 11,5 / 14,1 / 15,8 / 17,2 | 9,5 / 11,5 / 13,0 / 14,9 | **0,87** | — → 0,99 |
| forêt 7 | 10,1 / 12,4 / 14,4 / 16,4 | 9,9 / 12,6 / 14,7 / 17,7 | 1,08 | 1,00 → 1,00 |
| forêt 1337 (moitié sans saison) | 9,6 / 10,3 / 9,8 / 9,6 | 8,1 / 7,7 / 8,0 / 7,7 | **0,80** | 0,33 → 0,95 |
| forêt 2024 | 9,9 / 12,3 / 13,6 / 15,3 | 9,6 / 12,2 / 14,4 / 17,1 | 1,12 | 1,00 → 1,00 |
| taïga 42 | 5,8 / 6,8 / 7,9 / 8,5 | 5,8 / 7,1 / 7,9 / 9,2 | 1,08 | 1,00 → 1,00 |
| taïga 7 | 6,2 / 6,8 / 8,6 / 8,4 | 6,2 / 7,1 / 7,9 / 9,1 | 1,09 | 1,00 → 1,00 |
| taïga 1337 | 7,4 / 6,1 / 6,9 / 8,0 | 7,4 / 6,1 / 7,2 / 8,7 | 1,08 | 0,94 → 0,95 |
| taïga 2024 | 5,7 / 6,5 / 6,8 / 8,5 | 5,7 / 9,1 / 7,5 / 8,8 | 1,04 | 1,00 → 1,00 |

- **Q4 tenue** : réserves au rut 0,95-1,00 ; sur les 8 boîtes, les naissances d'une année tombent dans
  une seule fenêtre de 30 jours (jours 380-415, 740-770, 1 100-1 135 après le départ).
- **Q1 réfutée dans sa lettre** : 1,04-1,12 au lieu de 0,90-1,05 (4 sur 6 au-dessus) ; sens commun :
  B1b un peu plus haut. Non expliqué (mise bas plus tardive : fin mai au lieu de février-mai).
- **Q2 réfutée** (0,87 au lieu de 0,95-1,10) et **Q3 réfutée** (0,80, sous le seuil de 0,85). Lecture :
  l'écart est **déjà là à l'an 1** (forêt 42 : 9,5 contre 11,5 ; 1337 : 8,1 contre 9,6), puis la
  croissance d'une année à l'autre est la même (forêt 42 : +21, +13, +15 % contre +23, +12, +9 %).
  Sous B1, les mailles sans saison faisaient naître **dès le départ** ; sous B1b, le premier rut est au
  jour 145 après le départ et les premières naissances au jour ~380. Les troupeaux posés au jour 135
  (mi-mai) sont des adultes **sans gestation** : la cohorte de leur premier printemps est perdue. Le
  banc a mesuré un défaut de **l'état initial** (point 7 du débat : départ tout adultes), pas de B1b.
  Forêt 1337 reste ensuite plate à ~7,7-8,0 (B1 : ~9,6-10) avec des réserves à 0,92-0,96 toute
  l'année : ce n'est pas la faim qui la borne — probablement les loups (8-12, ~18 cerfs par loup et
  par an, du même ordre que la croissance) ; un niveau plus bas au départ y reste plus bas.
- **Correction d'une lecture précédente** : « forêt 1337, l'hiver y affame déjà » (instruments) était
  faux : le c = 0,27-0,33 au reverdissement ne concernait que les troupeaux des quelques mailles à
  saison ; la boîte entière vit à c ≈ 0,94.
- Suite complète (`c2ef91b`) : 323 verts, 2 rouges connus.

**Ce que j'ai pu manquer** : l'état initial (troupeaux sans gestation ni structure d'âge) pèse sur
toute comparaison qui change le calendrier ; les deux réfutations de suite (Q2, Q3) appellent une
contre-lecture (règle) ; l'écart de Q1 (+4 à +12 %) n'est pas expliqué ; la scène à humains n'est pas
mesurée (le cheptel domestiqué, les naissances que voient les chasseurs).

## Question de vision : comment le monde commence (posée par l'utilisateur, 2026-11-08)

Née de B1b (troupeaux posés à la mi-mai sans gestation : une cohorte perdue). Lu dans le code :
- **Faune** : posée sans passé — adultes seuls, réserves pleines, ni jeunes, ni subadultes, ni
  gestation (`spawn_heads`, `Herd::new`) ; 25 têtes par site ; 4 meutes de 5 ; une maille jamais vue
  du champ naît au jour 0 à 11 têtes /km², puis est rejouée.
- **Flore** : posée **avec** un passé — le fourrage sur pied d'une maille est une année de pousse
  rejouée **sans broutage** (`fresh_stock`) ; la biomasse des tuiles sort du worldgen.
- **Humains** (`spawn_agent`) : mélange — âges adultes tirés, immunité acquise (`Illness::founder`),
  savoir-faire à moitié de leur plafond (`Skills::founder`) : un passé supposé ; mais ni parents, ni
  enfants, ni mémoire des lieux, ni technique, ni clan, ni foi : aucun passé.
Aujourd'hui, le départ n'est donc ni une genèse ni une continuité : chaque système a son choix.
Réponse de l'utilisateur attendue.

**Décision de l'utilisateur (2026-11-08)** : la nature commence par un **rodage** (le monde vit N années
par ses propres lois avant le premier jour observé) ; les humains sont **une bande qui arrive** (passé
de personnes, rien du lieu) — « ça rouvre des chantiers, mais c'est nécessaire à ce stade ». Ordre :
finir ce qui borne le gibier (flore, faim progressive), puis un chantier « départ du monde » ; B1b
gardé, les écarts des premières années mis sur le compte de l'état initial. Contre-lecture demandée
sur l'ensemble. Non tranché : ce que la bande sait en arrivant (rien, ou le savoir-faire d'un peuple
de chasseurs-cueilleurs).

## Débat (2026-11-08, contre-lecture de B1b et du départ du monde, contradicteur Opus)

Mesures gratuites faites sur les CSV de `out/cha5/b1b/` (têtes **totales**, pas la médiane du carré) :

| boîte | têtes après la 1ʳᵉ / 2ᵉ / 3ᵉ impulsion de naissances, B1 | B1b | B1b ÷ B1 à la 3ᵉ | reverdissements refusés sous B1 (têtes, 4 ans) |
|---|---|---|---|---|
| forêt 7 | 2 020 / 2 309 / 2 652 | 2 037 / 2 395 / 2 867 | 1,08 | 1 109 |
| forêt 2024 | 1 997 / 2 221 / 2 513 | 2 014 / 2 352 / 2 792 | 1,11 | 1 679 |
| taïga 42 | 1 985 / 2 314 / 2 603 | 1 994 / 2 305 / 2 736 | 1,05 | 1 279 |
| taïga 7 | 1 927 / 2 091 / 2 231 | 1 993 / 2 256 / 2 683 | 1,20 | 2 421 |
| taïga 1337 | 1 048 / 1 131 / 1 345 | 1 023 / 1 188 / 1 450 | 1,08 | 393 |
| taïga 2024 | 1 892 / 2 035 / 2 375 | 1 993 / 2 251 / 2 725 | 1,15 | 2 556 |

Forêt 42 et 1337 (mode continu sous B1, pas d'impulsion) : têtes à l'an 4, B1b ÷ B1 = 0,77 et 0,71 ;
croissance nette des ans 2-4 sous B1b plus basse en forêt 42 (528/457/557 contre 579/601/653).

1. **« Q2-Q3 réfutées par l'état initial » n'est qu'à moitié vrai.** → **Retenu, lecture corrigée** :
   dans les boîtes à saison, **aucune cohorte n'est perdue** (après la 1ʳᵉ impulsion, B1 et B1b sont à
   ±5 %) ; B1 naissait vers les jours 260-355 du départ, B1b vers 380-420. Le déficit des têtes à
   l'an 4 vient de **la phase** : B1 a vu 4 impulsions dans l'horizon, B1b 3. L'état initial ne pèse
   que dans les boîtes sans saison, où B1 faisait naître dès le jour 0, mêlé au retrait du mode continu.
2. **Q1 (+4 à +12 %) non expliqué.** → **Retenu, mesuré** : à phase égale, B1b est **plus haut de 5 à
   20 %** dans les boîtes à saison, et l'écart suit à peu près les reverdissements refusés sous B1
   (taïga 7 : 2 421 têtes refusées, +20 % ; taïga 1337 : 393, +8 % — rang imparfait). Lecture : sous B1,
   une fusion prenait le `since_birth_season` le plus petit et privait de saison la part qui ne l'avait
   pas eue ; sous B1b, le calendrier est commun (même hémisphère), rien n'est refusé. **Défaut de B1
   corrigé par B1b**, pas un effet propre de la photopériode. Et la médiane du carré trompait : sur les
   têtes totales à l'an 4, B1b est **plus bas** (0,85-0,98) par la phase.
3. **Forêt 1337, « probablement les loups ».** → **Retenu, non expliqué** : croissance nette moins
   prédation positive (+90 à +130 par an sous B1b) pour des têtes totales plates (1 067 → 1 059) : il
   manque un flux (dissous, sortie du monde suivi ?). À lire au bilan avant toute affirmation.
4. **Cas limites.** Q4 vraie par construction → c'est un test (`les_cerfs_mettent_bas_…`), plus un
   critère de banc. La latitude ne joue que par l'hémisphère : le rut tombe le même jour de 30° à 70° N,
   alors que le réel met bas plus tard au nord (Loe : Norvège contre France ; à sourcer en jours) →
   **retenu** (limite écrite). Pas de test de l'hémisphère sud ni de la fusion de `pregnant`/`since_rut`
   → **retenu**, à ajouter. Les mailles du champ rejouées depuis le jour 0 ont leurs ruts d'avant le
   départ, les troupeaux de `populate` non : **deux états initiaux coexistent** → retenu pour le chantier
   « départ du monde ».
5. **Rodage** : tant que le gibier n'a pas de borne, choisir N règle une densité ; un couple loups-cerfs
   peut sortir effondré ou à une phase de cycle tirée ; rodage de quelle étendue (le champ dormant n'a
   pas de loups, la boîte rodée en a) ; coût et invalidation à chaque commit. → **Retenu** pour le
   chantier « départ du monde » : critère écrit d'avance, N et 2N donnent le même minimum et la même
   médiane sur 4 seeds ; même étendue et mêmes lois que le monde observé.
6. **La bande qui arrive** : immunité acquise (`Illness::founder`) qui suppose les maladies du lieu ;
   adultes seuls (l'artefact de B1b chez les humains) ; date d'arrivée qui pèse. → **Retenu** pour le
   chantier : enfants, grossesses, parenté ; immunité des maladies **portées**, pas de celles du lieu ;
   date affichée et variée.
7. **L'ordre** : chaque banc des étapes suivantes garde l'artefact de l'an 1. → **Retenu** : les bancs
   suivants se jugent **à phase égale** (après le même nombre d'impulsions) et sur la croissance entre
   impulsions (règle 8), têtes totales à côté de la médiane du carré. Proposition à l'utilisateur :
   poser d'ici là les troupeaux avec la structure d'âge stable de leurs propres lois (non retenue sans
   son accord : c'est déjà un morceau du départ du monde).

**Décision de l'utilisateur (2026-11-08)** : l'état initial reste tel quel jusqu'au chantier « départ du
monde » ; les bancs des étapes suivantes se jugent à phase égale, sur les têtes totales.
Point 3 du débat, lu au bilan (forêt 1337, `out/cha5/b1b/`) : le flux manquant est **`dissolved`** — les
bêtes seules qui meurent entières sous une tête (GRP-1c), 96-162 têtes par an, autant que la
prédation (143-214) ; il est compté brut (l'arrondi vers le haut des bêtes gardées est dans
`growth`). Le bilan ferme (an 2 : 297 − 143 − 154 = 0 ; B1b an 2 : 326 − 195 − 129 = +2). Forêt 1337
est plate parce que naissances ≈ prédation + dissous ; ce qui fixe son niveau n'est pas lu.

**Décision de l'utilisateur (2026-11-08, soir)** : plan validé — deux tests manquants (hémisphère sud,
fusion des gestations), puis B2 la flore qui se souvient du broutage, B3 la faim progressive, puis la
validation 5 ans. « Je te laisse la main cette nuit. »

## B2 — la flore qui se souvient : lecture des sources (2026-11-08, nuit)

Code (`Rangeland::stock`, `grow_one_day`) : `stock(j+1) = stock(j) × e^(−1/300) + pousse du jour`, la
pousse ne dépendant que du biome et du jour — aucune mémoire du broutage. Sources (`../SOURCES.md`,
« Repousse après broutage ») :
- **Herbe** : à broutage modéré, la repousse **compense** (Serengeti ~60 % du mangé remplacé dans
  l'année ; Konza-Kruger : aucune relation entre intensité 10-60 % et production). Le seuil de
  surpâturage n'est pas chiffré. **Pas d'écart démontré** avec la production fixe du modèle aux
  charges mesurées (0,2-0,4).
- **Rameaux en forêt** : production des arbustes peu touchée (Isle Royale 0,4 contre 0,3 Mg/ha/an,
  non significatif) ; ce qui change sur des décennies, c'est la **strate des jeunes arbres** (sapin
  24 → 2 Mg/ha ; régénération impossible au-delà de 4 à 20 cerfs /km² selon les sites). Mécanisme lent
  et structurel (la forêt elle-même), non chiffré en fourrage.
- **Lichen** : la seule mémoire **forte et chiffrée** — croissance logistique, ~11 %/an à faible
  biomasse, rendement maximal ~175 kg/ha/an vers 2 600-2 800 kg/ha, climax ~7 000 kg/ha en ~100 ans ;
  Saint-Matthew : 6-12 % de la biomasse témoin des décennies après. Vérifié par calcul : une
  logistique r = 0,1 /an, K = 7 000 kg/ha donne un rendement maximal de rK/4 = 175 kg/ha/an à K/2 :
  les trois chiffres de Kumpula sont cohérents entre eux.

**Conclusion** : pour le **cerf en forêt** (la boîte de référence de CAP), les sources ne montrent
**pas** de mémoire de la flore aux charges du modèle ; B2 n'y bornerait rien, et le fourrage
accessible non sourcé (55 cerfs /km² de capacité) reste l'écart de niveau. La mémoire réelle est
celle du **lichen** (renne, taïga et toundra, fourrage d'hiver) et, sur des décennies, de la
régénération forestière.

**Proposition B2 (à valider, aucun code)** : un compartiment **lichen** dans les mailles de taïga et de
toundra — biomasse sur pied qui croît en logistique (r = 0,1 /an, K = 7 000 kg/ha, sourcés), broutée
**l'hiver** par le renne (la pousse d'herbe reste l'été) : manger le lichen, c'est manger ce qui
produit. Ce qu'il faut décider : (1) part du lichen dans la ration d'hiver du renne (non sourcée
ici) ; (2) part de la maille couverte de forêt à lichens ; (3) son lien avec la neige (accès au
lichen sous la neige, chantier NEI) — ce qui plaide pour faire B2-lichen **avec ou après NEI**.
La régénération forestière (décennies) relève d'un chantier flore à part.
**Je ne l'implémente pas cette nuit** : trois choix de modèle sans source, et un lien avec la neige
dont l'utilisateur a fait un chantier. Je passe à B3 (la faim progressive).

## B3 — la faim progressive : lecture des sources (2026-11-08, nuit)

Sources : `../SOURCES.md`, « Réponse fonctionnelle des herbivores ». Ce qu'elles mesurent est le taux
d'ingestion **instantané sur une parcelle** (g/min selon g/m² de la parcelle), pas l'ingestion
quotidienne selon la biomasse **moyenne** d'une maille de 4 km². Deux traductions manquent : la
répartition du fourrage dans la maille (les bêtes choisissent leurs parcelles : le wapiti vise
~1 200 kg/ha) et le temps de pâturage qu'elles allongent quand l'herbe est rase (bovins 9-10 h/j,
plafond non trouvé). Ordres de grandeur, calculés : le stock de la maille sans broutage vaut, en
forêt tempérée, 60 g/m²/an × 300/360 ≈ 50 g/m² ; avec b = 2-3 g/m² (cervidés de 42-53 kg),
l'ingestion instantanée y vaut 94-96 % du maximum et ne tombe à moitié qu'à 2-3 g/m² : **pour le
cerf, la marche « ration entière puis rien » du modèle est proche du type II à cette échelle**. Pour
le bison, le wapiti adulte et le renne (b = 32-160 g/m²), appliquer b à la moyenne de la maille
donnerait 24-60 % de la ration **sans broutage** : une erreur d'échelle (b de parcelle sur moyenne de
paysage), pas un résultat.

**Conclusion** : B3 ne bornerait pas le cerf en forêt (b trop petit devant le stock) ; pour les grands
brouteurs, la traduction parcelle → maille et le temps de pâturage sont à modéliser avant (mécanisme :
distribution des parcelles dans la maille et budget de temps). **Pas de code cette nuit** : aucune
traduction sourcée, et l'effet sur la boîte de référence (cerf, forêt) serait nul par construction.

## Ce que B2 et B3 disent ensemble (2026-11-08, nuit)

Les sources trouvées ne donnent, **pour le cerf en forêt**, ni mémoire de la flore aux charges du
modèle, ni faim progressive au-dessus de quelques g/m². Ce qui reste comme bornes réelles du cerf :
la neige et l'hiver (NEI), la prédation (Sinclair : sous 150 kg, les ongulés sont bornés par le haut ;
il manque le lynx, l'ours, la prédation des nouveau-nés, et la sélection des proies faibles par le
loup), la maladie, et le **niveau du fourrage accessible** (non sourcé, capacité 55 /km²). Question
pour l'utilisateur au réveil : l'ordre suivant (proposition : sélection des proies par le loup et
prédateurs des faons ; puis NEI).

## Validation du champ sur 5 ans — prédictions (écrites avant, 2026-11-08, nuit)

Instrument (observation seule) : `longue` écrit dans `<out>.faune.csv` les têtes endormies et
réveillées du jour, les têtes dormantes, et les têtes créées et la croissance cumulées du champ.
Essai (dev, seed 42 tempéré, 21 jours, `fafa2c5` + instrument) : **les deux bilans ferment** —
vivants : Δ têtes = croît − ôté − dissous − endormis + réveillés à 0,1 tête par jour ; dormants =
créées + croissance du champ + endormies − réveillées à 0,1 tête près.

Régime : `longue` 5 ans, seeds 42, 7, 1337, 2024 × tempéré et froid, départ j135, une bande, Pi,
binaire de `main` (B1 + B1b + instrument). Témoin du début de CHA-5 : `longue-instr` (f255a73, avant
le champ), ans 3-5 : 100-300 têtes près du camp sur 5 runs sur 8.
- **V1** bilan des vivants : écart cumulé ≤ 1 % des flux sur 5 ans, 8/8 ;
- **V2** bilan des dormants : idem, 8/8 ;
- **V3** gibier perçu : têtes à 10 km du point de départ, médiane de l'an 5 ≥ 1 000 (≥ 3 /km²) sur
  8/8, et ≤ 16 000 (~50 /km², trois fois la boîte forêt de B1b à l'an 4) ;
- **V4** les humains : aucune extinction de plus que le témoin ; têtes chassées par an au-dessus du
  témoin là où la chasse manquait ;
- **V5** coût : 5 ans en moins de ~4 h par run sur la Pi (4 en parallèle).
Réfutée si un bilan s'écarte de plus de 1 % ou si le gibier perçu tombe sous 1 000 têtes sur une run.
Ce que ce banc ne voit pas : l'équilibre (le gibier n'est pas borné), deux foyers, plus de 5 ans, le
rodage (DEP).

### Validation 5 ans — premier essai arrêté par la mémoire (Pi, `6b10426`, `out/cha5/val/essai1/` sur la Pi)

7 runs sur 8 se sont arrêtées sur le plafond de `longue` (1 700 Mo), entre 1,4 et 3,2 ans ; seule
froid 1337 (gibier bas, 1 300-3 500 têtes) a fait ses 5 ans (0,5 h, RSS 851 Mo). Le **débit** n'est
pas le problème : 12-45 tps, 0,2 h pour ~1,6 an (V5 tenue sur le temps). La **mémoire** l'est :
- le témoin d'avant le champ (`t5_*`, f255a73) plafonnait à ~1 090-1 100 Mo une fois le cache de
  chunks plein (16 384, dès le jour ~360) ;
- avec le champ, tempéré 42 : 1 317 Mo au jour 361, 1 489 au jour 451 (cache plein), **1 626 au jour
  541** — **+137 Mo en 90 jours après le plafond du cache**, avec 2 400-3 600 troupeaux ;
- les troupeaux ne chargent plus de chunks (CHA-5, coût) ; ce qui croît n'est pas identifié. Pas
  `FaunaStats` (feature absente) ni les pistes (élaguées par troupeau vivant). Candidats non mesurés :
  caches du monde sans éviction (`ground_cache`, `masks`, `deltas`), archétypes de `hecs` sous les
  scissions et fusions (milliers par jour). À profiler (chantier PERF) : la machine de déploiement a
  2,9 Go.
Relancé (2026-11-09, 00 h 38) avec le plafond à 2 500 Mo, 3 runs en parallèle, pour lire V1-V3.
Relevé mémoire (dev, `longue` 42 tempéré, 240 jours, `cache_lens` + troupeaux + pistes + champ, tous
les 30 jours, `out/cha5/mem/mem.err`) : la RSS suit les **chunks résidents** (4 769 → 13 980 ;
338 → 1 115 Mo, ~75-80 Ko par chunk) ; les autres caches restent petits (sol 78 000 entrées,
humidité 83 000, sources 25 000 : quelques Mo ; pistes 31 000-47 000 points ; 2 400-3 000 troupeaux ;
deltas d'éviction 0 tant que le cache n'est pas plein). Avant le plafond, le champ ne fait donc pas
croître la mémoire par lui-même ; la croissance **après** le plafond (vue sur la Pi) n'est pas
couverte par ce relevé — suspect : les deltas d'éviction, qui n'apparaissent qu'avec le cache plein.

### Validation 5 ans — mesuré (Pi, `6b10426`, plafond 2 500 Mo, `out/cha5/val/`, 2026-11-09)

| run | jours atteints (arrêt) | V1 écart des vivants | V2 dormants | têtes à 10 km, médiane par an | chasse (têtes/an) | pop. début → fin | RSS fin d'an (Mo) |
|---|---|---|---|---|---|---|---|
| tempéré 42 | 950 (mémoire) | 0,005 % | 0,000 % | 7 950 / 14 317 / **22 848** | 145-339 | 40 → 53 | 1 315 / 1 955 / 2 500 |
| tempéré 7 | 1 213 (mémoire) | 0,005 % | 0,000 % | 11 141 / 14 477 / 16 004 / **18 522** | 99 → 11 | 40 → 50 | 1 406 → 2 501 |
| tempéré 1337 | 1 800 (horizon) | 0,002 % | 0,000 % | 4 679-8 329 | 194-384 | 40 → 63 | 703 → 2 151 |
| tempéré 2024 | 1 297 (mémoire) | 0,018 % | 0,000 % | 9 369 → 14 579 | 145-1 380 | 40 → 60 | 1 403 → 2 500 |
| froid 42 | 1 792 (mémoire) | 0,001 % | 0,000 % | 4 431-7 242 | 427-1 331 | 60 → 70 | 1 358 → 2 500 |
| froid 7 | 938 (mémoire) | 0,008 % | 0,000 % | 6 643-13 803 | 37-140 | 60 → 62 | 1 445 → 2 502 |
| froid 1337 | 1 800 (horizon) | 0,005 % | 0,001 % | 1 179-2 731 | 77-417 | 60 → 94 | 466 → 940 |
| froid 2024 | 1 554 (mémoire) | 0,000 % | 0,000 % | 6 720-12 793 | 56-602 | 60 → 76 | 1 368 → 2 500 |

- **V1 et V2 tenues, 8/8** : les deux bilans ferment à 0,02 % au plus sur 1-5 ans (le champ ne crée
  ni ne perd de têtes).
- **V3 bas tenue (8/8 ≥ 1 000 ; minimum 1 179, froid 1337 an 5)** — le témoin d'avant le champ avait
  100-300 têtes sur 5 runs sur 8 : **le défaut d'origine de CHA-5 est corrigé**. **V3 haut réfutée sur
  2 runs** : tempéré 42 à l'an 3 (22 848 têtes, ~73 /km²) et tempéré 7 à l'an 4 (18 522, ~59 /km²).
  Lecture : autour du camp, la demande atteint puis dépasse la production (tempéré 42, jour 841 :
  92 000 kg/j demandés pour 60 000 produits ; satiété 0,57) — le gibier perçu monte jusqu'à la
  capacité du fourrage, qui n'est pas sourcée (55 /km² en forêt). Les mailles du champ rejouées sans
  loups (décision Q1 a) y contribuent probablement. C'est le défaut de niveau déjà connu, rendu
  visible, pas un défaut du champ.
- **V4 tenue** : aucune extinction ; la population croît sur les 8 runs ; chasse de 11 à 1 380 têtes
  par an (le témoin : 0,03-0,07 tête par jour, soit 11-26 par an, là où la chasse manquait).
- **V5 réfutée sur la mémoire** : 6 runs sur 8 s'arrêtent au plafond de 2 500 Mo entre 2,6 et 5 ans ;
  la RSS croît de **~400-600 Mo par an** (froid 1337, gibier bas : ~120 Mo par an). Le débit est bon
  (5 ans en 0,4-0,6 h sur la Pi). La machine de déploiement a 2,9 Go : **le champ, tel quel, ne tient
  pas un serveur 24/7**. Cause non identifiée (avant le plafond du cache : les chunks, ~80 Ko chacun ;
  après : non mesuré, la croissance suit la densité de gibier).

**Ce que j'ai pu manquer** : les têtes à 10 km se mesurent autour du point de départ, pas du camp qui
se déplace ; la réfutation haute de V3 est jugée contre une borne que j'ai tirée de la boîte avec
loups, alors que les mailles du champ vivent sans loups ; la croissance de la mémoire peut venir de
la faune (troupeaux, `hecs`) ou du monde (deltas d'éviction) — un relevé `cache_lens` sur une run
qui dépasse le plafond du cache le dira (l'instrument est prêt, `longue` l'écrit sur stderr).

### La mémoire — relevé des caches (Pi, `longue` 42 tempéré, 3 ans, `e916750`, `out/cha5/mem/` sur la Pi)

Cache de chunks plein au jour 450 (16 384). Ensuite, en 630 jours : RSS **1 488 → 2 791 Mo** (+1,3 Go),
alors que les deltas d'éviction restent à **0**, les sources passent de 28 000 à 56 000 entrées,
l'humidité de 86 000 à 139 000, le sol de 82 000 à 134 000, les repousses de 4 000 à 8 700, les
mailles dormantes de 165 à 410, les troupeaux restent à 2 900-4 200, les pistes à 25 000-39 000
points. Aucun de ces comptes ne pèse 1,3 Go (quelques dizaines de Mo au plus, ordre de grandeur) :
**ce qui croît n'est dans aucun cache compté**. Hypothèse suivante : la fragmentation du tas (chunks
de ~80 Ko évincés et régénérés en continu, scissions et fusions de troupeaux) — test : les gros blocs
servis par `mmap` (`MALLOC_MMAP_THRESHOLD_=65536`), même run.

### La mémoire — la fuite trouvée et corrigée (2026-11-09, nuit)

Compteur du tas par classe de taille (`longue`, allocateur qui compte, observation seule) : la
croissance est faite de **petits blocs de 257-512 octets**, ~2 Mo et ~3 500 blocs par jour, 2,5
millions au jour 720 (741 Mo) — la forme des nœuds d'une `BTreeMap` à clé `u64` et valeur de 16 octets
qui ne fait que grossir. Ni la mémoire des humains (sources, cellules, lieux : comptés, stables), ni
les caches du pâturage, ni la fragmentation (`MALLOC_MMAP_THRESHOLD_` : même croissance, trajectoire
identique). C'est **`Sim::herd_births`** : une table d'observation des diagnostics de CHA-5 (« que le
banc lit et vide ») qu'**aucun banc ne lit plus** ; elle reçoit une entrée par troupeau né (scission,
réveil), soit des milliers par jour depuis GRP-1b et le champ, et n'est jamais vidée. **Bug, retiré**
(aucun lecteur). Vérifié (dev, `longue` 42 tempéré) : blocs de 257-512 octets 80 Mo au jour 120 →
**10 Mo, stables** du jour 90 au jour 120 ; RSS 803 → 735 Mo au jour 120 ; trajectoire identique au
bit sur 100 jours. Pas de test rouge : la structure n'a plus d'existence ; le compteur du tas reste
dans `longue` pour la suite.

### Validation 5 ans — mesuré après le correctif (Pi, `ef904f0`, `out/cha5/val2/`, 2026-11-09)

Les 8 runs vont au bout des 5 ans (0,4-0,8 h chacune sur la Pi).

| run | V1 | V2 | têtes à 10 km, médiane par an | satiété médiane par an | chasse (têtes/an) | pop. | RSS fin d'an (Mo) |
|---|---|---|---|---|---|---|---|
| tempéré 42 | 0,000 % | 0,000 % | 7 950 / 14 317 / **21 131** / 14 145 / 16 339 | 0,91 → 0,76 | 145-357 | 40 → 61 | 1 041 → 1 111 |
| tempéré 7 | 0,001 % | 0,000 % | 11 141 / 14 477 / 16 004 / **16 600** / 13 458 | 0,99 → 0,75 | 42-99 | 40 → 58 | 1 112 → 1 115 |
| tempéré 1337 | 0,002 % | 0,000 % | 4 679-8 329 | 0,91 → 0,77 | 194-384 | 40 → 63 | 561 → 1 091 |
| tempéré 2024 | 0,010 % | 0,000 % | 9 369 / 12 279 / 14 367 / 14 385 / 14 014 | 0,94 → 0,62 | 145-1 465 | 40 → 70 | 1 120 → 1 136 |
| froid 42 | 0,001 % | 0,000 % | 4 431-7 242 | 0,87 → 0,71 | 427-1 331 | 60 → 70 | 1 114 → 1 115 |
| froid 7 | 0,005 % | 0,000 % | 6 249-13 803 | 0,90 → 0,71 | 62-367 | 60 → 69 | 1 107 → 1 146 |
| froid 1337 | 0,005 % | 0,001 % | 1 179-2 731 | 0,66-0,78 | 77-417 | 60 → 94 | 429 → 801 |
| froid 2024 | 0,000 % | 0,000 % | 6 720-12 793 | 0,88 → 0,75 | 56-602 | 60 → 82 | 1 107 → 1 118 |

- **V1, V2 tenues 8/8** (≤ 0,01 %). **V3 bas tenue 8/8** (≥ 1 179). **V3 haut réfutée sur 2 runs, une
  année chacune** (21 131 et 16 600 pour ≤ 16 000) ; ailleurs ≤ 16 339. **V4 tenue** (aucune
  extinction, la population croît partout, 40 → 58-70 en tempéré, 60 → 69-94 en froid). **V5 tenue**
  (5 ans en moins d'1 h ; RSS en plateau à ~1,1 Go une fois le cache de chunks plein, comme le témoin
  d'avant le champ).
- **Ce qui change de lecture** : autour des humains, le gibier perçu **ne croît plus sans fin** — il
  plafonne dès l'an 3 (tempéré 2024 : 14 367 / 14 385 / 14 014 ; tempéré 42 retombe de 21 131 à
  14-16 000) avec une satiété de 0,62-0,77 : **la borne est le fourrage**, au niveau de sa capacité
  (~45-67 têtes /km² en forêt tempérée, contre 10-35 réels sans loups). Dans la boîte sans humains
  (B1b), le gibier croît encore à l'an 4 à 15-18 /km² : le champ, qui rejoue des mailles sans loups
  depuis le jour 0, y arrive plus vite. Le niveau reste celui du fourrage accessible non sourcé.

**Ce que j'ai pu manquer** : le gibier perçu est mesuré autour du point de départ, pas du camp ; les
mailles du champ vivent sans loups (Q1 a), ce qui hâte la borne par le fourrage — la part des loups
dans le niveau n'est pas mesurée ici ; une seule bande ; 5 ans.

## Clôture (2026-11-09, décision de l'utilisateur)

CHA-5 est clos. **Livré** : le champ par maille (`field.rs` : les mailles hors de vue dorment et sont
rejouées, l'effacement et l'immigration de gibier retirés) ; son coût (×2,9, les troupeaux lisent le
sol à l'échelle du chunk) ; B1 (maturité selon les réserves, `19f5a9b`) ; B1b (naissances par la
durée du jour, `c2ef91b`) ; les instruments de la démographie et du bilan du champ ; le correctif de
la fuite mémoire (`ef904f0`). **Mesuré** : validation 5 ans tenue (8 runs, Pi, `ef904f0`) — bilans
fermés à 0,01 %, gibier perçu ≥ 1 179 têtes à 10 km (témoin 100-300), borné par le fourrage dès l'an 3,
5 ans en moins d'1 h, mémoire en plateau à ~1,1 Go. **Non fait, renvoyé** : B2 (lichen) avec NEI ; B3
(réponse fonctionnelle de parcelle → maille) sans source de traduction ; les bornes restantes du
gibier — prédation par âge et prédateurs des faons, maladie, niveau du fourrage accessible (non
sourcé, 45-67 têtes /km² en forêt contre 10-35 réels sans loups) — à ouvrir comme chantiers ; le
départ du monde (DEP). **Limites écrites** : mailles dormantes sans loups (Q1 a) ; renne dormant
immobile ; cervidés des tropiques calés sur le solstice ; rut à la même date à toutes les latitudes
d'un hémisphère ; état initial sans gestation ni structure d'âge (DEP).
