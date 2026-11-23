# Inventaire de l'existant (remise en ordre du cadrage, 2026-11-23)

Rendu de la session sim (`docs/CADRAGE.md` §21, étape (b) du §7.4). État de `main` à `d33e390`
(avance rapide de `web`). Rien n'est construit ni relancé pour cet inventaire : chaque chiffre vient d'un
fichier du projet, cité avec sa mesure et son commit ; les tests n'ont pas été relancés.

Le verdict de chaque modèle se lit au regard du cadrage signé : monde fini en cube-sphère (§11.1, §12.4),
technique combinatoire (§10.5), faune par troupeaux à individualité (§10.6), corps plus large et modèle fin
gardé à part (§10.7), état agrégé par maille et rendu déterministe (§13), espèces générées par traits
(§14), `perception → état et mémoire → réaction` pour tout le vivant (§15.2, §16.2), abris comme fonction
(§17), feux naturels par la foudre (§20.4), J0 à comportement constant (§19.5, §20.2).

- **Garder** : le modèle passe tel quel dans l'architecture cible, après la découpe de J0.
- **Adapter** : le cœur reste, une entrée ou une forme change (paramètres en traits, monde fini…).
- **Remplacer** : le cadrage demande autre chose ; ce qui a été appris reste une référence.
- **Mettre de côté** : gardé dans le code ou sur une branche, hors du chemin J0-J3.

## 1. Vue d'ensemble

| Crate | Lignes | Rôle |
|---|---|---|
| `core` | 282 | seed, RNG dérivé, échelle (1 tuile = 2 m) |
| `worldgen` | 2 596 | monde pur fonction de la seed (plan infini) |
| `sim` | 40 867 | toute la simulation ; `sim.rs` seul : 6 189 lignes (`Sim::step` et la plupart des tests) |
| `protocol` | 814 | messages et instantanés (version 5, P10) |
| `server` | 1 531 | observation, site, API (SRV-1) |
| `client` | 10 189 | WASM, territoire de la session web |

**Coût** (M2, `docs/domaines/performance/chantiers/COUT.md`, `702181a`, VM, tempéré, seeds 42 et 7, j165-225) :

| Humains | ms par pas (1 h) | humains | faune | flore-sol-climat | feu |
|---|---|---|---|---|---|
| 40 | 84-110 | 55-62 % | 34-41 % | 4 % | ~0 |
| 160 | 302-419 | 78-85 % | 12-18 % | 3 % | ~0 |

Unitaires : **1,3-2,0 ms par humain-heure** (croît avec la population : exécution ×5 et échanges ×10 pour
×4 humains), **2,5-4,2 µs par bête-heure**, **25-57 µs par km²-heure chargé**. Limites : une saison (l'hiver
est plus cher, P9 : 80-85 ms), deux seeds, 160 humains posés d'un coup.

**Ordre de grandeur pour le cadrage** (calcul, non mesuré) : à 270 humains (§18.2) et au rythme constaté,
un pas coûterait ~0,5-0,8 s, soit 4 500-7 200 heures simulées par heure réelle et **~12-20 ans simulés par
jour réel** sur cette machine. La part « humains » est donc la cible de J0 (ventiler) avant d'être celle de
PERF.

**Mis à jour par P12** (`COUT.md`, Pi calme, VM = Pi × 2,4) : à 500 humains, un pas coûte 0,4-2,2 s (VM), soit ≈ 4 à 25
ans simulés par jour réel ; le coût humain croît avec **humains × troupeaux** (recherche linéaire du troupeau le plus
proche), pas avec la taille du camp. La nature éveillée coûte 27-63 µs par km²-heure (VM) : le globe éveillé
(340 000 km²) demanderait ≥ 19 s par pas ; la nature dort donc loin des humains.

## 2. Les modèles

### 2.1 Monde (`worldgen`, `chunk`, `world`, `tile`)
**Niveau** : plan infini, fonction pure de la seed. Couches point à point : altitude (masque continental de
≈ 3 000 km, relief ≈ 150 km à ≈ 300 m), température (latitude, altitude), vent dominant, humidité (advection
le long du vent, ombre pluviométrique), biome (Whittaker), géologie (silex, argile, obsidienne, cuivre, étain,
or, fer). Store de chunks 64×64 en LRU, régénérables ; seules les tuiles modifiées sont gardées.
L'eau douce : des sources ponctuelles tirées par chunk. L'hydrologie (D8, rivières, lacs) existe sur une
région bornée mais **aucun module de la simulation ne la lit**.

**Validé** : M1 (`docs/domaines/monde/chantiers/GLOBE.md`, banc `globe`, 40 transects × 4 seeds,
`abc591d`/`702181a`) : pente de température 0,23 / 0,12 / 0,06 °C/km à R = 150 / 300 / 600 km ; **les bandes
de biome ne suivent pas R** (médiane 7-42 km à tous les rayons : humidité et relief à échelle fixe).

**Verdict** (globe de 300 km de rayon, décision §23.1 : ≈ 340 000 km² de terres à 30 %, ≈ 470 km de l'équateur au
pôle, pente de température ≈ 21 fois la Terre acceptée comme l'échelle du monde) :
- **Adapter** les couches (altitude, température, vent, humidité, biome, géologie) : elles se reportent sur la
  cube-sphère, mais leurs échelles fixes doivent devenir des fonctions du rayon (M1) et le masque continental
  de 3 000 km ne tient pas sur un globe de 150-600 km.
- **Remplacer** le store infini à chunks régénérés par un monde fini sauvegardé (§13 ; il lève **D7**, « l'éviction
  change le monde »). Les sources ponctuelles tirées au hasard par des rivières, des plans d'eau et une
  hydrologie lue par la simulation (§12.2). Ajouter la mosaïque sous le biome (§11.4) et les abris naturels
  (§17).
- **Garder** la règle « worldgen pur, toute mutation dans `sim` ».

### 2.2 Climat, lumière, météo (`climate`, `anomaly`, `weather`)
**Niveau** : un tick = une heure ; **360 jours par an**. Décision (§22.1, recommandation suivie au §23) : 365 jours
**au passage au globe (J2)**, pas pendant J0 ; les modèles saisonniers validés (phénologie, rut, mise bas, pousse) se
revalident alors.
Température = moyenne de la tuile + saison (amplitude 18 °C) + jour/nuit. Soleil selon latitude, date et
heure (MAR-1), vue selon la lumière (MAR-2), pas de lune. Anomalie du jour (ANO) codée, validée, **× 0 sur
`main`**. Pousse selon lumière × chaleur (POU-1). Vent du jour (VEN-1), fonction pure. Averses et
sécheresses **nées près d'un humain** (6 % des jours, 0,5-4 km), registre à part, humidité figée.

**Validé** :
- ANO (`64aed2c`, `23e1fb5`, garée par `9244d88`) : σ hiver / demi-amplitude 0,18-0,20 contre 0,20 réel
  (HadCET, Berkeley Earth) ; fourchettes GHCN-Daily ; test rouge puis vert ; `ano-neutre` identique au bit.
- POU-1 (`4459def`) : pousse d'hiver 0,05 contre 0,04-0,1 réel (la chaleur seule donnait 0,25-0,33) ; NPP
  gardée en moyenne (deux compteurs, 40 ans).
- VEN (clos le 2026-11-08) : vent du jour, détection selon le vent.

**Verdict** :
- **Garder** : soleil et lumière, POU-1, ANO (à rallumer quand le corps tient le froid réel), le vent du jour.
- **Remplacer** la météo née près des humains : la nature doit avoir sa fréquence partout (règle 10, et
  §20.4 pour la foudre). PLU (la pluie a une saison) n'a jamais été commencé.
- **Adapter** pour le globe : saisons, durée du jour et inclinaison sur une vraie latitude ; la lune (§18.6)
  manque. Le climat qui dérive (§18.6) n'existe pas.

### 2.3 Feu (`fire`)
**Niveau** : 10 % des jours, un feu naît à 0,5-3 km d'un humain, sur une tuile sèche et chargée ; il brûle un
disque de 80 m au plus pendant 4 jours et expose au feu les humains à ~1 km. Le feu de camp n'existe que
comme fonction pure non branchée (`campfire_w_m2`, FRD-feu-0). La maîtrise du feu est une technique binaire
de l'arbre.

**Validé** : rien contre une source (fréquence posée, pas mesurée).

**Verdict** : **remplacer**. §20.4 : la foudre à sa densité par climat et saison (densité d'éclairs et feux
par biome encore à sourcer, §20.1), un feu qui se propage selon le combustible et l'humidité, la cendre et
la repousse comme état de maille (§13), et le feu découvert par niveaux. Le feu de camp chiffré de FRD
(`campfire_w_m2`) se **garde** comme entrée du corps.

### 2.4 Flore (`ecology`, `gathering`, `fauna::Rangeland`)
**Niveau** : biomasse et fertilité par tuile, repousse logistique des tuiles touchées (tout ou rien,
POU-1b ouvert). Stock comestible par maille de 2 km (part de la NPP du biome, durée de vie 60 j). Fourrage
sur pied par maille de 2 km pour la faune (τ 300 j, rejoué à la première visite).

**Validé** : POU-1 (ci-dessus) ; le fourrage borne le gibier dès l'an 3 (CHA-5, `ef904f0`).

**Verdict** : **adapter**. Les stocks par maille sont déjà la forme « état agrégé » du §13 ; il manque les
types fonctionnels (§14 : caduc, conifère, arbuste, herbacée, fruits, graines, tubercules), la part
abattue et brûlée, et les propriétés utiles à la technique (dureté, fibre, résine). La biomasse par tuile
ne sert plus qu'à choisir où brouter et au rendu. **D10b** (rejeu du stock de cueillette depuis le jour 0)
reste un bug ouvert.

### 2.5 Faune (`fauna`, `field`, `pastoral`)
**Niveau** : quatre espèces d'une liste fixe (cerf, aurochs, gazelle, renne) et le loup. Un troupeau porte
un effectif continu en trois classes (adultes, subadultes, jeunes), des réserves (bilan d'énergie, HIV-1a),
un appétit saisonnier (HIV-1b), un calendrier par la durée du jour (rut, gestation, mise bas étalée), des
mères suitées et la ration du faon (REP). Groupes qui se scindent (∝ n²) et fusionnent (GRP-1b), domaine
vital, pistes lisibles 48 h, paysage de la peur, détection par le vent et la vue (VEN). Meutes : domaine,
odorat à 0,4 km, une rencontre une attaque, réussite selon la proie et la taille de la meute, estomac et
réserves, dispersion. **Champ par maille** (`field.rs`) : hors de 16 km des humains, les mailles dorment
(un compte par espèce) et sont rejouées au réveil. Domestication grossière (`pastoral`).

**Validé** :
- CAP 3.3 (clos le 2026-11-08) : loups vivants 6/6 sur 4-5 ans, 14-20 cerfs par loup.
- CHA-5 (`ef904f0`, 5 ans × 8) : bilans fermés à 0,01 %, gibier perçu ≥ 1 179 têtes à 10 km sur 8/8,
  borné par le fourrage dès l'an 3 ; coût ×2,9 (`fddaa78`).
- GRP-1b : groupes de 2,7-3,3 têtes en forêt (réel d'été 2,7), nés de la dynamique.
- L50 (50 ans sans humains) : persistance 8/8, plateau dès la décennie 2 ; boîte ×4 : densité de loups
  −31 à −51 % (elle venait en partie de la boîte).
- REP (`9e19490`, `c8616a9`, `a5cdf20`) : faim des mères −53 à −65 % à k = 0,9 sur 6/6 ; la régulation de
  Rùm par la reproduction n'est pas reproduite.
- Acquis négatifs : FOU, PRE-1, RFH, HIV clos sans code ; LCH, HAB suspendus (`docs/domaines/faune/RESULTATS.md`).

**Verdict** : **garder le cœur, adapter l'entrée**. C'est déjà le « calcul par troupeaux » du §10.6, et c'est
le modèle le mieux validé du projet. À changer :
- la liste fixe d'espèces devient un **vecteur de traits** et des grandeurs allométriques (§14) ; les
  constantes du cerf (`DEER_UPKEEP`, `DEER_LACTATION`, gestations) deviennent les points de validation du
  générateur ;
- l'individualité du §10.6 (une bête qui quitte le troupeau, conflits internes) n'existe que par la
  scission statistique ;
- le champ par maille sert le monde fini tel quel (toute la nature vit, pas seulement près des humains) ;
- `pastoral` **se remplace** par la relation animal-clan-lieu du §17.
Le petit gibier, les prédateurs des faons et la maladie de la faune manquent.

### 2.6 Humain : corps (`agent`, `energy`, `disease`, `demography`, `thermal`, `layers`, `heat_shadow`, `circadian`)
**Niveau, en deux couches qui ne se parlent pas** :
- **la couche branchée** : jauges (faim, soif, fatigue, froid ressenti sous 0 °C avec bonus de forêt et
  d'abri), santé qui s'érode, mort à santé nulle avec sa cause. Énergie de Schofield selon la masse, l'âge et
  l'activité, réserves de graisse, grossesse, lait selon les réserves (ENE-1 à 3). Maladie hôte-pathogène à
  trois voies, létalité émergente (MOR-1 à 5). Démographie (conception, gestation, sevrage MOR-4,
  Gompertz). Sommeil sur l'horloge de Skeldon (SOM-2, `circadian.rs`, lumière reçue, période propre).
- **la couche fine, non branchée** : Gagge à deux compartiments (`thermal.rs`), échanges avec le ciel, le
  sol, le soleil et l'abri (FRD-n0), **JOS-3 à 85 nœuds** (`layers.rs`, adopté), ombres thermiques
  appariées (`heat_shadow.rs`, observation seule, coût ×6 sur la physiologie).

**Validé** :
- MOR-4 (2026-10-16, 5 ans × 8) : mortalité < 1 an 289 ‰ (témoin 292) ; MOR-5a-c : ~14 épisodes par an,
  l'excès venait de la contagion.
- `layers` habillé tient Horvath 1946 (assis, 4 clo) et Horvath 1947 (marche, 1-2 clo) ; l'« afterdrop »
  ~1 °C contre Giesbrecht. Le Gagge sort du domaine dans le grand froid nu (saute de 2-4 °C/h).
- SOM-2 (fusionné le 2026-11-20) : horloge tenue contre Yetish et Wright ; critère de fusion tenu (faim 5/11
  runs contre 6/11).
- Constat de FRD (ombres, `out/frdl/`, `out/fb0b/`) : **un humain nu ne tient pas l'hiver** — 100 % des adultes
  passent sous 32 °C même au bout doux du tempéré ; rester au feu la nuit le tient en tempéré, pas en froid.
- Non validés : le transitoire du lever (FRD-t, FRD-v : Oksa tenu, Nielsen −0,6 °C), la marche nue
  prolongée ; μ et c_A de Skeldon réglés sur des horaires ; le jeûne total dure ~5 semaines (réel 30-70 j).

**Verdict** :
- **Garder** énergie, maladie, démographie : ce sont déjà des modèles « plus larges » au sens du §10.7.
- **Mettre de côté l'horloge de Skeldon** (décision §23.3) avec les couches thermiques : elle reste la référence des
  bacs à sable, et un modèle simple la remplace dans le monde, **après J0** (J0 garde le monde au bit près).
- **Remplacer** la jauge `cold` (un seuil à 0 °C ressenti) par un bilan thermique simple et validé : c'est le
  « modèle plus large » à construire ; il doit lire vêtement et abri, qui entrent dans le bagage de départ
  (§19.6, §20.3).
- **Mettre de côté** JOS-3, Gagge et les ombres (« le modèle fin gardé à part », §10.7) : ils restent le banc
  de validation du modèle large.
- La question de FRD change avec le cadrage : partir avec des vêtements simples retire la prémisse « humain
  nu ». Le constat « nu, il ne tient pas » reste une connaissance.

### 2.7 Humain : cognition et conduite (`brain`, `memory`, `yields`, `camp`, `skills`)
**Niveau** : utilité et softmax (τ = 0,12) sur jusqu'à 22 tâches, délibération tous les 4 ticks ; un dormeur
ne délibère pas (SOM). Mémoire : 256 sources, 4 096 cellules de 512 m, carte vécue par maille (MEM-1),
échange de sources par union à 120 m. Rendements appris (MAR-6a). Camp levé sur la mémoire des lieux, qui
suit la bande (CAMP). Compétences qui montent par la pratique.

**Ce que le cerveau lit** (question du §15.2, lu dans `brain.rs`) : des **vues** du début de tick (troupeaux,
meutes, humains, clans) filtrées par la distance et, pour le gibier, par la vue (lumière, couvert) ; **et le
monde directement** : `world.nearest_spring` (la source la plus proche dans un rayon de chunks, perçue sans
la voir), `world.edible_kcal` (le stock comestible exact de la maille), `world.tile` et l'altitude. La
perception est donc **partielle** : la vue et le vent existent pour la faune et le gibier, pas pour l'eau,
la nourriture végétale, le terrain ni les autres humains ; aucun canal thermique, sonore ni social déclaré.

**Validé** :
- CAMP (`0889e05`, clos le 2026-11-11) : tempéré 1337 à 25 ans, 66 humains contre 6, 0 mort de soif
  d'adulte contre 31.
- MAR-6d (`6b38f1c`) : foyer à 38 km du départ en médiane à 10 ans contre 230 ; levées 40-99 par an (Aché 75-100).
- Écart ouvert : **marche 21-31 km/j** contre 5,8-11,4 réel (MAR) ; cueillette 650-740 kcal/h et chasse
  320-410 kcal/h (Aché ~1 200-1 340).

**Verdict** : **remplacer la structure, garder les pièces**. L'architecture `perception → mémoire et
croyances → décision` (§15.2) demande de couper les lectures directes du monde ; c'est aussi ce qui rend
possible le bac à sable de perceptions. Se gardent : les courbes de réponse et le tirage (couche de
décision), la mémoire des lieux, le camp, les rendements appris. Les croyances fausses (§18.1), l'attention,
l'imitation et l'enseignement (§18.1) n'existent pas.

### 2.8 Société (`social`, `combat`, `structures`, `pressure`, `commerce`)
**Niveau** : liens qui se renforcent et s'érodent (15 par agent) ; clans par cohésion et co-résidence,
scission le long d'une ligne de faille (modularité). Foyer, territoire, stock commun, chef, tensions nées de
la rareté du gibier, razzias. Structures (hutte, grenier, palissade) bâties **quand une pression dépasse un
seuil**, posées au foyer. Pression : quatre composantes, lue par la technique. Expédition vers l'étain.

**Validé** : D13 (`cac04e2`, 2026-11-01) : bug C0 corrigé ; la cible d'un raid n'est pas un défaut (rapport
1,5) ; la défense seule rejetée (morts violentes adultes ×2,6). Le reste n'a pas été mesuré contre une source.

**Verdict** :
- **Garder** liens et clans par cohésion (émergents) ; combat sous réserve (D13 à deux foyers, RAN ouverts).
- **Remplacer** les structures à seuil par l'abri comme fonction, l'emplacement choisi par un agent et la
  construction qui vit (§17).
- **Remplacer** la pression (un agrégat de clan qui module la découverte) : la technique combinatoire part des
  besoins du corps (§19.8).
- **Mettre de côté** le commerce de l'étain (lié à l'arbre).
- Aucun réseau de mariages entre bandes (§19.11, §20.1).

### 2.9 Technique (`tech`, `exposure`, `assets/techs.ron`)
**Niveau** : un arbre fixe de **8 techniques** (feu, cuisson, conservation, poterie, agriculture, four, cuivre,
bronze), préalables, expositions vues sous les pieds, probabilité `0,004 × curiosité × compétence ×
pression`, tirée chaque heure éveillée (IDH). Diffusion à 5 % par rencontre, perte sans porteur vivant.

**Validé** : IDH (Pi, 2026-11-20) : idées en froid 6 → 9 (prédit 8-20, bas de fourchette). Taux calibré, non
sourcé. Critère du BRIEF : feu chez 3 clans froids sur 4, aucun en tempéré (témoin `832a803`).

**Verdict** : **remplacer** (§10.5 : l'arbre imposait le même chemin, c'est ce qui gênait). J1 (le bac à sable de la
technique combinatoire) va à la session web (décision §23.4). Se gardent comme
mécanismes pour J1 et J3 : l'exposition à un matériau vu, la diffusion par rencontre, la perte sans porteur.
Le bac à sable J1 se construit hors monde.

### 2.10 Divinité et récit (`faith`, `divine`, `cult`, `chronicle`, `names`)
**Niveau** : foi individuelle, sept interventions ambivalentes, culte agrégé, Chronique, noms tirés de la seed.
Rien sur le fil du serveur (SRV-1b ouvert).

**Validé** : rien de mesuré.

**Verdict** : **mettre de côté** la divinité (§10.9 : après tout le reste). La Chronique **s'adapte** : elle se
nourrira du journal d'événements et du détecteur d'inédit (§15.1) ; les noms se gardent.

### 2.11 Serveur et protocole (`server`, `protocol`)
**Niveau** : un fil de simulation qui possède le `Sim`, 20 ticks/s visés, instantanés par observateur à 5 Hz ;
site (accueil, documentation, monde), `/api/status`, `/api/bancs`, `/api/techniques`. Protocole version 5
(P1 suivre et trace, P8, P10 la marche de l'heure). Pas de persistance, pas d'instantané du monde.

**Validé** : SRV-1 (2026-10-24) : 20 ticks/s tenus à 40 humains (pas 23-24 ms à l'époque), 1,5 Ko par image.

**Verdict** : **garder** (le site devient la plateforme, §6.6). Versions (décision §23.2) : une version publique fixe,
des sauvegardes migrées d'une version à l'autre, un nouveau monde seulement si la migration est impossible (le
passage au globe) ; la loupe ne regarde pas à travers une migration. **Manquent** : la persistance et les instantanés
réguliers (SRV-2, mondes « et si » §18.7, retour en arrière §18.3), les versions de monde (§18.4), le journal
d'événements (§15.1). Le **déterminisme est local à la machine** (§19.9) : décision d'architecture à prendre
avant les instantanés.

### 2.12 Client
Territoire de la session web (`docs/domaines/interface/CHANTIERS.md`) : isométrique canvas 2D jusqu'à 8 km,
mini-carte, lumière jour/nuit, sprites, arbre des techniques, loupe. Non inventorié ici.

## 3. Chantiers gelés (2026-11-23)

Registre complet : `docs/archives/REGISTRE-2026-11.md`. Les clos ne sont pas repris ici. **Ménage du 2026-11-23** : toutes les branches locales sauf `main` et `web` sont supprimées ; celles qui n'étaient pas fusionnées sont gardées sous l'étiquette `archive/<nom>` (par exemple `archive/fb2`, `archive/exp/orphelins`) ; les branches distantes de `origin` et de la Pi sont supprimées aussi (CADRAGE §26) ; les étiquettes sont sur `origin`. Branches : « fusionnée » = son
contenu est sur `main`.

| Code | État au gel | Branche | Au regard du cadrage |
|---|---|---|---|
| **FRD** (froid humain) | FB-0, FB-0b, FB-1 mesurés ; **FB-2** (rester au feu la nuit) mesuré, contre-lu : la cause est le score (`StayAtFire` bat toujours le sommeil) et la mémoire `exit_chill` en cliquet ; attend Scholander 1958, Hammel 1959, Wyndham 1958 | `fb2` (+7, non fusionnée : touche un type lu par le client) | la prémisse « nu » tombe (vêtements au départ) ; le corps large à construire reprend la question |
| **SOM** (sommeil) | SOM-2 fusionné ; SOM-3 (options de nuit chiffrées) attend le transitoire du lever | `som` (SOM-0, déjà sur `main`) | garder l'horloge ; SOM-3 suit le corps large |
| **FHC** (famine d'hiver des clans) | étape 1 mesurée deux fois (`137cc18`, `ece55c4`) : l'abri de la jauge `cold` prend 7-10 h par jour l'hiver | — | tombe avec la jauge `cold` |
| **IDH** (l'idée chaque heure) | fait, sur `main` | — | remplacé avec l'arbre |
| **ANO** (anomalie du climat) | codée, validée, × 0 sur `main` | `ano-bas`, `ano-haut`, `ano-neutre` (variantes de banc) | à rallumer quand le corps tient le froid |
| **POU-1b** (repousse des tuiles) | à faire | — | se fond dans la flore par types (§14) |
| **MBA** (date de mise bas) | à placer | — | garder (faune) |
| **NEI** (neige, lichen) | porte non passée | — | garder, utile sur un globe à saisons |
| **PLU** (la pluie a une saison) | non commencé | — | entre dans la météo à refaire (§2.2) |
| **LCH**, **HAB** | suspendus sans code | — | garder les conclusions |
| **PRE-2** (prédateurs des faons) | à faire | — | faune, plus tard |
| **MOR-5c3** (plusieurs germes), **MOR-6** (accidents), **MOR-7** (accouchement) | à faire | — | garder |
| **MOR-4b/4b'** (orphelins), **MOR-4c** (anticorps) | essais à valider, pires que le témoin | `exp/orphelins` (+2), `exp/anticorps` (+1) | à reprendre avec DEP-b |
| **MEM-4a** (oubli par l'usage) | sans effet tant que le camp ne bougeait pas | `exp/mem4a` (+1) | à remesurer, ou fondu dans la perception |
| **MEM-2** (ce qu'on se raconte), danger en mémoire | à faire | — | rejoint les croyances (§18.1) |
| **MAR-3, -5, -7, -8** ; **CHA-3, -4** | à faire ; la marche reste 2-3 fois trop longue | — | rejoint la perception et la décision |
| **ENE-4, -5** | à faire, ENE-5 seulement si une mesure le demande | — | garder |
| **CUR** (les curieux explorent) | test instable | — | à revoir avec l'exploration perçue |
| **BAN** (bandes sans limite de taille) | à faire | — | réseau de mariages (§19.11) |
| **D13** à deux foyers, **RAN** (rancune, retrait) | à faire | — | garder |
| **DEP-a** (rodage), **DEP-b** (bande qui arrive) | à faire | — | DEP-b devient le départ du §18.1 (bagage, J3) ; DEP-a demande la persistance |
| **SRV-1b**, **SRV-2** | à faire | — | SRV-2 est la base des instantanés |
| **PERF**, **PERF-MAR6d** | à faire | — | après J0 (coût ventilé) |
| **VIA** (viande en milieu ouvert ×3) | non urgent | — | garder |
| **D10b** (rejeu du stock de cueillette) | bug ouvert | — | à corriger |
| **D2**, **D9**, **D1/D3**, **D5/D6/D8** | voir `docs/CODE.md` §4 | — | à relire après J0 |

Branches de banc et d'essais anciennes, sans travail en cours : `rep2-haut`, `rep3-*`, `rep3a-*`,
`pou1-neutre`, `ano-*` (variantes figées), `instr-main` (instruments du froid), `exp/camp-huttes`,
`exp/cueillette-adultes`, `exp/cueillette-repu`, `exp/explorer`, `exp/explorer-seul`, `exp/raconter`,
`exp/raconter-seul`, `exp/sans-ancre` (acquis négatifs écrits dans les domaines) ; `p1-trail` et `som` sont
déjà sur `main`.

## 4. Rouges connus

D'après les fichiers, non relancés pour cet inventaire :
- `la_chasse_nourrit_mieux_que_la_cueillette` : rouge depuis VEN-3b (0 prise en 30 jours en forêt).
- `les_curieux_explorent_plus_loin` : instable (rouge sur 1337 après MAR-6d, passe sur le témoin `832a803`).
- `un_territoire_ne_porte_qu_une_poignee_de_predateurs` : revenu au vert avec le champ, sans explication.
- `la_surchasse_effondre_le_gibier_local` : vert depuis GRP-1b.
- **41 tests ignorés** dans `sim` : 8 diagnostics, 7 mesures, 5 de FRD et du corps (domaine non validé,
  Gagge hors domaine), 1 de D2 (les clans se recombinent trop vite dans la scène de 24 agents), 2 longs ou de
  validation affichée, 18 sans motif écrit.
Selon §11.3 du cadrage, les rouges qui attendent un mécanisme sont à marquer « attend X ».

**Relevé du 2026-11-23** (ménage, `cargo test --release -p cairn-sim`, commit `ba38220`, VM) : 372 verts, 1 rouge,
41 ignorés. Le rouge, `la_chasse_nourrit_mieux_que_la_cueillette`, est désormais ignoré avec le motif « attend X :
CHA, reprend à J3 » ; `les_curieux_explorent_plus_loin` est passé ce jour-là (toujours réputé instable). Les 18
ignorés sans motif (lectures et validations de `circadian`, `layers`, `thermal`) portent maintenant le leur. Plus
aucun rouge muet : `main` est vert.

## 5. Dette

- **`sim.rs` monolithe** (6 189 lignes, `Sim::step` en un bloc) : c'est l'objet de J0.
- **Le monde lu en direct par le cerveau** (§2.7) : à couper pour la perception.
- **D7** : l'éviction d'un chunk change le monde ; il bloque la persistance (le monde fini le lève).
- **360 jours par an** (`DAYS_PER_YEAR` et des littéraux `360`, 135, 180… dans 26 fichiers) : passage à 365 à J2.
- **Déterminisme local à la machine** (Pi ARM, VM et VPS x86) ; aucun instantané binaire.
- **Deux corps qui ne se parlent pas** : la jauge `cold` décide, le corps à couches ne fait qu'observer ;
  FB-2 a montré qu'un cerveau qui lit l'un pendant que la santé suit l'autre se conduit mal.
- **Constantes posées sans source** : registre `docs/CODE.md` §7 (facteur d'habitat, fécondités sans source
  primaire, taux d'idées, périmètres de naissance du feu et de la météo, durée des pistes…).
- **Nature née près des humains** : météo et feux (§2.2, §2.3) ; la faune ne l'est plus depuis CHA-5.
- **Hydrologie calculée et jamais lue** ; sources d'eau tirées au hasard.
- Un test rouge dédié à l'hiver de MAR-6b c manque (`MAR.md`).
- Instrumentation : les bancs écrivent des CSV dans `out/` (non suivi), sans journal d'événements (§15.1).
- `docs/archives/JOURNAL.md` (218 k caractères) et `docs/archives/ETAT.md` : archives à ne plus faire grossir.

## 6. Le graphe des modèles (G, P12, 2026-11-23)

Lu dans le code de `main` (`571945f`) : les `use crate::` de chaque module, les appels au store (`world.`,
`worldgen()`) et l'ordre de `Sim::step` (`docs/CODE.md` §2). « En direct » = lu dans le store ou le générateur sans passer
par une vue ni par un autre modèle. Maillons de la boucle technique (compilation D.1) : **contrainte → pression → idée →
essai → adoption → transmission → oubli**. Constantes : déclarations `const` du fichier (les littéraux dans le code ne
sont pas comptés ; registre des choix non sourcés : `docs/CODE.md` §7).

| Modèle (fichiers) | Lit des autres modèles | Lit en direct | Produit | Maillon | `const` |
|---|---|---|---|---|---|
| Monde (`worldgen`, `chunk`, `world`, `tile`) | — | — (source) | altitude, climat moyen, biome, roche, gisements, sources ; tuiles (biomasse) | contrainte (matières, eau) | 13 (`worldgen`, plus les valeurs des `*Config::default()`) ; 9 (`chunk`, `world`, `tile`) ; 27 partagées dans `sim/lib.rs` |
| Climat, lumière (`climate`, `anomaly`) | — | générateur (température moyenne, latitude) | température du jour, soleil, vue, poids de pousse | contrainte (froid, nuit) | 14 + 10 |
| Météo (`weather`) | humains (positions), feu | générateur | averses, sécheresses, vent du jour | contrainte | 12 |
| Feu (`fire`) | humains, météo, social (Chronique) | tuiles (biomasse, humidité) | feux, brûlis, exposition au feu des humains | contrainte → idée (le feu vu) | 11 |
| Flore (`ecology`, `gathering`, `Rangeland`) | climat, météo | tuiles, générateur (NPP du biome) | biomasse, stock comestible et fourrage par maille | contrainte (nourriture, bois) | 2 + 4 |
| Faune (`fauna`, `field`, `pastoral`) | climat, flore, météo (vent), humains (vues), combat | tuiles, générateur, store | troupeaux, meutes, prises, pistes, champ dormant | contrainte (gibier) | 70 + 6 + 6 |
| Corps branché (`agent`, `energy`, `disease`, `demography`) | climat, structures (huttes), social, démographie | tuile sous les pieds, eau bue | besoins, réserves, santé, maladie, naissances, morts | contrainte (manques ressentis) | 16 + 5 + 22 + 15 |
| Horloge (`circadian`) | climat (lumière) | couvert de la tuile | phase, envie de dormir | — | 37 |
| Corps fin (`thermal`, `layers`, `heat_shadow`) | énergie, corps | — | températures des couches, ombres (observation seule) | — (non branché) | 13 + 53 + 9 |
| Cerveau (`brain`) | vues des troupeaux, meutes, humains, clans ; mémoire ; rendements ; culte, foi ; climat (vue) | `nearest_spring`, `edible_kcal`, tuiles, altitude | tâche choisie | essai (ce qu'on fait) ; adoption (rendement appris) | 37 |
| Mémoire, camp, rendements (`memory`, `camp`, `yields`) | humains, faune, social | — | sources et lieux connus, camp, rendements | transmission (sources par la parole) | 9 + 4 + 6 |
| Compétences (`skills`) | démographie, combat | — | habileté par pratique | adoption (habileté) | 2 |
| Société (`social`, `combat`, `structures`, `commerce`) | humains, camp, faune, mémoire, compétences | store (foyer, structures) | liens, clans, foyers, stocks, razzias, huttes, expéditions | pression (menace) ; transmission (rencontres) | 31 + 7 + 13 + 5 |
| Pression (`pressure`) | clans, humains, exposition | — | quatre composantes par clan | **pression** | 3 |
| Technique (`tech`, `exposure`) | pression, exposition, mémoire, compétences, social | tuile sous les pieds (matière vue), eau à 2 km | idées, savoirs, diffusion, perte | **idée, transmission, oubli** (pas d'essai : une idée réussit toujours) | 10 + 2 ; arbre dans `assets/techs.ron` |
| Divinité, récit (`faith`, `divine`, `cult`, `chronicle`, `names`) | presque tous | store (lieu des interventions) | foi, interventions, Chronique | — | 8 + 6 + 4 + 1 + 4 |
| Serveur (`server`, `protocol`) | `Sim` entier (lecture) | — | instantanés, API | — | — |

**Ce que le graphe montre** :
- **Personne ne nourrit l'essai** : la technique passe de l'idée à l'adoption sans essai qui puisse échouer ; c'est le
  maillon manquant de J1.
- **La pression est un agrégat de clan** qui ne vient pas du corps : les manques ressentis (corps branché) ne
  l'alimentent qu'à travers les moyennes de `pressure`. La compilation (§19.8) veut des besoins du corps : le lien
  « corps → technique » est à tracer à J0.
- **Lectures directes du store** hors du monde et de la flore : cerveau, faune, feu, météo, société, technique,
  divinité. Ce sont les frontières que J0 doit faire passer par des vues pour que la découpe tienne et que la perception
  (§15.2) puisse venir ensuite.
- **Cycles** : `agent` ↔ `demography` ↔ `social` ↔ `sim` ; `chronicle` ↔ `divine` ; `cult` ↔ `brain`. `sim.rs` est lu par
  19 modules (types et constantes) : la découpe de J0 commence par sortir ces types de `sim.rs`.

**Types de `sim` lus par le client, le serveur et le protocole** (à garder stables pendant J0, ou à changer avec la
session web) : `AgentId`, `Position`, `Behavior` (`TaskKind`, `Activity`), `Demographics` (`Sex`, `Age`), `Skills`,
`Knowledge`, `Memory` (`MEMORY_CELL_TILES`), `Kinship`, `ClanMembership`, `ClanId`, `Clan`, `ClanPressure`,
`RESIDENCE_RADIUS_TILES`, `STOCK_SCALE_PER_MEMBER`, `Herd`, `Pack`, `FaunaId`, `Species`, `HerdState`, `StructureKind`,
`WeatherCell`, `WeatherKind`, `fire::Fire`, `tech::TechId`, `chronicle::{tell, tell_parts, EventKind}`,
`names::agent_name`, `Intervention`, `DivineError`, `cult::SHRINE_PULL_TILES`, `walk_hour`, `Walk`,
`WALK_TILES_PER_TICK`, `chases_moving_target`, `climate::sun_elevation_deg`, `tile::baseline_biomass`, `world::World`,
`chunk`, et les scènes (`scenario::{reference, reference_seed_point, find_home, populate, drop_band}`). Lus dans
`crates/client/src/{lib,live,iso_view,figures,decor,buildings,loupe,lumiere,humid}.rs`, `crates/protocol/src/{lib,snapshot}.rs`
et `crates/server/src/{hub,scene,inspect,techs,status}.rs`.

## 7. Ce que cet inventaire a pu manquer

- Les verdicts « garder » reposent sur des validations faites **sur un plan infini, à un climat de Terre** : sur
  un globe de 150-600 km, les régimes changent (M1) et la faune validée à 1 024 km² (L50) se retrouve dans
  un monde dont la surface même est un paramètre.
- Le coût M2 date d'une saison et de 160 humains posés d'un coup ; le chiffre « ~12-20 ans par jour réel » à
  270 humains est un calcul, pas une mesure.
- Les rouges et les ignorés sont tirés des fichiers, pas d'un `cargo test` de ce jour.
- Le client n'est pas inventorié (territoire web) ; ce qu'il lit des types de `sim` fixe pourtant une partie de
  ce que J0 doit garder stable.
