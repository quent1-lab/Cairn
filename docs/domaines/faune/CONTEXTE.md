# Faune — troupeaux, prédateurs, domaine vital, pistes

Ce que le code fait aujourd'hui dans ce domaine, la référence (BRIEF ou réalité) et les
décisions de l'utilisateur. Lu dans le code, tenu à jour à chaque jalon.

## Modules
Le détail vit dans `docs/CODE.md` §1.4 ; ici, la liste et ce qui a changé en dernier.
- fauna : troupeaux (domaine vital, migration, pistes, paysage de la peur ; pâture et régime par type de fourrage, HAB) ; meutes du modèle fin (`update_packs`, en pause comme référence depuis LOU : territoire par marques, lutte, dispersants qui voyagent, solitaires, morts entières) ; **voie B** (meutes entières chassant dans le compte de leur maille, groupes du compte par scission et fusion, passage du gibier d'un compte à l'autre ; LOU, clos le 2026-12-11)
- pastoral (domestication)

## Référence
- BRIEF : (citer la section)
- Réalité : voir `SOURCES.md`

## Décisions de l'utilisateur
(datées, les plus récentes en bas)
- 2026-11-06 : plan GRP-1c → VEN accepté. (1) Corriger d'abord la dissolution des bêtes seules
  (GRP-1c : une bête qui passe sous une tête vit entière avec la probabilité de ce qu'il en reste,
  sinon meurt). (2) VEN-2 s'applique à toutes les menaces, humains compris (la nature reste la
  nature). (3) `sourceur` envoyé sur le vent et les portées. Main laissée pour la nuit.
- 2026-11-07 : VEN-3 validé — une portée de vue sous couvert propre et sourcée, la même pour tous
  les observateurs, chasseur humain compris. En milieu ouvert, le vent continue de ne rien changer
  (proposition acceptée telle quelle).
- 2026-11-08 : CAP 3.3 et VEN clos ; VEN-3c abandonné. Ordre validé : champ de CHA-5, chasse sans faim, BAN, D13 à deux foyers, orphelins, MOR-5c3, MOR-4c, SRV-2, PERF, puis VIA. Consigne : finir plus de chantiers qu'on n'en ouvre.
- 2026-11-08 : CHA-5, le champ par maille (`chantiers/CHA-5.md`) : mailles dormantes sans loups, meutes inchangées à l'étape A, immigration de gibier retirée dans la même étape, maille jamais vue rejouée depuis le jour 0, renne dormant immobile. Attention au coût.
- 2026-11-08 (soir) : ordre CHA-5 — coût (troupeaux à l'échelle de la maille), puis ce qui borne le gibier, puis validation 5 ans. Le gibier se borne par plusieurs processus ensemble (flore, chasse, prédation, maladie, saisons : la chaîne alimentaire réelle), jamais par un plafond.
- 2026-11-08 (CHA-5, ordre des bornes) : ordre accepté (âges, hiver, flore et réponse fonctionnelle, sélection des proies, maladie) ; la variabilité du climat d'une année à l'autre attend, dans un chantier à part ; **la neige est un chantier à part entière** (« il faut qu'elle soit bien faite et réaliste »). La maturité suit les réserves (pas un âge fixe), malgré la traduction non sourcée. B1 validé sur son verdict.
- 2026-11-08 (CHA-5, B1b) : la saison des naissances des cervidés suit la durée du jour, pas la pousse ; mécanisme validé ; cervidés des tropiques et gazelle hors de B1b (limites écrites ; la saison de la gazelle suit la pousse). Ordre : instruments, saison par la durée du jour, flore, réponse fonctionnelle.
- 2026-11-08 (CHA-5, le départ du monde) : la nature commence par un **rodage** (N années par ses propres lois avant le premier jour observé) ; les humains sont **une bande qui arrive** (passé de personnes, rien du lieu) ; chantier « départ du monde » (DEP) après ce qui borne le gibier. Non tranché : ce que la bande sait en arrivant.
- 2026-11-08 : l'état initial reste tel quel jusqu'à DEP ; les bancs des étapes suivantes se jugent **à phase égale**, sur les têtes totales à côté de la médiane du carré.
- 2026-11-08 (soir) : plan validé — deux tests manquants (hémisphère sud, fusion des gestations), puis B2, B3, puis la validation 5 ans ; main laissée pour la nuit.
- 2026-11-09 : CHA-5 clos. DEP et NEI ouverts ; les bornes restantes du gibier à ouvrir comme chantiers ; place dans l'ordre à décider par l'utilisateur.
- 2026-11-09 : ordre validé — **FOU** (le fourrage accessible) seul avant la chasse sans faim, puis NEI, BAN, D13 à deux foyers, orphelins et **DEP-b** (la bande qui arrive), MOR-5c3, MOR-4c, SRV-2 et **DEP-a** (le rodage, sur un monde rodé sauvegardé), PERF, VIA ; plus tard **PRE** (sélection des proies, prédateurs des faons) et la maladie de la faune ; B3 reste une limite écrite. Sur la chasse : elle fonctionne dans le réel, on vérifiera que le modèle est bon à la densité réelle (pas de gibier gardé en excès pour la nourrir).
- 2026-11-09 : FOU clos sans code ; **LCH** (des loups dans les mailles dormantes) avant la chasse sans faim.
- 2026-11-09 : LCH suspendu sans code (avec loups, le modèle fin ne borne pas le gibier en 10 ans) ; **PRE-1** (sélection des proies par le loup) avancé, puis NEI, puis la chasse sans faim.
- 2026-11-09 : PRE-1 clos sans code ; **NEI** en cours, puis la chasse sans faim.
- 2026-11-09 : NEI, porte non passée ; chemin A choisi (l'hiver d'abord). HIV suspendu puis **rouvert** : l'utilisateur relève quatre chantiers ouverts et fermés sans code ; diagnostic — FOU, LCH, PRE-1 ouverts sur des écarts de résultat (problème de choix), HIV fermé à tort (la porte favorisait le statu quo). **Règle 11 révisée** (type A, écart de résultat ; type B, mécanisme absent ou faux : fourchette aux deux bouts, jugé contre le statu quo, le terrain valide). Ordre validé : HIV, variabilité du climat d'une année à l'autre, NEI, puis la chasse sans faim (à repasser par la porte), BAN, la suite inchangée. Raison : l'hiver est le moteur exogène pour la faune, la flore, les humains et les techniques.
- 2026-11-09 (HIV-1a) : m par défaut du cerf laissé à 0,59, « dans la fourchette, non choisi » (l'utilisateur ne tranche pas ; le sourceur sur l'adulte le tranchera) ; plancher de bruit mesuré avant HIV-1b. **Ordre révisé** : HIV-1b, puis la **réponse fonctionnelle de l'herbivore** (déjà dans l'ordre du 2026-11-08, retombée de celui du 2026-11-09 ; porte à passer, et d'abord écarter le troupeau qui reste sur une maille vide), puis la variabilité du climat, NEI, la suite inchangée. Raison : NEI et HIV-2 agissent sur le fourrage accessible, donc à travers la prise.
- 2026-11-10 (RFH) : la réponse fonctionnelle de l'herbivore est **close sans code**. Les biches réelles restent sur leur domaine quand la densité monte (Rùm), et la densité agit par la fécondité et la survie des faons. Le modèle le reproduit. La dispersion des mâles et l'élargissement du domaine restent des limites écrites. Suivant : les runs de 50 ans sans humains (`chantiers/RFH.md`).
- 2026-11-10 (HIV-1b) : a = 0,34 pour l'appétit d'hiver du cerf adulte (Freudenberger 1994) ; « si la suite ne donne pas ce qu'il faut, on en rediscutera ». Détail : `chantiers/HIV.md`.
- 2026-11-13 (clôture de HIV) : a = 0,34 et m = 0,59 restent ; pas d'entretien saisonnier, l'entretien est constant toute l'année (porte non passée). Clôture de L50 (décision de l'utilisateur) ; la reproduction du cerf selon sa condition (REP) est le prochain chantier, à passer par la porte. Détail : `chantiers/HIV.md`, `chantiers/L50.md`.
- 2026-11-13 (REP, lactation) : le chantier porte sur le coût de la lactation ; sources dans `SOURCES.md`, « Coût de la lactation de la biche ». Un second tour de `sourceur` ; s'il ne trouve rien, faire le chantier sur des valeurs simulées aux deux bouts. Détail : `chantiers/REP.md`.
- 2026-11-13 (REP-2) : deux réserves par troupeau (les mères suitées ont les leurs). `chantiers/REP.md`.
- 2026-11-13 (REP-3a puis REP-3) : l'ingestion de la mère d'abord, puis la ration du faon d'abord. `chantiers/REP.md`.
- 2026-11-14 (REP-3a) : banc de 8 seeds × 30 ans. `chantiers/REP.md`.
- 2026-11-15 (clôture de REP) : REP clos ; REP-2, REP-3 et REP-3a restent sur `main` (`k` = 0,65). Détail : `chantiers/REP.md`, `RESULTATS.md`.
- 2026-11-24 (VOA, clôture) : la voie A ne tient pas le globe ; **voie B** choisie (nature agrégée par maille loin des humains, individuelle près d'eux). Détail : `chantiers/VOA.md`, `docs/CADRAGE.md` §28.
- 2026-11-24 (AGR, pré-mortem) : **nature agrégée vivante** loin des humains (toutes les mailles rejouées chaque jour, échanges entre mailles construits un par un) ; le spectateur voit des bêtes tirées de la densité, sans effet sur la simulation. Le banc VOA à 100 000 km² est abandonné. Détail : `chantiers/AGR.md`, `docs/CADRAGE.md` §29.
- 2026-11-24 (AGR, contre-lecture) : avant J2, **un domaine fini fixé sans les humains** (monde de développement à bords fermés, toutes les mailles créées au jour 0 et rejouées chaque jour) ; le feu naturel en chantier séparé (FNA, domaine `monde`) après AGR-1. Détail : `chantiers/AGR.md`, `docs/CADRAGE.md` §30.
- 2026-11-24 (AGR-1, le domaine fini) : le bord est la mer (une île) ; 200 × 200 km, un carré aligné sur les mailles, centré sur le foyer, un domaine par scène ; la mer est un bord, pas un climat (l'intérieur garde le terrain d'aujourd'hui). Détail : `chantiers/AGR.md`, `docs/CADRAGE.md` §31.
- 2026-11-25 (NIC, décisions de l'utilisateur) : le fourrage d'une maille en **jeune** (biomasse de l'année) et
  **ancien** ; le jeune passe dans l'ancien au **reverdissement**, et là où la pousse ne s'arrête jamais il vieillit peu
  à peu (âge moyen un an) ; la gazelle ne prend que le jeune, cerf, renne et aurochs mangent **au prorata** de ce qui est
  sur pied ; un kilo d'ancien nourrit **autant** qu'un kilo de jeune pour l'instant (valeur moindre : après, limite
  écrite). Détail : `chantiers/NIC.md`.
- 2026-11-25 (NIC clos sans code, décisions de l'utilisateur) : le code de NIC est **retiré** (seuil écrit avant) et se
  rouvrira quand quelque chose tiendra les aurochs ; la **porte B des loups passe avant le rodage** ; la persistance de
  l'herbe de l'année (300 j contre 80-210 sourcés) sera une porte B à part, après les loups (→ fait par HER le 2026-11-26 : 180 j au chaud, 600 j au froid ; fourchette 80-210 retirée, `../flore/chantiers/HER.md`). Détail : `chantiers/NIC.md`.
- 2026-11-25 (LOU, porte B des loups) : la porte passe ; **l'herbe d'abord** (persistance de l'herbe de l'année, HER,
  domaine `flore`), puis les loups en **meutes entières** sur tout le domaine, vérifiées contre le modèle fin. Détail :
  `chantiers/LOU.md`, `docs/CADRAGE.md` §34.
- 2026-11-26 (HAB rouvert, décisions de l'utilisateur, `docs/CADRAGE.md` §36) : l'habitat d'abord, avant B0 et la voie B de LOU ; ce qui sépare les espèces est leur **régime** (ce que chacune mange), sourcé ; le biome n'agit qu'à travers ce qu'il fait pousser. LOU reprend après HAB, à (b) B0. Détail : `chantiers/HAB.md`, `chantiers/LOU.md`.
- 2026-11-27 (HAB, forme, décisions de l'utilisateur, `docs/CADRAGE.md` §37) : **la pâture d'abord** (a), puis le régime (b) ; **stocks par type de fourrage** (herbe ; feuilles et rameaux) dans chaque maille pour (b) (la règle « un seul stock par maille », §35.3, est revue) ; **critère** : cerfs et aurochs coexistent dans la boîte mixte et la boîte aux espèces échangées, 4/4 seeds, 30 ans, sans prédateurs, chacun majoritaire dans son biome. Détail : `chantiers/HAB.md`.
- 2026-11-28 (HAB (b), décisions de l'utilisateur, `docs/CADRAGE.md` §38) : HAB (b) **ouvert malgré la porte B** (aucune valeur chiffrée de l'herbe et du brout par espèce) ; deux stocks par maille (herbe, brout), chaque espèce mange d'abord son fourrage puis l'autre dans sa panse (1,15 × la ration) ; fourrage le moins adapté à **0,45-0,75** de l'énergie du bon ; part d'herbe : forêt tempérée **0,2-0,5**, prairie, steppe, savane 0,85, taïga 0,2, toundra 0,35, déserts 0,3 ; bancs aux deux bouts. Détail : `chantiers/HAB.md`.
- 2026-11-29 (HAB (b) mesuré, décisions de l'utilisateur, `docs/CADRAGE.md` §39) : **(b) gardé au bout bas** (0,45 ; forêt 0,2), sous réserve du contrôle hors boîte ; le régime trop pur des cerfs de forêt est un chantier à part ; **prochain pas** : la demande d'hiver du cerf suit son appétit, avant LOU.
- 2026-11-30 (HIV-1c mesuré, décision de l'utilisateur, `docs/CADRAGE.md` §40) : **HIV-1c gardé** (la demande d'hiver du cerf suit son appétit), T0 refigé à `e58d29c` ; le partage au prorata de la demande, qui donne moins au cerf en fin d'hiver quand le fourrage manque, rejoint le chantier à part du régime du cerf quand l'herbe manque ; contrôle hors boîte de HAB (b) tenu ; prochain pas : LOU.
- 2026-12-01 (LOU (b) mesuré, décisions de l'utilisateur, `docs/CADRAGE.md` §41) : **la voie B des loups maintenant, jugée au mécanisme** (réponses fonctionnelle et numérique, même instrument dans les deux modèles), avant le partage du fourrage et le choix de la proie ; **loups et lions** dans la voie B ; **meutes au jour 0 posées selon les proies** (une par ≈ 200 km², au prorata du gibier).
- 2026-12-03 à 2026-12-06 (LOU (c), décisions de l'utilisateur, `docs/CADRAGE.md` §45-§48) : la mort en dispersion d'abord ; les dispersants voyagent ; les meutes naissent de la rencontre de solitaires ; la voie B se juge sur l'île, la boîte fermée d'abord ; les morts sont des loups entiers ; le loup seul se fixe. Détail : `chantiers/LOU.md`.
- 2026-12-07 (LOU, `docs/CADRAGE.md` §49) : les lions dispersent en groupe ; la faim passe la frontière des marques, la meute intruse ne marque pas.
- 2026-12-09 (LOU, points de cap, `docs/CADRAGE.md` §50-§52) : le modèle fin mis en pause avec la frontière au bout haut (dérogation à la règle des deux bouts) ; LOU recadré sur la voie B (échéance 2026-12-16) ; la fuite et les groupes du compte ; le gibier passe d'un compte à l'autre.
- 2026-12-10 (LOU, `docs/CADRAGE.md` §53) : la voie B jugée sur sa dynamique dans la boîte fermée, limites écrites, l'île ensuite.
- 2026-12-11 (LOU clos, `docs/CADRAGE.md` §54) : la voie B acquise dans la boîte fermée ; l'île laissée à un chantier à part, **la coexistence des loups et des lions** (ce que mange chacun, la place du lion en pays tempéré : question de vision à l'utilisateur, non tranchée) ; réglages de banc `CAIRN_MORTS_ENTIERES` et `CAIRN_SOLITAIRES` retirés.
- 2026-12-11 (`docs/CADRAGE.md` §55) : **forme cible des prédateurs** : des espèces nommées et réelles, chacune décrite par une ligne de traits sourcés (masse, ration, portée, proies) ; la coexistence des prédateurs suspendue sans code jusqu'à J2 ; la session sim passe à J2.
