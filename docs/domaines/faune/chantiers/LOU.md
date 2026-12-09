# LOU — les loups loin des humains : la porte B

Ouvert le 2026-11-25 (décision de l'utilisateur, `docs/CADRAGE.md` §33.2 : la porte B des loups avant le rodage DEP-a).
Prolonge LCH (suspendu le 2026-11-09, `LCH.md`) et AGR (« Questions à l'utilisateur », point 2 ; contre-lecture du
2026-11-25, point 3). Type **B** (règle 11) : un mécanisme absent, la prédation dans le champ agrégé.

## Cap

Bloc lu par le garde-fou (`.claude/garde/garde.py`, règle de l'utilisateur du 2026-12-07). Seul l'utilisateur
accorde une dérogation ; Claude n'y écrit que ce qu'il a décidé.
- **Statut** : ouvert
- **Sert** : la voie B des loups et des lions (meutes entières loin des humains), pour une nature qui tienne le coût du
  globe (J2) ; jugée au mécanisme contre le modèle fin (CADRAGE §41), figé en pause comme référence (§50.1).
- **Ouvert le** : 2026-11-25 ; recadré sur la voie B le 2026-12-09 (§50)
- **Échéance** : 2026-12-16
- **Critère de fin** : dans la boîte fermée (4 seeds × 2 tirages), la voie B reproduit la réponse fonctionnelle et la
  réponse numérique du modèle fin dans la tolérance écrite avant B0, même signe d'effet sur les effectifs ; puis une
  run de 60 ans sur l'île tient sans dérive (prédateurs, cerfs, aurochs : pente sous 2 % par an aux ans 46-60) et
  tourne en moins de 24 h sur la Pi (§50.3, seuils §51.3).
- **Chaîne** : voie B (le modèle fin est en pause, ses limites écrites ci-dessous)
- **Profondeur** : 1
- **Profondeur autorisée** : 1
- **Dernier point de cap** : 5281929 (2026-12-09, le gibier passe d'un compte à l'autre)
- **Dérogations** : 2026-12-09 (§50.1) : la frontière gardée au bout haut sans tenir la règle des deux bouts.
  2026-12-09 (§52) : 3 prédictions réfutées (M2, B2, montage) ; LOU continue, le gibier passe d'un compte à l'autre
  avant de refaire B0 ; échéance et profondeur inchangées.

## But et forme

Les loups et les lions loin des humains, en **voie B** : des meutes entières sur tout le domaine, qui vont de maille en
maille et chassent dans le compte de la maille (CADRAGE §34.2, §42), posées selon les proies (§41.3). La voie B se
juge **au mécanisme** contre le modèle fin, sur la même boîte (B0) : réponse fonctionnelle (prises par prédateur selon
la densité de proies) et réponse numérique (jeunes et morts des meutes selon les prises), même instrument des deux
côtés (§41.1). Elle sert la nature du globe (J2, `docs/PLAN.md` §6) : une nature qui tienne son coût.

## Ce qui est acquis (détail et chiffres : `LOU-historique.md`)

- **(a)** Les loups retiennent les cerfs qui dominent de 13-17 %, ne touchent pas les aurochs qui dominent, écrasent
  l'espèce qui perd ; sans loups, cerfs et aurochs ne coexistent pas (→ HAB).
- **(b)** Dans le modèle fin, l'effet des prédateurs dépend du monde : cerfs −60 % sur la seed 42, effet nul sur 7 et
  2024 (§41).
- **(c) (i)** À découvert, une meute affamée trouve 3-11 % des cerfs et 14-40 % des aurochs qu'une rencontre sur gibier
  immobile lui donnerait (§43).
- **(c1)-(c5)**, corrections du modèle fin, chacune testée : rencontre à portée égale, errance dans le territoire,
  marquage (21 jours), installation hors des marques, lutte entre meutes (12 morts pour 121 rencontres). Leur effet sur
  la densité a d'abord été lu dans une phase de croissance (§45).
- **Outil de mesure** : runs jumelles (tirage de la faune séparé du monde), jugement par phases sur 60 ans ; bruit des
  jumelles sur les prédateurs 4-22 % aux ans 46-60, jusqu'à 250 têtes au pic quand loups et lions se disputent la boîte.
- **Le fond sans l'homme moderne** et le **bilan fermé de la boîte** : les prédateurs sortaient surtout par émigration
  (45-55 %), puis par le fond (30-45 %) ; leur nombre venait de la portée, de la part qui disperse et du fond, pas de la
  nourriture (§46).
- **Les dispersants voyagent** et partent **sans lutter avec leur meute** ; dans la **boîte fermée** (§47.3), presque
  tous s'installent à 10-13 km, 8-16 % meurent en route, surtout dans la lutte.
- **Morts entières, solitaires** (§48, banc des trois variantes, 1a27995) : partir seul ne retient pas les prédateurs ;
  départ plus lent, cerfs qui grossissent d'abord, puis tombent quand même (sous 300 têtes aux ans 26-33 contre 23-28) ;
  ensuite loups et lions vivent des aurochs (86-100 % des prises aux ans 46-60). Loups solitaires : installés à 6-10 km,
  16-30 % morts en route, 22-45 % des fixés sans compagnon. Défaut corrigé : un loup rejoignait un lion seul.
  **Lions en groupe** (§49.1, runs (c) refaites, 96c0fa3 ; R0 tenu bit à bit).
- **Territoires** : au plus 8-41 km² par meute dans la boîte, contre 137-1 676 sur le terrain ; 14-32 prédateurs aux
  100 km² aux ans 46-60 ; aurochs à 8-19 têtes /km², hors des fourchettes de terrain (l'amont est peut-être là).

## Limites connues du modèle fin

- Les cerfs disparaissent de la boîte fermée dans toutes les variantes mesurées.
- Prédateurs 5 à 25 fois plus denses que sur le terrain, territoires 5 à 100 fois trop petits.
- Les dispersants s'installent à 6-13 km (terrain : 90-130 km, des mois de route).
- La faim des loups ne monte pas quand les proies baissent (0,15-0,22 mort par loup-an aux ans 46-60).
- Lutte loup-lion et marques partagées entre espèces : règle des loups appliquée telle quelle, non sourcée.
- Constantes de lutte (`STRIFE_ODDS_PER_WOLF`, `STRIFE_DEATH`) non sourcées pour un loup seul face à une meute.
- Avec des lions qui dispersent en groupe, les loups solitaires disparaissent sur 3 seeds sur 4 (96c0fa3) : la
  compétition loup-lion est décidée par une règle de lutte non sourcée.
- La frontière (§49.3-6) n'agit qu'au bout haut ; gardée ainsi par décision (§50.1). Pourquoi les cerfs tiennent alors
  n'est pas mesuré (lutte au pic, repas pris dehors, aurochs qui doublent).

## Runs (c) refaites, lions en groupe : mesuré (96c0fa3, `out/solo2/`, `out/lou/lou_solo2.py`, 2026-12-08)

- **R0 tenu** : seed 42 (sans lions) identique bit à bit à (c) de 1a27995, tirages 0 et 1.
- **R1 tenu en partie** : aucun lion seul ne reçoit de compagnon ; installation des lions à 10,6-13,1 km (b : 9,8-13,8) ;
  morts en route des lions 7-19 % (b : 6-13 %), un peu plus haut.
- **R2 sans objet** : sur les 3 seeds à lions, **les loups disparaissent** (ans 46-60 : 0 loup sur 7 et 1337, 0 et 12
  sur 2024, aux deux tirages), et les lions tiennent la boîte (médiane 187-346). En (b), loups et lions coexistaient
  (loups 61-283). Les loups solitaires (morts en route 18-27 %, presque tous dans la lutte) perdent contre des lions
  qui dispersent en groupe ; la lutte et les marques entre espèces suivent la règle des loups, non sourcée.
- **Conséquence pour le banc de la frontière** (même témoin) : seule la seed 42 a des loups aux ans 46-60 ; les
  prédictions G1-G5 se liront pour les loups sur 42 seulement, et pour les lions sur 7, 1337, 2024. Question pour le
  point de cap : la lutte loup-lion et les marques partagées entre espèces.

## La faim passe la frontière (CADRAGE §49.3-6, deb2905) — fait, en pause avec le modèle fin (§50)

Conception, tests, pré-mortem : `LOU-historique.md`, sections « Le territoire selon les proies » et suivantes.
### Après le pré-mortem : la sortie qui dure, l'intruse qui ne marque pas (CADRAGE §49.4-6)

**Décisions de l'utilisateur** : l'audace est une sortie qui dure jusqu'au repas ou au retour sur ses terres ; l'intruse
ne marque pas ; les lions suivent la même règle.
**Code** : `Pack::foray` (0 chez elle, 1 sortie sur ses terres, 2 passée chez une voisine) ; la chance de partir
`1 − condition / niveau` n'est tirée que hors sortie ; en sortie, la marque d'une voisine n'arrête ni l'errance ni la
proie, et la meute ne marque pas sur la terre d'une voisine. Au niveau 0, rien ne change (marquage et murs identiques).
**Tests** (avant / après, montage `chez_la_voisine` ; sans mur, la meute passe 21,9 % de ses heures chez la voisine
depuis que l'intruse ne marque plus, contre 7,5 % quand elle prenait les mailles) :
- `une_meute_maigre_passe_la_frontiere` (réserves 0,25, niveau 1) : 0 → 10,6 % (48 % du sans-mur ; prédit « au moins
  la moitié », **réfuté de peu** ; seuil du test 30 %) ;
- `une_sortie_dure` (réserves 0,9, niveau 1) : tirage chaque heure 0,4 % → sortie 9,0 % (41 % ; prédit 60 %,
  **réfuté** ; seuil 25 %). La sortie finit au retour : la meute revenue tourne vers son centre avant de repartir ;
- `l_intruse_ne_marque_pas` : 11 mailles prises en 20 jours → 0.
**Instruments** (`cap_nature`) : colonnes `pk_c_lt20`, `pk_c_lt50` (part des meutes fixées sous 0,2 et 0,5 de
réserves), `pk_sortie` (en sortie), `repas`, `repas_dehors` (ticks où une meute fixée a tué, dont en sortie chez une
voisine) ; lignes `#v` (meute, an, espèce, jours, mailles visitées dans l'an, moyenne sur 90 jours, proies par km² dans
ces mailles, mailles partagées avec une autre meute dans l'an) : le domaine vital d'un relevé par jour, comme un collier
VHF. `terr_km2` est retiré (≈ 1 024 / meutes fixées, pré-mortem point 1).
**Banc** (révisé) : niveau 0 (tirage 0, avec rejeu bit à bit des colonnes communes contre `out/solo2/`, seeds 42 et 7,
pour le témoin et ses nouveaux instruments ; bruit du témoin pris sur les jumelles de `out/solo2/`), niveaux 0,2 et 1
(tirages 0 et 1), 4 seeds, 60 ans, boîte fermée, morts entières, solitaires : 20 runs.
**Prédictions** (remplacent F1-F5 ; jugées par espèce, bruit = écart des jumelles) :
- **G0** au niveau 0,2, moins de 1 % des jours-meutes sous 0,2 de réserves aux ans 46-60 sur 3/4 ; **décision écrite
  avant** : si c'est le cas, ce bout est nul par construction, la conclusion se lit au niveau 1 seul et on le dit (la
  règle des deux bouts ne peut pas tenir : la propension à sortir n'a pas de bout bas mesurable).
- **G1** niveau 1 : domaine vital annuel médian des loups aux ans 46-60 au moins 1,3 fois le témoin, 3/4.
- **G2** niveau 1 : par meute-an, domaine vital et proies par km² y sont corrélés négativement (rang de Spearman
  < −0,2) sur 4/4 ; au témoin, |ρ| < 0,2 (l'aire y est tenue par les marques, pas par les proies).
- **G3** niveau 1 : 5 à 30 % des repas pris en sortie chez une voisine.
- **G4** niveau 1 : morts en lutte des résidents par loup-an au moins +50 % sur le témoin, 3/4.
- **G5** domaine vital médian sous 137 km² partout : ce mécanisme seul n'atteint pas le terrain.
**Essai de 2 ans** (niveau 1, seed 7, arbre de travail avant la porte de la faim) : 60-80 % des meutes fixées en
sortie, 6,5 % des repas pris chez une voisine, domaine vital 112-144 km² par an (mailles visitées, relevé tous les
5 jours : la ligne du banc est écrite tous les 5 jours, les flux s'y cumulent), 40-56 km² sur 90 jours. La sortie
partait estomac plein et durait jusqu'au repas suivant : presque toute meute était « en sortie ». **Corrigé** : seule la
meute qui a faim (estomac vide, carcasse finie, comme pour chasser) tire sa sortie ; test `une_meute_repue_ne_part_pas`
(réserves 0,5, estomac tenu plein deux jours : aucune sortie ; vu échouer avant). Au niveau 1, une meute affamée à
0,9 de réserves part tout de même en ~10 heures et garde sa sortie jusqu'au repas : ce bout haut lève presque le mur
pour toute meute qui chasse, c'est voulu (le bout « dès que les réserves baissent »).
**R0 tenu** (runs (c) refaites, 96c0fa3) : seed 42 tirage 0 (sans lions) identique bit à bit à (c) de 1a27995, sortie
et lignes `#n` ; (b) seed 7 sur 3 ans identique au début de (b). Le reste de R0-R2 se lit à la fin du banc.
**Banc de la frontière** : `~/cairn/out/q_front.sh` (deb2905) sur la Pi, en file derrière `q_solo2.sh`.

### La faim passe la frontière : mesuré (deb2905, `out/front/`, `out/lou/lou_front.py`, 2026-12-09)

Boîte fermée, morts entières, solitaires, lions en groupe, 60 ans, 4 seeds ; niveau 0 (témoin, tirage 0, identique
bit à bit à `out/solo2/` sur les colonnes communes, 4/4), niveaux 0,2 et 1 (tirages 0 et 1). Loups présents aux ans
46-60 sur la seed 42 seulement (ailleurs, les lions tiennent la boîte, voir plus haut) ; lions sur 7, 1337, 2024.

| seed | niveau | loups 46-60 (pic) | lions 46-60 | cerfs 46-60 (min) | aurochs 46-60 | meutes < 0,2 | repas dehors | dv loups km² | dv lions km² | lutte / faim loups |
|---|---|---|---|---|---|---|---|---|---|---|
| 42 | 0 | 238 (504) | 0 | 1 (0) | 15 060 | 5,7 % | 0 | 36 | — | 0,022 / 0,115 |
| 42 | 0,2 | 220-221 (446-549) | 0 | 13-94 (1-21) | 14 732-15 613 | 3,8-3,9 % | 2,2-2,3 % | 36-40 | — | 0,029-0,035 / 0,080-0,083 |
| 42 | 1 | 236-260 (328-329) | 0 | 903-5 642 (142-2 608) | 16 442-16 990 | 1,3-1,4 % | 34-40 % | 88-96 | — | 0,172-0,202 / 0,007-0,011 |
| 7 | 0 | 0 (29) | 346 | 0 (0) | 14 868 | 5,4 % | 0 | — | 36 | — |
| 7 | 0,2 | 0-124 | 196-341 | 0 (0) | 14 114-14 872 | 4,2-4,3 % | 2,7-2,8 % | — | 36-40 | — |
| 7 | 1 | 0 (25-53) | 299-304 | 185-282 (28-42) | 28 414-28 836 | 0,8 % | 43 % | — | 92-96 | — |
| 1337 | 0 | 0 (76) | 195 | 8 (5) | 9 093 | 5,1 % | 0 | — | 40 | — |
| 1337 | 0,2 | 10-112 | 122-182 | 3 (0) | 8 902-10 804 | 4,0-4,8 % | 2,0-2,6 % | — | 40-48 | — |
| 1337 | 1 | 0-20 | 127-151 | 20-2 561 (7-89) | 3 316-12 390 | 1,7-2,8 % | 30-37 % | — | 92-96 | — |
| 2024 | 0 | 0 (23) | 323 | 2 (0) | 15 753 | 5,2 % | 0 | — | 36 | — |
| 2024 | 0,2 | 0-67 | 194-312 | 0-4 (0-1) | 13 141-15 468 | 3,9-4,4 % | 2,4-3,2 % | — | 40-44 | — |
| 2024 | 1 | 0 | 285-383 | 1 636-10 796 (665-8 200) | 23 418-28 348 | 0,2-0,8 % | 35-41 % | — | 84-92 | — |

(dv : domaine vital médian, mailles visitées dans l'an × 4 km², meutes-ans de 60 jours relevés ou plus, ans 46-60 ;
lutte / faim : morts par loup-an des résidents.)
**Verdicts** :
- **G0 réfuté** : au niveau 0,2, 3,8-4,8 % des jours-meutes sont sous 0,2 de réserves (pas moins de 1 %) ; le bout bas
  n'est pas nul par construction, mais son effet est petit : 2-3 % des repas pris dehors, domaine vital 36-48 km²
  contre 36-40, cerfs aussi bas qu'au témoin.
- **G1 tenu au niveau 1** : domaine vital ×2,4-2,7 (loups, 42) et ×2,3-2,6 (lions, 3/3) ; au niveau 0,2, ×1,0-1,2.
- **G2 réfuté** : la corrélation négative entre domaine vital et proies par km² existe **déjà au témoin** (loups
  ρ = −0,59 ; lions −0,14 à −0,35), et le niveau 1 ne la renforce pas (loups −0,46 à −0,50 ; lions −0,07 à −0,66).
- **G3 réfuté vers le haut** : 30-43 % des repas pris en sortie chez une voisine au niveau 1 (prédit 5-30 %).
- **G4 tenu** : morts en lutte des loups résidents ×8-9 au niveau 1 (0,17-0,20 contre 0,022 par loup-an) ; la faim
  tombe de 0,115 à 0,007-0,011.
- **G5 tenu** : domaine vital médian 84-96 km² au plus, sous les 137 km² du terrain.
- **F5 (gardé des prédictions d'avant) réfuté** : au niveau 1, **les cerfs tiennent** sur 4/4 seeds (médiane des ans
  46-60 : 185 à 10 796 sur 7 runs sur 8 ; seul 1337 tirage 1 tombe à 20), contre 0-8 au témoin et au niveau 0,2. Le pic
  des loups baisse (42 : 328 contre 504). Les aurochs doublent sur 7 et 2024 (23 000-29 000 contre 15 000-16 000). Bruit
  des jumelles énorme (cerfs 42 : 903 contre 5 642 ; 1337 : 2 561 contre 20).
**Règle des deux bouts** : l'effet sur les cerfs et sur l'aire ne tient qu'au niveau 1, pas à 0,2. Par la règle 11 B.2,
la conclusion « la faim qui passe la frontière garde les cerfs » ne compte pas ; elle dit seulement qu'au bout haut
(une meute affamée sort dès que ses réserves baissent), le modèle fin garde ses cerfs et double ses domaines vitaux.
**Ce que j'ai pu manquer** : pourquoi les cerfs tiennent n'est pas mesuré : moins de loups au pic (lutte ×8), proies
prises chez la voisine (zones tampons qui ne sont plus des refuges, mais plus de prédateurs par mur ?), ou aurochs qui
doublent et nourrissent autrement ; les loups ne sont lisibles que sur une seed.

## Voie B — conception et tolérance de B0 (écrit avant tout banc, 2026-12-09, `9ebb260`)

**Relu dans le code** (`fauna.rs` `update_packs`, `field.rs`, `sim/champ.rs`, `sim/faune.rs`) : la forme de §42 tient
toujours ; les mécanismes ajoutés depuis (marques, sortie de la faim, solitaires, couple, lutte, morts entières, boîte
fermée) sont tous **dans la meute** et ne lisent pas les troupeaux : ils passent tels quels en voie B. Seule change la
façon dont une meute affamée trouve sa proie. Une maille sans humains n'a pas de troupeaux : un compte par espèce
(`Dormant::herds`), rejoué à minuit jusqu'à la veille.

**Un seul chemin de code** : une meute affamée dont la maille a un compte (`FaunaField::dormant`) le chasse ; sinon elle
regarde les troupeaux discrets, comme aujourd'hui. Près des humains, rien ne change ; T0 identique.
1. **Rencontre dans le compte** (§42) : par tick, `P = 1 − exp(−Σ G_s · A_s)`, `G_s` les groupes de l'espèce par km²
   de la maille (têtes ÷ taille figée ÷ 4 km²), `A_s` l'aire que la meute perçoit en ce lieu (`perceives`) : 0,503 km²
   à découvert, 0,220 sous couvert venté, 0,126 sous couvert calme. Espèce tirée au prorata de `G_s · A_s`. Tirage
   propre à la meute et au tick (aucun flux décalé). Une maille marquée de frais par une autre meute ne se chasse pas
   (même règle `barred`).
2. **Taille figée des groupes** (§42.1), relevée dans la référence (`out/lou/lou_b0tol.py`, ans 46-60, 8 runs) :
   **cerf 3,28, aurochs 4,34** têtes par groupe (découvert / couvert : cerf 3,39 / 2,97, aurochs 4,83 / 3,26 ; une
   taille par espèce, comme décidé). Gazelle et renne : absents de la boîte, à relever dans leur boîte avant l'île.
3. **L'attaque** : inchangée (`attack_success`, une attaque par tick, une bête). La prise retire une tête du compte, jeunes
   et naissances au prorata (`apply_kills`) ; le rejeu du lendemain part du compte diminué.
4. **Errance, marques, sortie, lutte, dispersion, couple** : inchangés. Pas de poursuite ni de proie tenue dans un compte.
5. **La fuite** (ajout à §42, à décider : voir la question) : la mesure du modèle fin (`out/lou/lou_b0ref.py`) montre
   que la rencontre en espérance surestime de **+23 à +101 %** les proies trouvées dans les classes où les meutes
   passent le plus d'heures (découvert 4-6, couvert 4-7) : le gibier qui voit la meute s'enfuit (2 km). Transposée dans
   le compte, avec les seules portées du modèle fin, aucune constante nouvelle :
   - **après une attaque**, les groupes qui voient la meute ont fui : tant qu'elle n'a pas bougé, `A_s` devient
     `A − π · min(alerte_s, vue, 0,4 km)²` (0 à découvert ; 0,094 km² sous couvert venté : le cône d'odeur, où le gibier
     ne la sent pas ; 0 calme) ;
   - **à l'arrivée**, les groupes qui l'ont vue à sa place d'avant (rayon d'alerte de l'espèce, borné par la vue) sont
     partis : `A_s` moins l'intersection avec ce disque (découvert : cerf 0,32 km², aurochs 0,49, renne 0,39,
     gazelle 0,08 ; sous couvert, rien).
6. **La boîte en comptes** (banc seul, `cap_nature`, `CAIRN_VOIE_B`) : la scène posée comme dans le modèle fin, puis
   chaque troupeau sauvage versé dans le compte de sa maille au soir de la veille (`FaunaField::sleep`, fourrage compris) ;
   chaque jour, les comptes sont rejoués jusqu'à la veille (`Sim::fauna_counts`, sans domaine ni humains). Même boîte,
   mêmes meutes au départ, même boîte fermée.
7. **Instrument** : les mêmes lignes `#f` et `#n`. En voie B, la maille de la meute donne ses groupes par le compte ;
   `disque` et `percus` n'ont pas de sens (0) ; `#g` vide.

**Prédiction de la réponse fonctionnelle**, calculée avant sur la référence (aurochs dominants ; proies trouvées par
heure affamée, voie B ÷ fin) :

| vue / classe | découvert 4 | 5 | 6 | 7 | couvert venté 4 | 5 | 6 | 7 | calme 5 | 6 | découvert 2-3 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| rencontre seule (§42) | +36 % | +101 % | +76 % | +45 % | +12 % | +23 % | +27 % | +23 % | +26 % | +38 % | −20 à −68 % |
| avec la fuite | −10 % | +12 % | −10 % | −27 % | −2 % | 0 % | −2 % | −4 % | −3 % | −7 % | −37 à −71 % |

(Avec la fuite, une meute trouve `P / (1 − P_reste + P)` par heure : elle alterne place fraîche et place vidée.) Aux
basses densités, la voie B trouvera moins : dans le modèle fin, la meute d'une maille pauvre perçoit les troupeaux de
la maille voisine et ceux qui se serrent sur la pâture ; le compte ne connaît que la moyenne de sa maille. Ces classes
font 1-5 % des heures affamées.

**Tolérance de B0** (écrite avant, sur le bruit des jumelles de la référence, `lou_b0tol.py`) :
- **Réponse fonctionnelle** : proies trouvées par heure affamée, par (vue, classe) d'au moins 20 000 heures des deux
  côtés. Bruit des jumelles : médiane 2 %, 90ᵉ centile 12 %. **Tolérance ±15 %** ; B0 tient si au moins **80 % des
  heures affamées** sont dans des classes dans la tolérance, sur **4/4 seeds aux deux tirages**. La part des aurochs dans
  les attaques, par classe : ±0,10. Les prises par heure ne servent pas de critère (bruit des jumelles 25-124 % : elles
  suivent la part des cerfs, qui varie d'un tirage à l'autre) ; la réussite par attaque est la même fonction des deux
  côtés.
- **Réponse numérique** : par meute-an résidente (60 prédateurs·jours au moins), selon la viande par prédateur et par
  jour ; dans la classe 4-5 kg (la plupart des meutes-ans) : naissances et dispersants par prédateur-an à ±15 %, morts
  de lutte à ±50 % (bruit 0,11-0,31) ; la médiane de la viande par prédateur-jour à ±10 %.
- **Effet sur les effectifs** : cerfs et aurochs, médiane des ans 46-60, avec ÷ sans prédateurs, dans chaque modèle :
  même signe, sur chaque seed-tirage où l'effet du modèle fin dépasse l'écart des jumelles sans prédateurs.

**Banc B0** (boîte fermée, `foret+prairie`, 4 seeds × 2 tirages, 60 ans, défauts du modèle fin) :
- fin sans prédateurs (le bras manquant ; avec prédateurs : `out/front/f1_*`, même code, rejoué un an pour R0) ;
- voie B avec la rencontre seule, voie B avec la fuite, voie B sans prédateurs.
**Prédictions** : **B1** la rencontre seule sort de la tolérance (moins de 80 % des heures dedans) sur 4/4 ; **B2** avec
la fuite, B0 tient sur 4/4 (réfutée si une seed a moins de 80 % des heures dans ±15 %) ; **B3** réponse numérique dans
la tolérance avec la fuite ; **B4** même signe d'effet sur les aurochs ; sur les cerfs, incertain (le compte ne les
laisse pas choisir leur pâture ni fuir d'une maille à l'autre). **Coût** : un an de voie B mesuré avant le banc ;
attendu sous 10 % du modèle fin.

### Débat (2026-12-09, pré-mortem de la voie B et de B0, un tour)

1. *Régime* : les 80 % absolvent les basses densités (−37 à −71 %), où vivront l'île et le globe. — **Retenu** : lues à
   part (classes 1-3, et ans 1-10), avec leur propre verdict.
2. *La fuite, jugée sur les données qui l'ont fait naître* : l'appliquer figée à une référence qu'elle n'a pas vue. —
   **Retenu, fait** (ci-dessous). Souffle (3 h), demi-tour au mur et bord de maille manquent au compte : écrits en limites.
3. *Rayons d'alerte non sourcés* (§43.2, `SOURCES.md` « non trouvé ») : la fuite peut se compter deux fois. — **Retenu** :
   en limites ; `sourceur` avant l'île.
4. *L'axe des classes diffère* (groupes réels contre têtes ÷ taille figée). — **Retenu** : la comparaison se fait sur le
   même axe des deux côtés, les têtes de la classe ÷ la taille figée (`RESP_HEADS`).
5. *La boîte en comptes est un cliquet* (rien ne passe d'une maille à l'autre). — **Retenu** : prédiction écrite pour le
   bras sans prédateurs (comptes contre fin), et le critère de signe déclaré illisible si elle échoue.
6. *Le signe peut ne rien juger* (bruit des cerfs énorme). — **Retenu** : au moins 4 cas lisibles, sinon « non jugé » ;
   le rapport d'effet est donné à côté du signe.
7. *Le mélange cerfs-aurochs biaise le trouvé ; qui pondère les 80 %.* — **Retenu** : pondéré par les heures du modèle
   fin ; part prédite hors tolérance calculée avant (ci-dessous).
8. *Coût et échéance* — **Retenu** : un an de voie B d'abord ; puis fuite et sans prédateurs ; rencontre seule sur une
   seed ; fin sans prédateurs en parallèle, mémoire relevée.
- *Le chantier sert-il encore son but ?* Oui, si le critère de fin peut échouer : seuils de coût par pas et de dérive à
  écrire avant B0. — **Retenu** : question à l'utilisateur.

### La forme figée hors échantillon (`out/lou/lou_b0hors.py`, sans retouche, 2026-12-09)

Part des heures affamées (pondérées par le modèle fin) dont la classe tombe à ±15 % de la voie B prédite, même axe des
deux côtés (têtes ÷ taille figée), ans 46-60 :

| référence | 7 (lions, aurochs) | 2024 (lions, aurochs) | 42 (loups, cerfs) | 1337 (lions, cerfs) |
|---|---|---|---|---|
| niveau 1 (dans l'échantillon), fuite | 88-89 % | 76-85 % | 49-53 % | 26-43 % |
| niveau 1, rencontre seule | 8-9 % | 6-9 % | 24-46 % | 22-40 % |
| niveaux 0 et 0,2 (hors échantillon), fuite | 57-79 % | 75-79 % | 61-65 % | 33-45 % |
| niveau 1, ans 1-10 (autre bout), fuite | 72-84 % | 54-89 % | 77-80 % | 42-56 % |

- **La fuite tient hors échantillon** là où les aurochs dominent ; la rencontre seule n'y met que 6-25 % des heures.
- **Ce qui manque ailleurs, c'est le nombre de groupes** : avec la taille réelle des groupes de chaque run (premier
  tableau), la fuite tombe à ±12 % presque partout ; avec la taille figée, les seeds à cerfs sortent (sous couvert,
  −24 à −57 %). Dans le modèle fin, la taille des groupes suit la densité (cerf : 1,5 tête à 0,25 /km², 5-7 à 8-16 /km² ;
  aurochs : 1,8 à 4,8) et le tirage (cerf 1,4 à 4,0 selon la run). Une courbe de taille selon la densité de la boîte,
  appliquée à la maille, fait **pire** (18-75 %) : la densité d'une maille n'est pas celle de la boîte.
- **Basses classes** (3-16 % des heures) : −50 à −64 % avec la taille figée, −29 à −50 % avec la courbe.
- **B2 telle qu'écrite échouerait** sur 42 et 1337 : la conception ne passe pas B0 sans une réponse sur le nombre de
  groupes d'un compte (question à l'utilisateur).

### Code de la voie B (2026-12-09) et montage

- `8c146fb` : les groupes d'un compte (`Dormant::groups`, `field::groups_hour`) : scission (`0,008 · n²` par heure, n
  la taille moyenne) et fusion (un voisin en vue à 0,2 km, groupes posés au hasard dans la maille), en espérance, sans
  tirage ; aucun effet sur les têtes. Taille d'équilibre calculée : 2,0 à 0,5-1 /km², 2,9 à 4, 3,7 à 8, 4,6 à 16
  (modèle fin, densité de boîte : cerf 2,0-2,4 / 4,0 / 5,2 / 7,1 ; aurochs 2,0-2,3 / 3,2-3,9 / 3,2-4,0 / 4,8).
- `a94a807` : la rencontre dans le compte et la fuite (`Sim::pack_counts`, éteint par défaut ; `pack_count_flight`),
  la boîte en comptes (`Sim::fauna_to_counts`, `cap_nature` `CAIRN_VOIE_B=1|seule`). Tests : la meute chasse dans un
  compte (rien sans la voie B ; prises = têtes sorties des comptes ; bilan des comptes fermé), la géométrie de la fuite.
- **Montage** (`voie_b_montage`, §51.2) : boîte de 4 km de rayon, un biome, une espèce, une meute toujours affamée,
  30 jours (lus aux jours 10-30) ; fin, compte avec la fuite, compte sans. Prédictions, écrites avant : **M1** taille
  des groupes du compte à ±30 % du fin à 1, 4 et 16 têtes /km², 3 cas sur 4 au moins par espèce ; **M2** proies trouvées
  par heure affamée, compte avec la fuite à ±15 % du fin à 4 et 16 /km² en forêt et en prairie ; **M3** sans la fuite,
  +25 % ou plus en prairie à 4 et 16 /km².

### Essai d'un an (Pi, `a94a807`, `out/b0essai/`, 2026-12-09)

- **R0 tenu** : le modèle fin d'aujourd'hui (défaut niveau 1) rejoue l'an 1 de `out/front/f1_t0_42.csv` au bit près.
- **Coût** : un an de boîte en voie B 8-9 s, contre 155 s au modèle fin (≈ 5 %) ; 60 ans ≈ 9 min.
- **Premier signal** (seed 42, tirage 0, an 1 seulement ; une run, pas une conclusion) : proies trouvées par heure
  affamée, fin / voie B avec la fuite / rencontre seule. Découvert, classe 5 : 0,44 / 0,41 / 0,78 ; classe 6 : 0,63 /
  0,48 / 0,90 ; classe 4 : 0,30 / 0,36 / 0,62. Couvert venté, classe 5 : 0,38 / 0,38 / 0,47 ; classe 6 : 0,55 / 0,50 /
  0,61. Toutes classes : 0,385 / 0,318 / 0,474 ; prises 647 / 603 / 607. En voie B, 1 159 heures affamées sous couvert
  dans des mailles sans gibier (classe 0 : 294 au fin) : un compte vide le reste, le gibier ne passe pas d'une maille à
  l'autre (le cliquet du pré-mortem, point 5).
- **T0 avec la voie B éteinte** (`9ebb260` contre `a94a807`, 9 scènes, 90 jours) : les empreintes `faune` et `domaine`
  diffèrent dès le jour 1, parce que le témoin hache la forme `Debug` des meutes et des comptes, qui portent deux
  champs nouveaux (`Pack::seen_at`, `Dormant::groups`). Humains, société, terre, effectifs de faune et chunks sont
  identiques au bit près sur les 9 scènes : rien de simulé n'a changé. T0 se refige à la clôture (déjà prévu).

### Montage : mesuré (Pi, `5c1b257`, `out/montage/tout.csv`, 2026-12-09)

Une meute toujours affamée, boîte de 50 km², jours 10-30 ; taille des groupes (fin / compte) et proies trouvées par
heure affamée (fin / compte avec la fuite / rencontre seule) :

| espèce, biome | 1 /km² | 4 /km² | 16 /km² |
|---|---|---|---|
| aurochs, prairie | 1,60 / 2,08 ; 0,006 / 0,048 / 0,121 | 2,25 / 2,91 ; 0,054 / 0,133 / 0,404 | 3,67 / 4,33 ; 0,217 / 0,277 / 0,802 |
| aurochs, forêt | 1,62 / 2,08 ; 0,013 / 0,046 / 0,054 | 2,24 / 2,97 ; 0,042 / 0,117 / 0,223 | 3,58 / 4,35 ; 0,240 / 0,329 / 0,442 |
| cerf, prairie | 1,73 / 2,07 ; 0,000 / 0,019 / 0,058 | 2,31 / 2,90 ; 0,010 / 0,044 / 0,254 | 3,80 / 4,32 ; 0,046 / 0,113 / 0,754 |
| cerf, forêt | 1,64 / 2,06 ; 0,004 / 0,050 / 0,058 | 2,26 / 2,95 ; 0,023 / 0,100 / 0,171 | 3,59 / 4,29 ; 0,188 / 0,308 / 0,415 |

- **M1 tenue** : la taille des groupes du compte est à +16 à +30 % du fin, 12 cas sur 12 (au bord à 1 et 4 /km²).
- **M2 réfutée** : avec la fuite, le compte trouve 1,3 à 2,5 fois plus de proies que le fin à 4 et 16 /km² (×4 à ×12 à
  1 /km²).
- **M3 tenue** : sans la fuite, 1,9 à 16 fois le fin en prairie.
- **Lecture, non mesurée** : ici la meute a faim à chaque heure (dans la boîte : environ une heure sur cinq). Dans le
  modèle fin, le gibier qui la fuit part à 2 km, hors de sa maille, et son domaine se déplace (CHA-2c) : autour d'une
  meute qui chasse sans relâche, la densité baisse et reste basse. Le compte n'a qu'une heure de mémoire, et son gibier
  ne quitte pas la maille. Dans la boîte, une meute qui digère laisse le gibier revenir, et la classe de densité se lit
  sur la maille de la meute, déjà vidée dans le fin : l'essai d'un an y montrait 0,41 contre 0,44 (découvert, classe 5).
  Seul B0 dit si l'écart du montage compte au régime réel ; s'il compte, la fuite devra faire passer des têtes d'une
  maille à l'autre (question à l'utilisateur).

**Banc lancé** (Pi, 2026-12-09, `out/q_b0.sh`, `a94a807`) : B0. Voie B avec la fuite (4 seeds × 2 tirages), rencontre
seule (seed 42, tirage 0), voie B sans prédateurs (4 × 2), puis modèle fin sans prédateurs (4 × 2) ; boîte fermée,
`foret+prairie`, 60 ans, instrument allumé. Comparaison (`#f`) : chaque modèle classe par les groupes de la maille de
la meute (le compte par ses groupes, `Dormant::groups` ; la taille figée de §42.1 est abandonnée, §51.2). Durée
attendue : voie B ≈ 40 min en tout ; modèle fin sans prédateurs 2 × 5-6 h.

### B0, bras de la voie B : mesuré (Pi, `a94a807`, `out/b0/`, `out/lou/lou_b0.py`, 2026-12-09)

Ans 46-60, contre la référence fine (`out/front/f1_*`). Le bras fin sans prédateurs tourne encore (signe de l'effet).

| seed, tirage | heures fin dans ±15 % | trouvé/h, classes communes | heures voie B en maille vide | mailles occupées fin / B | cerfs fin / B | aurochs fin / B | prédateurs fin / B |
|---|---|---|---|---|---|---|---|
| 42 t0 | 43 % | −10 à −1 % | 49 % | 279 / 117 | 748 / 11 712 | 16 543 / 12 308 | 234 / 114 |
| 42 t1 | 43 % | −3 à +2 % | 50 % | 280 / 117 | 5 065 / 13 111 | 16 942 / 11 863 | 253 / 84 |
| 7 t0 | 62 % | −14 à −3 % | 19 % | 282 / 207 | 258 / 2 741 | 29 520 / 29 542 | 300 / 190 |
| 7 t1 | 62 % | −14 à −2 % | 21 % | 281 / 209 | 168 / 3 453 | 28 621 / 29 373 | 293 / 174 |
| 1337 t0 | 23 % | −7 à −6 % | 45 % | 213 / 94 | 2 159 / 6 593 | 3 217 / 15 870 | 162 / 102 |
| 1337 t1 | 15 % | −17 à −1 % | 46 % | 223 / 104 | 20 / 10 931 | 12 244 / 15 900 | 122 / 130 |
| 2024 t0 | 60 % | −11 à 0 % | 23 % | 282 / 212 | 1 538 / 5 546 | 28 380 / 32 154 | 280 / 193 |
| 2024 t1 | 54 % | −2 à +2 % | 18 % | 283 / 214 | 10 787 / 5 146 | 23 778 / 33 112 | 378 / 148 |

(Médianes des ans 46-60. « Classes communes » : au moins 20 000 heures affamées des deux côtés, découvert 6, couvert
6-7 ; mailles occupées : mailles de 4 km² portant du gibier.)
- **B2 réfutée** : 15 à 62 % des heures fin dans la tolérance (80 % demandés). **Pas par la rencontre** : là où les deux
  modèles passent assez d'heures dans la même classe, la voie B trouve −17 à +2 % du fin. Le fin passe ses heures dans
  les classes 4-6 ; la voie B dans les mailles vides (18-50 %) et pleines (6-7).
- **La cause : le cliquet** (pré-mortem, point 5). Sans prédateurs, la voie B garde ses 256 mailles ; avec, la chasse en
  vide 40 à 160 pour de bon : un compte vidé ne se repeuple pas, le gibier ne passe pas d'une maille à l'autre. Les
  prédateurs tombent de moitié (84-193 contre 234-378), les cerfs restent 3 à 500 fois plus nombreux qu'au fin (sauf
  2024 t1). La part des aurochs dans les attaques sous couvert diverge aussi (fin 0,9, voie B 0,5-0,7 ; classe 7 : 0).
- **B1** (rencontre seule, 42 t0) : les prédateurs s'éteignent (0 aux ans 46-60), 81 mailles occupées : trop de
  rencontres d'abord, puis plus rien à manger.
- **Coût** : 60 ans de boîte en voie B ≈ 31 min (4 runs en parallèle sur la Pi), contre ≈ 5,7 h au fin.
- **Ce que j'ai pu manquer** : les classes communes sont surtout denses (6-7) ; la réponse aux densités basses n'y est
  pas jugée. La part des aurochs dans les attaques sous couvert peut venir du compte (pas de choix de pâture entre
  espèces dans la maille) autant que du cliquet.

### Le gibier passe d'un compte à l'autre (§52) : ce que fait le modèle fin, et la mesure d'abord

**Relu** (`fauna.rs` `update_herds`) : le gibier sauvage du fin ne lit pas la charge des mailles (il ne vise plus la
tuile la plus verte depuis le 2026-11-08). Il bouge par (1) une marche au hasard de 80 m/h dans son domaine vital
(rayon : cerf ≈ 1 km, aurochs ≈ 3,1 km), vers une des sondes du meilleur habitat (HAB (a)) ; (2) la scission : la fille
naît à 0,2 km et fonde son domaine où elle est ; la fusion : l'absorbé prend le domaine de l'absorbeur ; (3) la fuite
de 2 km devant une menace, avec un domaine tiré de 5 % vers où elle mène, puis le retour au pas. La question posée à
l'utilisateur parlait d'une dérive « vers les mailles moins chargées » : c'était faux, le fin ne le fait pas.
**Forme visée** : les têtes d'un compte passent aux mailles voisines par une diffusion dont le coefficient D est celui
du gibier du fin, mesuré ; le biais d'habitat et le transfert par la fuite, ensuite, un à la fois.
**Mesure** (`voie_b_montage lacher`, VM) : sans meute, gibier posé dans le disque central de 1 km d'une boîte de 12 km,
120 jours ; variance des positions pondérée par les têtes, pente = 4 D. **Prédiction** (ordre de grandeur, calculée
sur les lois : une scission par groupe toutes les ~15 h, un domaine refondé à ~R) : D ≈ 0,2 km²/jour pour le cerf,
≈ 2 km²/jour pour l'aurochs ; réfutée hors d'un facteur 5.
