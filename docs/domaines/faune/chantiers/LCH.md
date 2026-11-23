# LCH — des loups dans les mailles dormantes

Ouvert le 2026-11-09 (décision de l'utilisateur, à la clôture de FOU : « mettre des loups en zone
éloignée »), avant la chasse sans faim. Revient sur la question Q1 de CHA-5 (`CHA-5.md`, « Le champ par
maille — conception proposée »), où la voie (a) « le champ sans prédation » avait été retenue.

## Lecture (2026-11-09, `main` 0f81f4b)

Référence : la nature réelle (le gibier qu'une bande rencontre vit sous ses prédateurs) et la
règle 10 (« le périmètre de simulation ne doit pas changer ce qu'un humain en perçoit »).

Lu : `field.rs` (`create`, `replay`, `dormant_through`, `sleep`, `deposit`, `wake`), `Sim::step`
phases 4d et 4 bis (`field_pass`, `daily_predator_immigration`, `spawn_pack`).

- Une maille dormante (2 km de côté) est un compte de têtes par espèce et un stock de fourrage. Elle
  est **rejouée à la demande** (dépôt, réveil), jour par jour et tick par tick, depuis sa dernière
  date. Une maille jamais vue naît au jour 0 et est rejouée jusqu'à la visite. Le rejeu d'une maille
  ne dépend d'aucune autre : c'est ce qui le rend possible.
- **Aucun prédateur** dans le rejeu. Les meutes sont des entités : posées au départ et immigrées
  (`daily_predator_immigration`, ancrées sur un troupeau vivant) ; elles ne vivent que là où il y a des
  troupeaux vivants, donc près des humains.
- Conséquence mesurée : autour de la bande (`longue`, 10 km), le gibier est au plafond de sa
  nourriture, 45-67 /km² en forêt tempérée ; dans la boîte avec loups (`cap_nature`, B1b), 6,7-17,1
  /km² à l'an 4 (encore en croissance). **Chaque pays neuf où la bande entre a vécu sans loups depuis
  le jour 0.** Classement : défaut de **modèle** à l'amont de la chasse.

## La difficulté

Acquis négatif (`docs/archives/ETAT.md`) : six tentatives de grossir un couple proie-prédateur **dans le
temps** (rattrapage par fenêtres), six biais de +59 à +953 % sur les prédateurs. « Ce qui se grossit
est ce qui n'a pas de partenaire couplé. » Ici, le rejeu est déjà tick par tick : le grossissement
serait **dans l'espace** (pas de positions dans une maille), pas dans le temps. C'est un autre
grossissement, jamais essayé, pas forcément sans biais.

Un territoire de meute réel fait 100-300 km², soit 25-75 mailles : une meute n'appartient pas à une
maille. Si les loups se déplacent d'une maille à l'autre, les mailles se couplent et le rejeu à la
demande, maille par maille, tombe.

## Trois voies

- **(A) Une densité de loups par maille, rejouée avec le gibier.** Chaque maille dormante porte des
  loups en densité (en moyenne 0,1-0,25 loup par maille de 4 km² ; réel 0,02-0,06 /km²), avec leur
  réserve de viande, leurs naissances et leurs morts par les mêmes lois que les meutes. La prédation
  par tick vient d'un **taux de rencontre physique** (surface balayée par un loup en un tick = vitesse ×
  portée de détection, sous le vent et le couvert de VEN), multiplié par la densité de proies de la
  maille et par la réussite d'une attaque prise au mécanisme du modèle fin. Ce n'est pas un taux de prises
  posé : c'est une **réponse fonctionnelle qui naît de la physique des rencontres**. Les mailles restent
  indépendantes (pas d'échange de loups entre mailles dormantes, la dispersion ignorée ou traitée plus
  tard) et le rejeu à la demande tient.
  - Risques : un mélange parfait dans 4 km² surestime les rencontres (pas de refuges, pas de groupes)
    et peut faire osciller ou éteindre le couple ; une maille isolée n'a pas de recolonisation.
  - Vérification : une étape **A0** comme pour CHA-5, avant d'intégrer. La même boîte est simulée deux
    fois, en fin (`cap_nature` avec loups) et en dormant pur. Les têtes, la densité de loups et les
    prises par loup doivent concorder.
- **(B) Les meutes restent des entités partout où le champ existe.** Une meute dans une maille dormante
  y force le rejeu jusqu'au tick présent et y chasse par le même taux de rencontre. C'est plus fidèle
  (territoires, meutes entières), mais le rejeu n'est plus à la demande dans les territoires de meute.
  Surtout, **le front reste sans loups** : une maille jamais vue n'a pas de meute dans son passé, à
  moins de simuler des meutes depuis le jour 0 sur tout le monde à venir, qui est infini.
- **(C) Agrandir le rayon vivant.** Cela coûte cher et ne règle pas le front.

**Recommandation : (A)**, par la vérification A0 d'abord. C'est la seule voie qui donne des loups au
**passé** d'un pays neuf. Le seuil est écrit d'avance : sur 4 seeds × forêt et taïga, à 4 ans, la
médiane des têtes, la densité de loups et les prises par loup et par an du dormant doivent tomber
dans ±25 % du modèle fin, avec le même sens d'évolution. Sinon, retour à l'utilisateur avant tout
code dans le champ.

## Ce qui n'est pas tranché

- Au réveil d'une maille, que deviennent ses loups ? Ils pourraient se fondre dans une meute vivante
  proche, former une meute si la densité accumulée suffit (taille de départ `PACK_START`), ou rester
  au champ. Et au sommeil, une meute vivante se dépose-t-elle en densité dans les mailles de son
  territoire ?
- L'immigration des meutes près des humains (`daily_predator_immigration`) pourrait devenir inutile,
  comme celle du gibier à CHA-5. Son retrait se mesurera à part.
- Le coût : un rejeu de maille avec loups coûte un peu plus par tick, et le nombre de mailles reste
  le même.

## Débat (2026-11-09, pré-mortem de la conception, contradicteur Opus)

Mesure gratuite faite sur le témoin boîte de B1b (`out/cha5/b1b/`, `c2ef91b`, deux dernières années,
sommes des relevés tous les 5 j) : sur les relevés où une meute a faim, elle **erre** dans 75 à 83 % des
cas (forêt 42 : 10 813 sur 13 170 ; taïga 7 : 6 400 sur 7 908) ; 0 tenue. La prédation fine est donc
**limitée par les rencontres**, pas rassasiée : une formule de rencontre ferait tout le résultat.
Taïga 1337 : plus aucun loup à l'an 4. Coût du modèle fin : ~15 s de Pi par année pour une boîte de
144 km² (~50 mailles, ~600 troupeaux, forêt 42).

1. Les lois du loup sont écrites par meute (portée par meute, réussite selon la taille, corbeaux par
   carcasse, porte de la faim) ; une densité de 0,1-0,25 loup par maille demanderait des taux par loup
   inventés. → **Retenu** : la voie A est écartée sous sa forme proposée.
2. Ce qui borne les loups est spatial (territoire exclusif, dispersion à 16-40 km) ; une maille isolée
   redonne le couple non amorti. → **Retenu**, même conclusion.
3. Le champ moyen efface l'état des proies (essoufflée, testée) et compte des têtes au lieu de groupes.
   → **Retenu, confirmé par la mesure** : rencontres limitantes (75-83 % d'errance).
4. ±25 % ne départage pas A de « sans loups » (82-84 %). → **Retenu** : toute variante se juge sur
   l'**effet des loups**, (sans − variante) ÷ (sans − fin avec), et sur la pente annuelle, contre trois bras.
5. Les deux bouts (mailles éteintes, loups trop hauts, état initial). → **Retenu** : distribution des loups
   par bloc ou par maille, deux états initiaux.
6. La voie B n'est pas exclue par le front (A pose aussi des loups au jour 0) ; une voie D manque : un
   **bloc de la taille d'un territoire**, rejoué d'un pas. → **Retenu** : voie D ci-dessous.
7. Réveil et sommeil : arrondis des meutes, ordre de réveil, double chasse au bord. → **Retenu** : bilan
   des loups fermé à 0,1 %, test rouge sommeil puis réveil sans jour écoulé = identité au bit, `BTreeMap`.
8. Règle 10 : une formule de rencontre retouchée après un échec deviendrait un calibrage. → **Retenu** ;
   la voie D n'en a pas besoin.

## Voie D, révisée (proposition à l'utilisateur)

**Des blocs rejoués en fin.** Le monde hors de vue est découpé en blocs d'environ 16 km de côté
(64 mailles, la taille d'un territoire de meute). Un bloc dormant est rejoué à la demande, depuis sa
dernière date, avec **le modèle fin lui-même** : troupeaux et meutes comme entités, rencontres, vent,
attaques, comme dans la boîte `cap_nature`. Il n'y a **aucun grossissement**, donc aucun biais de champ
moyen. Seul le bord du bloc (fermé) le distingue du monde.
- Le front : un bloc jamais vu naît au jour 0 avec son gibier et ses meutes, posés par la règle du
  placement (comme la boîte), puis il vit tout le passé du monde. **Le pays neuf a des loups dans son
  passé.**
- Le coût : ~15 s de Pi par année et par bloc de 144 km² au niveau d'aujourd'hui (mesuré ci-dessus),
  donc ~30 s pour 256 km², et plus quand le gibier monte. Un bloc neuf, rencontré à l'année N du monde,
  coûte N fois cela d'un coup. Par exemple, l'an 10 donne quelques minutes au premier pas dans un pays
  neuf. C'est le point faible pour un serveur qui tourne des années : il faudra soit le payer d'avance,
  soit borner le passé rejoué. Les deux sont à décider.
- À mesurer avant tout code dans la simulation (A0 de la voie D) : le bord d'un bloc fermé fausse-t-il
  le centre ? On compare les prises et le gibier près du bord et au centre, et un bloc contre la même
  surface prise dans une boîte plus grande, le tout sur 4 seeds. La règle 8 s'applique : on juge sur
  l'effet des loups et sur la pente.
- Ce qui disparaît : les mailles dormantes en compte (`field.rs`) deviendraient des blocs, avec la même
  idée de réveil et de sommeil, à une autre échelle.

## Débat, second tour (2026-11-09, pré-mortem de la voie D, contradicteur Opus)

1. Un bloc de la taille d'un territoire est une île fermée à une meute (`cap_nature` : 1 meute par
   ~200 km²) ; l'extinction y est absorbante (taïga 1337 sans loups à l'an 4). → **Retenu, mesuré
   ci-dessous avant toute réponse à l'utilisateur.**
2. Le critère de rodage N = 2N ne tient pas si l'extinction absorbe ; il peut concorder parce que tout
   est éteint. → **Retenu** : le critère juge aussi la part de blocs sans loups et l'effet des loups.
3. Le déterminisme casse tel quel (RNG `Pcg32::new(tick_seed, id.0)`, `id` d'un compteur global, ordre
   hecs). → **Retenu** : sous-simulation isolée (identifiants locaux, son monde, son `Rangeland`), premier
   livrable, avec un test rouge : le même bloc rejoué depuis deux états du monde = états égaux au bit.
4. Un bloc ne s'éveille pas par morceaux ; entier, la zone vivante va jusqu'à ~32 km. → **Retenu** :
   compter hors ligne les blocs vivants par jour sur les positions d'un `longue` déjà tourné.
5. Une meute vivante qui entre dans un bloc dormant n'a pas de règle. → **Retenu** : mesurer la part des
   relevés où une meute est hors des mailles vivantes.
6. Terrain et mémoire d'un rejeu (`graze` écrit les tuiles ; ~15 600 chunks pour un cache de 16 384). →
   **Retenu** : RSS et chunks pendant le rejeu d'un an d'un bloc, sur la machine cible.
7. N ≥ 5 ans probablement ; 10 à 20 min de tick bloqué à la traversée. → **Retenu** : précalcul en fond
   (voir Q5).
8. Le bord de `fauna_box` est un disque qui ramène les bêtes sur sa circonférence, pas la jonction d'un
   bloc avec la zone vivante. → **Retenu** : limite de la mesure ci-dessous.
Q5 (voie plus simple) : aucune ; variante la moins coûteuse : blocs **précalculés en fond** pour un
anneau autour du rayon de réveil, fonction pure de (seed, bloc, jour), rodés depuis max(0, T − N).
Verdict du contradicteur : revenir à l'utilisateur, après la mesure des points 1-2.

## Mesure : un bloc fermé garde-t-il ses loups ? (prédictions écrites avant, 2026-11-09)

Banc : `cap_nature <seed> {foret,taiga} 10 … 8 boite` (bloc de 16 km, disque fermé, avec loups, sans
humains, départ j135), seeds 42, 7, 1337, 2024, Pi, binaire `out/bin/lch0/` (`fc61f7a`, code identique
à `ef904f0`), sorties `out/lch/blocs/` sur la Pi.
- **P1** : à l'an 10, des loups vivent dans **6 à 8 blocs sur 8** ; la part de blocs sans loups croît
  avec les années (absorbante) mais reste ≤ 2/8.
- **P2** : la densité de gibier se stabilise (pente des ans 8-10 dans ±5 %/an) sur ≥ 6/8 blocs avec
  loups ; N (an où la pente passe sous 5 %) entre 5 et 8 ans.
- **Seuil de décision** (écrit avant) : ≥ 3 blocs sur 8 sans loups à l'an 10, ou une part sans loups qui
  croît encore aux ans 8-10, réfute le bloc fermé → la question à l'utilisateur devient « blocs couplés
  (dispersion des loups entre blocs) ou pays sans loups ». Sinon, la voie D tient avec les conditions 3-7.

### Mesuré (Pi, `out/bin/lch0/` = `fc61f7a`, 10 ans, bloc fermé de 16 km, avec loups ; `out/lch/blocs/`)

| bloc | densité médiane du carré, an 4 / 7 / 10 (têtes /km²) | charge an 10 | loups an 4 / 7 / 10 | durée 10 ans (Pi) |
|---|---|---|---|---|
| forêt 42 | 14,5 / 21,6 / 32,0 | 0,64 | 16 / 30 / 43 | 420 s |
| forêt 7 | 19,4 / 36,2 / 64,9 | 0,98 | 8 / 14 / 37 | 620 s |
| forêt 1337 | 9,4 / 11,6 / 12,9 | 0,32 | 10 / 14 / 27 | 293 s |
| forêt 2024 | 19,0 / 35,4 / 63,0 | 0,96 | 6 / 10 / 44 | 614 s |
| taïga 42 | 11,5 / 18,0 / 27,8 | 0,55 | 22 / 23 / 22 | 428 s |
| taïga 7 | 14,1 / 22,0 / 32,9 | 0,60 | 6 / 9 / 11 | 471 s |
| taïga 1337 | 7,5 / 12,3 / 21,9 | 0,60 | 0 / 0 / 0 | 245 s |
| taïga 2024 | 10,7 / 16,4 / 25,9 | 0,68 | 12 / 21 / 28 | 415 s |

- **P1 tenue** : des loups dans 7 blocs sur 8 à l'an 10 ; le seul bloc sans loups (taïga 1337) l'est
  dès l'an 4, la part sans loups ne croît pas (1/8 de l'an 4 à l'an 10). L'île à une meute n'est pas
  réfutée par l'extinction.
- **P2 réfutée** : aucun bloc ne se stabilise ; le gibier croît encore de 10 à 30 %/an aux ans 7-10 sur
  7/8, et **deux forêts atteignent le plafond du fourrage à l'an 10** (charge 0,96-0,98 ; 63-65 /km²),
  avec 37-44 loups sur 256 km² (0,14-0,17 /km², réel 0,02-0,06).
- **Lecture** : avec loups, le modèle fin ne borne pas le gibier, il le **retarde** (CAP l'avait vu sur
  5 ans, la mesure l'étend à 10). Les 7-17 /km² de la boîte de B1b étaient une phase de croissance,
  pas un niveau tenu par les loups. Des loups dans les mailles dormantes ne changeraient donc le gibier
  que les premières années du monde ; à l'an 10, le pays neuf serait au plafond du fourrage avec ou
  sans eux (forêt 7 et 2024), ou en route (les autres).
- **Coût** : 10 ans d'un bloc = 245-620 s de Pi (×2,4 sur la machine cible : 10-25 min), croissant
  avec le gibier.
- **Ce que j'ai pu manquer** : un seul horizon (10 ans) ; le bord en disque (objection 8) ; les loups
  à 0,14-0,17 /km², trois fois le réel, ne bornent toujours pas, ce qui pointe la prédation elle-même
  (sélection des proies faibles, faons) et l'hiver, pas la place des loups dans le champ.

**Conséquence proposée** : LCH suspendu, sans code (les mesures restent) ; ce qui borne le gibier sous
les prédateurs (PRE : sélection par âge et condition, prédateurs des faons ; NEI : l'hiver) est
l'amont. Question à l'utilisateur.

**Décision de l'utilisateur (2026-11-09)** : (a) — LCH suspendu sans code ; PRE avancé, en commençant par la sélection des proies par le loup (PRE-1), puis NEI, puis la chasse sans faim.
