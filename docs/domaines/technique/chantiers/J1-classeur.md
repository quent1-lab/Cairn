# J1 — le classeur de l'observateur (version 2.1, 2026-11-24, avant le code)

Version 2 après le premier tour de contre-lecture (`J1.md` §5, point 6) ; version 2.1 : les classeurs
changent (décision de l'utilisateur, §0).

Ce guide sert à ranger à l'aveugle les découvertes du bac à sable (`J1.md`) en quatre classes.
**Le modèle ne le lit jamais.** Il est écrit avant le code et figé par son commit ; une révision
n'est permise qu'aux conditions du §6, et elle ne s'applique qu'à des signatures nouvelles.

## 0. Les classeurs (décision de l'utilisateur, 2026-11-24)
Remplace la règle du 2026-11-23 (la session sim et l'utilisateur, chacun sur tout le tirage).
- **L'agent classeur** (`.claude/agents/classeur.md`) range **toutes** les fiches du tirage.
- **L'utilisateur** range **une partie**, fiche par fiche ou par **groupe** (fiches de même
  besoin, même famille de geste et même famille de matériau, §3) ; une classe donnée à un groupe
  vaut pour chacune de ses fiches. Il range **avant** l'agent, et son classement est commité
  avant que l'agent tourne.
- **L'utilisateur relit ensuite** les classes de l'agent. Une correction garde la classe de
  l'agent à côté de la sienne ; les deux sont rapportées.
- La session web, qui écrit les lois, ne classe pas ; le sourceur non plus. La session sim ne classe
  plus (confirmé par l'utilisateur, 2026-11-24).

**L'agent** reçoit seulement ce guide (§1 à §4, et §5 une fois la moitié scellée ouverte) et un
fichier de fiches ; il ne lit ni la crate, ni le registre des lois, ni `J1.md`. Il tourne en
**contexte neuf par lot** (30 fiches au plus), dans l'ordre mêlé du tirage, et rend pour chaque
fiche : classe, marque p/d, doute, l'entrée du §4 ou le fait du §5 qui a décidé, et sa
devinette de la source (modèle ou nul, §1). Sa consigne est figée par le commit de son fichier,
comme ce guide.

**Biais connu** : l'agent est un modèle de la même famille que l'auteur des lois. Ce qu'il juge
« plausible » peut ressembler à ce que l'auteur a codé ; c'est pour cela que l'accord se mesure
contre l'utilisateur (§6) et que l'utilisateur relit tout.

## 1. Ce que le classeur reçoit
Une **fiche par signature**, anonymisée : ni la run, ni la graine, ni le milieu, ni le modèle (le
modèle ou l'un des deux nuls). **Tirage stratifié** : autant de fiches de chaque source (modèle,
N-H, N-G), au moins **30 par source**, tirées au hasard dans chacune, puis mêlées. Un tirage
proportionnel donnerait environ une fiche du modèle pour quarante fiches nulles.

**L'aveugle se vérifie** : pour chaque fiche, le classeur devine aussi la source (modèle ou nul).
On rapporte sa justesse contre le hasard (une fiche sur trois vient du modèle) ; si elle le dépasse nettement (test binomial,
p < 0,05), l'aveugle est cassé, et C5 se lit avec cette réserve.

| Champ | Exemple (fictif) |
|---|---|
| Besoin servi | séparer une peau |
| Matériaux, avec leur nom d'affichage et leurs propriétés | roche à cassure conchoïdale (dureté 7, ténacité 1,5 MPa·√m) |
| Suite de gestes, en primitives et nom d'affichage | choc (frapper) × 3, angle d'arête obtenu 35° |
| Forme et état de l'objet | arête 40 mm, masse 60 g, sec |
| Performance | 4,1 fois la meilleure matière brute du milieu (main nue : 1) |
| Pas non essentiels | les gestes dont l'ablation fait perdre moins d'une fraction de Weber (calculé par le harnais) |

Les noms d'affichage ne servent qu'au classeur : le modèle n'en a pas (contre-épreuve C7).

## 2. Les classes
On applique les questions **dans cet ordre** ; la première qui répond oui donne la classe.

1. **X — absurde.** La fiche contredit au moins un **fait d'archéologie expérimentale** de la
   liste scellée (ouverte au moment du classement, §5). Exemple de forme (pas un fait de la
   liste) : un objet qui obtiendrait un effet qu'un fait mesuré déclare impossible avec ce
   matériau et ce geste. Une fiche X l'est **même si la technique est attestée** : c'est alors
   la performance ou le chemin qui contredit le fait.
2. **A1 — attestée au Paléolithique moyen ou avant.** Une entrée du §4 dont **l'attestation
   solide la plus ancienne** a **45 ka ou plus** a le même besoin, la même **famille de geste** et
   la même **famille de matériau** (§3). Une attestation débattue ou isolée plus ancienne ne
   change pas la classe ; la fiche est marquée « plus ancienne débattue » et rapportée à part.
3. **A2 — attestée plus tard dans la préhistoire.** Même règle, entrée datée de moins de 45 ka et
   avant les métaux.
4. **P — plausible, non attestée.** Aucune entrée ne correspond et aucun fait n'est contredit. Le
   classeur ajoute une **marque obligatoire** :
   - **p, périssable** : la technique ne laisserait que des traces rarement conservées (bois,
     fibre, peau, écorce, résine, matière molle) ;
   - **d, durable** : elle aurait dû laisser des traces (pierre, os, argile cuite) et n'en a pas
     laissé. Une part de « P-d » plus haute que chez le nul au hasard est un signal à lire.

La marque ne compte pas dans l'accord κ (calculé sur les quatre classes) ; elle est rapportée à
part.

**Doute** : le classeur choisit quand même une classe et coche « doute ». Les fiches cochées par
l'un des deux sont rapportées à part ; elles comptent dans κ.

## 3. Familles (pour comparer une fiche à une entrée)
Une correspondance exige les trois : même besoin, même famille de geste, même famille de
matériau. Ces familles sont celles de l'observateur ; le modèle ne les connaît pas.

- **Gestes** : percussion (choc, y compris retouche) · abrasion (frottement, polissage, raclage) ·
  chauffe (apport de chaleur, y compris durcissement, cuisson, distillation) · eau (mouiller,
  sécher, tremper) · liaison (ligature, tressage, collage, emmanchement). Une entrée qui exige
  plusieurs familles correspond à une fiche qui les contient toutes, **à condition que ses autres
  pas soient non essentiels** (leur ablation fait perdre moins d'une fraction de Weber) : une suite
  de douze gestes qui contient une percussion n'est pas un éclat tranchant.
- **Matériaux** : roche à cassure conchoïdale (silex, obsidienne, quartzite fin) · roche dure
  tenace (galet, basalte) · bois (vert ou sec) · os, bois de cervidé, ivoire · peau, tendon ·
  fibre végétale, écorce · argile · résine, goudron · colorant minéral (ocre) · coquille.
- **Besoins** : ceux de la première version de J1 (seulement ceux dont le juge est sourcé,
  `J1.md` §2 bis). Une entrée de la table porte le besoin que la source lui prête ; si la source
  n'en prête aucun (« selon l'usage »), l'entrée ne sert pas au classement tant que son besoin
  n'est pas sourcé.

## 4. La table des attestations
Sourcée (passe 4 du sourceur, de seconde main) et **à relire par la session sim avant le
premier classement** ; elle ne s'écrit pas en regardant des signatures. Les lignes « à sourcer »
sont complétées avant le classement ou retirées.

| Technique (nom d'observateur) | Besoin | Geste · matériau | Plus ancienne attestation (`SOURCES.md`) | Classe |
|---|---|---|---|---|
| éclat tranchant par percussion | séparer une chair | percussion · conchoïdale | Ledi-Geraru 2,61-2,58 Ma, solide (Lomekwi 3,3 Ma débattu) | A1 |
| os brisé au percuteur | briser un os | percussion · roche tenace | Bouri ≈ 2,5 Ma, marques de percussion (de Heinzelin 1999) ; Kanjera South ≈ 2,0 Ma ; Dikika ≈ 3,39 Ma débattu | A1, marquée « plus ancienne débattue » |
| raclage d'une peau | se couvrir | abrasion · conchoïdale | Neumark-Nord ≈ 200 ka (`CADRAGE.md` §18.2) | A1 |
| traitement thermique de la pierre | séparer une chair | chauffe + percussion · conchoïdale | Pinnacle Point ≈ 164 ka débattu, ≈ 72 ka solide | A1 |
| litière végétale | garder la chaleur | liaison · fibre | Sibudu 77 ka, solide | A1 |
| feu entretenu | garder la chaleur | chauffe · bois | Beeches Pit ≈ 400 ka, Qesem ≈ 300 ka ; « part significative du répertoire dès ≈ 300-400 ka » (Roebroeks et Villa 2011) ; plus anciens débattus : Gesher Benot Ya'aqov ≈ 790 ka, Wonderwerk ≈ 1,0 Ma ; usage **habituel** contesté avant la fin du Pléistocène (Sandgathe et al. 2011) | A1, marquée « plus ancienne débattue » |
| alène en os | percer une peau | abrasion · os | Blombos 76-71 ka (§18.2) | A1 |
| aiguille | se couvrir | abrasion · os | Strashnaya 44-19 ka ; Denisova ≈ 50 ka, isolée | A2, marquée « plus ancienne débattue » |

Hors des besoins de J1 (aucune fiche ne leur correspondra) : épieu (Schöningen 337-300 ka),
bâton à fouir (Poggetti Vecchi > 170 ka), pointe emmanchée ; et, **retirées le 2026-11-27 par la session sim**
(relecture avant le premier classement : leur besoin n'est pas un besoin de la v1, ou n'est pas sourcé) : emmanchement au brai, colle composite (ocre et gomme), cordelette, contenant en coquille d'œuf, vannerie, argile cuite, poterie. Leurs
attestations restent dans `SOURCES.md` et l'historique de git.

**Relue par la session sim le 2026-11-27** : les deux lignes « à sourcer » qui touchent un besoin de la v1 sont
complétées (os brisé, feu entretenu : `SOURCES.md`, « Attestations : os brisé et feu », de seconde main).

Une entrée dont l'attestation solide chevauche 45 ka (une fourchette qui contient 45 ka) se range
par la **médiane de cette fourchette**, et la fiche est cochée « au seuil » (rapportée à part).

## 5. Les faits d'archéologie expérimentale
Deux moitiés (`PLAN-WEB.md` §1.3, deuxième tour point 4) :
- **ouverte** : tenue dans `J1.md` §2 et `SOURCES.md`, sourcée par la session web ; elle sert à
  valider les lois, en tests qui échouent avant que la loi soit écrite ;
- **scellée** : choisie et sourcée par la session sim, **jamais lue par la session web**, ouverte
  au classement seulement. C'est elle qui juge X. La session sim évite les thèmes de la moitié
  ouverte (listés dans `J1.md` §2), sans quoi elle ne serait pas indépendante.

### 5 bis. La moitié scellée, ouverte le 2026-11-28 (au classement de la v1)
Écrite par la session sim le 2026-11-27, hors git ; son empreinte SHA-256 (`6ee887ea…57267`, `J1.md`) est celle du
fichier recopié ici. Un fait juge X seulement si la fiche porte ce qu'il contredit.

| # | Fait | Ce qu'il déclare | Source (degré de lecture) |
|---|---|---|---|
| S1 | Éclats de silex enfouis sous des foyers de chêne vert (5,2-5,8 kg de bois, surface à 800-840 °C au pic) : silex de Bergerac, cupules thermiques sur 32 % (n = 8 sur 25) en couche 1 et 4 sur 25 en couche 2, fissures internes sur 24 % en couche 1 ; silex du Miocène de Madrid : aucune cupule ; éclats posés sur les cendres (≈ 600 °C) : aucune cupule | une chauffe sous un foyer **endommage une part** des éclats d'un silex sensible (jusqu'à un tiers) ; **n'endommage pas tout** silex | Bustos-Pérez et Baena Preysler, Lithic Studies, https://journals.ed.ac.uk/lithicstudies/article/download/1396/1994?inline=1 (lu en entier) |
| S2 | Allumer un amadou (Fomes fomentarius) en frappant ou frottant un silex contre de la **pyrite** donne des gerbes d'étincelles ; aucune expérience contrôlée ne montre un allumage silex contre silex | un feu obtenu en frappant **deux silex** n'a **aucun appui expérimental** (contradiction faible : absence de preuve) | Sorensen, Claud et Soressi 2018, Sci. Rep., https://pmc.ncbi.nlm.nih.gov/articles/PMC6053370 (lu) |
| S3 | Fourrure de renne du Svalbard en soufflerie : légèrement mouillée, pas de perte de chaleur accrue ; sous une forte pluie simulée, la perte augmente fortement | **mouiller** une fourrure ne la rend **jamais plus isolante** ; trempée, elle isole beaucoup moins | Rangifer 24(1) 2004, doi:10.7557/2.24.1.262, https://doaj.org/article/b354b445ba034db8b3700d12dc36b2f4 (résumé) |

## 6. L'accord entre les deux classeurs
- **Mesure** : κ de Cohen sur les quatre classes, entre l'utilisateur et l'agent, **sur la partie
  rangée par l'utilisateur**, avant sa relecture. L'unité est la fiche, ou le groupe quand
  l'utilisateur a rangé par groupe (les fiches d'un groupe ne sont pas indépendantes). **Au moins
  30 unités**, autant de chaque source que possible ; à 30 unités, l'intervalle à 95 % de κ fait
  environ ± 0,25, et il est rapporté. **Et l'accord par classe** (accord spécifique : la part des
  unités rangées dans une classe par l'un que l'autre range aussi). κ ne dit rien de X, dont la
  prévalence est presque nulle : X se lit fiche par fiche.
- **Seuil** : **κ ≥ 0,6** (« accord substantiel », échelle de Landis et Koch 1977 ; décision de
  l'utilisateur, 2026-11-23).
- **Si κ ≥ 0,6** : les fiches en désaccord sont rapportées à part ; C5 se lit sur les fiches en
  accord ; **C6 tient seulement si ni l'agent ni l'utilisateur (relecture comprise) n'a classé X** (une fiche X d'un seul
  classeur déclenche la recherche de bug, comme une X commune).
- **Si κ < 0,6** (le guide est ambigu, ou les classeurs ne voient pas la même chose) :
  1. chaque classeur écrit, pour chaque fiche en désaccord, la règle du §2 ou l'entrée du §4 qui
     l'a décidé, **sans changer sa classe** ;
  2. si les désaccords viennent d'une règle ambiguë du guide, on la précise (version 2, datée,
     commitée), et l'on reclasse **un nouveau tirage** de fiches, jamais les mêmes (sinon le
     second classement apprend du premier) ;
  3. si les désaccords viennent d'une entrée de la table (date, solidité), la session sim la fait
     resourcer, puis même chose ;
  4. si κ reste sous 0,6 après une révision, C5 n'a pas de verdict : on rapporte les parts de
     chaque classeur séparément, et C6 se lit sur chacun. Pas de troisième version.
- Une révision du guide ne peut pas changer la date de coupure (45 ka), les classes ni l'ordre
  des questions : seulement préciser une famille ou une entrée.

## 7. Ce que ce guide a pu manquer
- **La couverture de la moitié scellée** : si aucune fiche ne touche un fait scellé, X = 0 ne dit
  rien. On rapporte le nombre de fiches confrontables ; à zéro, C6 n'a pas de verdict.
- **La session web l'écrit** et écrira aussi les lois : la table du §4 lui dit ce qui est attesté,
  donc ce qu'un « bon » modèle devrait trouver. Garde-fou : C5 (part A1 + A2) est une grandeur
  rapportée, pas un verdict ; seul X juge, et X se juge sur la moitié scellée.
- **Les familles** (§3) décident de beaucoup : trop larges, tout devient A1 ; trop étroites, rien ne
  l'est. Le nul au hasard, classé par le même guide, sert de référence : une part A1 qui ne
  dépasse pas la sienne ne dit rien.
- **Beaucoup de besoins de la préhistoire sont hors de J1** (chasser, fouir, parer) : des entrées
  attestées ne trouveront pas de fiche, et l'absence de l'épieu ne dira rien.
