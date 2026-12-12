# J1 — le registre des lois et des juges (version 1, figée le 2026-11-27, avant le code)

Règles du registre (`J1.md` §2 bis, débat points 4 et 7) : **une loi** est une équation physique
avec sa source, écrite ici avant le code ; le code ne contient aucune loi hors de ce registre ; C3 et
le rapport lois / signatures comptent les entrées d'ici. **Un juge** est la propriété de la cible qui
décide d'un besoin ; il n'est jamais une constante libre. Chiffres, populations et degré de lecture :
`../SOURCES.md` (passes 2 à 11). Une révision (version 2, datée) n'est permise que pour un défaut de
spécification, jamais après avoir vu une run ; les runs déjà faites sont alors refaites.

## 1. Les besoins retenus et leurs juges

Quatre besoins sont jugés ; **transporter** sort de la version 1 (aucun juge sourcé pour un contenant).
Révision 1.1 (2026-11-27, débat des seuils, point 4) : « se couvrir » et « se chauffer au feu » ne sont
pas deux besoins mais **deux chemins d'un même besoin**, garder la chaleur, jugé par un seul bilan (L7).

| Besoin | Juge (propriété de la cible) | Valeur, aux deux bouts | Source |
|---|---|---|---|
| **B1 couper** une peau ou une chair | force d'amorce de coupe de la peau, par enfoncement | **F = 2 · BSI · t · J** ; peau de cerf fraîche t = 1,6 mm, J = 13-27 kJ/m² : 8-17 N (BSI 0,2) à 21-43 N (BSI 0,5) | McCarthy 2007 (lu) ; Naffa (lu) ; Purslow 1983 (seconde main) |
| **B2 percer** une peau | force de perforation | lame 8-18 N ; objet mousse 24-29 N | Ní Annaidh (lu) |
| **B3 briser un os** pour la moelle | nombre de coups d'un percuteur de 0,6-0,7 kg | humérus 1-4, radius 2-15 (cerf) ; en énergie, pont L3 : 20-110 J et 40-420 J cumulés | Pickering et Egeland 2006 (lu) |
| **B4 garder la chaleur** | bilan thermique du corps (L7) : la perte ne dépasse pas la production ; deux chemins, la couverture (R) et le feu (flux reçu, 95-240 W/m² à 1 m, 24-60 W/m² à 2 m pour 10 kW) | voir L7 et L8 | Scholander 1950 (lu) ; ISO 8996 (seconde main) ; Robinson (lu) ; Tihay, Tewarson (seconde main) |

B2 et B1 relèvent de la même physique (l'amorce d'une fissure dans la peau) : la loi L4 les sert
tous deux, et la perforation mesurée (B2) en est le **second compteur** (règle 5) : L4 donne 8-17 N
pour une pointe de BSI 0,2, Ní Annaidh mesure 8-18 N à la lame.

**Les mesures des besoins** (`cairn-matiere`, `besoins.rs`, pas 4) : chacune sans dimension, plus vaut
mieux, 1 est le seuil où le besoin est servi. B1 et B2 : la marge de force F_main / F_amorce (L4, L5) par
l'arête ou la pointe ; B3 : le coup rapporté au coup de référence, E / E_ref (L3, L6 ; le percuteur de Pickering ouvre un humérus moyen en 2 coups et vaut 1) ; B4 :
(production + gain) / pertes d'un corps au repos (L7), le feu par son flux (L8) × un **facteur
d'exposition** non sourcé, pris aux deux bouts, 0,25 et 0,5. **Règle : la pratique sourcée vaut 1** (relecture
de la session sim) ; elle tient pour les quatre : la lame d'1 µm avec une main de femme (B1, B2), le coup de
Pickering (B3), la fourrure de renne à 0 °C au repos (B4). Sécher sans effet retire un chemin vers garder la
chaleur (C3, déjà manqué par construction en v1).

## 2. Les lois

| # | Loi | Équation | Domaine de validité | Source (lecture) | Fait qui la teste |
|---|---|---|---|---|---|
| L1 | **détacher un éclat** | masse : ln m[g] = −4,8527 + 2,0076 ln PD[mm] + 0,049 201 EPA[°] (écart ×1,8), la même pour toute roche (Dogandžić 2020 ; le silex du CSV à ×1,34, dans l'écart) ; force seuil du verre : ln F[lbf] = 4,5408 + 0,602 734 ln m ; **critère de réussite (révision 1.3, 2026-11-27) : l'énergie du coup (L3), pas sa force** : E_requise = 1,54 J × (PD / 6,6 mm)^k × (K_Ic / 0,983)², k = 2 et 3 aux deux bouts ; ancrage Li et al. 2025, figure 8, lue au pixel (verre, bille de 133 g à 4,81 m/s, coup droit : éclats à 4,7 et 6,6 mm, aucun à 7,4, 8,5 et 11,1 mm) ; la roche par Griffith (G = K_Ic² / E', écart des modules négligé, ≈ 7 %) ; coup droit seulement, le bout difficile (un coup oblique détache 16 mm et plus) ; la force de L2 n'est plus que rapportée ; force seuil pour une roche de ténacité K_Ic (rapportée), × K_Ic / 0,983 (le silex, K_Ic 1,77, demande ×1,8, sur les 14 éclats de silex du CSV qui ont une force ; la ténacité du verre que cela suppose, ≈ 0,98, n'est pas sourcée : relecture de la session sim, un verre sodocalcique serait plus bas, à vérifier s'il est sourcé un jour) ; **une roche sans K_Ic au catalogue (quartzite, grès en v1) ne donne aucun éclat**, faute de donnée, et le rapport des runs le dit ; la vitesse du coup ne compte pas | PD 1,5-19 mm, EPA 55-95°, éclats 0,1-59 g ; matière conchoïdale seulement | Dibble et Rezek 2009 ; Li et al. 2022 et son CSV (ajustement de la session web) ; Dogandžić 2020 (lu) | **F6** (nouveau, ouvert) : le pic de 2,0 kN pour un éclat de verre (Dibble et Rezek 2009 §3.3) |
| L2 | **le coup donne une force** (choc de Hertz) | F(δ) = (4/3) E* √R δ^(3/2) ; l'énergie du coup s'y dépense : δ_max = (15 m v² / 16 E* √R)^(2/5), F_max = (4/3) E* √R δ_max^(3/2) ; 1/E* = (1−ν₁²)/E₁ + (1−ν₂²)/E₂ | contact élastique jusqu'à la rupture ; **sphère sur un plan, cible immobile** (nucléus calé sur une enclume ou au sol) ; une cible légère ou tenue prend une part de l'énergie (masse réduite m₁m₂/(m₁+m₂)) et deux surfaces courbes ont un rayon combiné (1/R = 1/R₁ + 1/R₂) : ces cas surestiment la force et comptent parmi les essais hors domaine (relecture de la session sim) ; ν des roches siliceuses non sourcé, (1−ν²) pris à 1 (erreur < 4 % pour ν ≤ 0,2) | F(δ) : Wikipédia « Contact mechanics » (lu), qui cite Johnson 1985 ; δ_max et F_max : conservation de l'énergie (dérivée ici) ; modules : silex 74,8 GPa, quartzite 50-90, grès 5-50 | un éclat de verre se détache dès 1,5 J (Li 2025) |
| L3 | **énergie d'un coup** | E = ½ m v² ; v = 4,3 à 9,0 m/s selon le tailleur ; m = masse de l'objet tenu. **Coup visé (J1 v2b, pas V)** : sur une roche à talon, E = énergie visée × lognormale de moyenne 1 et de CV 0,37 à 0,53, v = √(2E/m) plafonnée à 9,0 m/s ; l'énergie visée vient des croyances du tailleur (`J1-v2b-pasV.md` §4.4) | percuteur tenu à la main, 0,03-0,7 kg | Dapena 2006 (lu) ; Bril (cité par Li 2025) ; dispersion : Nonaka et al. 2010 (lu, tableau 7) | coup de taille de Dapena : 21,5-25,3 J à 0,625 kg |
| L4 | **amorcer une coupe ou une perforation** | F = 2 · BSI · t · J ; BSI d'un tranchant neuf 0,2, émoussé 0,5 ; la force d'amorce croît à peu près linéairement avec le rayon de pointe (McCarthy 2010 : ≈ 4,5 N à 1 µm sur PU), d'où **BSI(r) = 0,2 + 0,075 (r − 1 µm)** (0,2 à 1 µm, 0,5 au rayon de l'émoussé, non mesuré, pris de 5 à 20 µm aux deux bouts) ; la loi sous-estime le tableau 1 de McCarthy de 5 % (neuve) et 12 % (émoussée), toujours dans le même sens ; rayon d'un tranchant d'éclat : 1 et 5 µm, aux deux bouts (non sourcé, introuvable) | coupe par enfoncement (mode I) ; pas la coupe glissée | McCarthy 2007 et 2010 (lus) | **B2** : la perforation mesurée (Ní Annaidh) |
| L5 | **la main pousse et frappe** | force de poussée bornée par la préhension, **selon le sexe** de chaque humain : 291 N (femmes), 487 N (hommes) ; Hadza : 35 kg (σ 5,6) chez les hommes, ≈ 343 N ; une constante sourcée, gardée comme entrée du registre | | Tomkinson 2025 ; PMC3234546 (passe 2) | — |
| L6 | **briser un os** | l'os cède quand Σ E / E_ref atteint le juge de B3 (E_ref = 21,5-28,3 J, le coup de référence du pont, L3) : chaque coup compte en proportion de son énergie, **sans plafond** (règle 10 : un coup assez fort brise un os d'un seul impact, relecture de la session sim) ; un coup au-dessus de 28,3 J est hors domaine, signalé | os longs de cerf, décharnés, sur enclume | Pickering et Egeland 2006 (lu) ; hypothèse de pont écrite | contrôles : fémur de porc ½ F δ ≈ 16 J ; col du fémur 11-39 J |
| L7 | **bilan thermique** (B4, B5) | le corps tient si la perte sèche (T_peau − T_air) / (R_couverture + R_air) ne dépasse pas M − (respiration + diffusion cutanée), flux du feu (L8) ajouté ; M = 65 (repos) à 165 W/m² (travail moyen) ; T_peau = 35,7 − 0,0275 M (31,2-33,9 °C) ; R_air = 0,72 clo = 0,112 m²·K/W (air calme, corps nu) ; respiration et diffusion par les formules d'ISO 7730 (≈ 25 W/m² au repos, 36 au travail moyen, air sec à 10 °C ; 26 et 38 à 0 °C) ; le gain rayonné du feu s'ajoute par m² de corps (le facteur d'exposition du corps à un feu se pose avec le juge, pas 4) ; B4 juge le **confort** (peau à sa température de confort), pas la survie : dans le froid, la loi **exagère le besoin de se couvrir et de faire du feu**, donc facilite la découverte de ce qui y répond (le bout « trop facile » de la règle 10 ; vérifié au pas 5 : si C1b ou C8a en dépend, une borne basse de T_peau, la vasoconstriction, sera sourcée ou prise en fourchette). **La sueur est omise, volontairement** : le quatrième terme de Fanger, 0,42 (M − 58,15), ≈ 3 W/m² au repos et ≈ 45 au travail moyen, ne joue pas dans le froid ; la loi ne vaut donc pas au chaud, au-delà de la neutralité. La pression de vapeur p_a vient du plan des constantes (effet ≈ 5 W/m² à 1 kPa) ; fourrure ≈ proportionnelle à son épaisseur (renne 0,93-1,04 m²·K/W pour 31-38 mm), peau tannée 0,35 | air calme (< 0,2 m/s) ; le vent (h_c d'ASHRAE, tableau 6) hors de la version 1 | Scholander 1950 (figure lue) ; ISO 8996 (seconde main) ; ASHRAE Fundamentals 2017 ch. 9, tableau 7 (lu en partie) ; T_peau (Doherty et Arens, seconde main) ; ISO 7730 (formules de seconde main) ; Rangifer (seconde main) | **second compteur** : la loi donne une température critique du corps nu au repos de ≈ 29 °C, la source dit ≈ 28 °C (passe 2) |
| L8 | **le feu chauffe** | puissance Q = débit de bois × 16,9 MJ/kg (feu à trois pierres 10 ± 3 kW, 2,1 kg/h) ; flux reçu q = χ Q / 4π r², χ = 0,12-0,30 | source ponctuelle, r ≥ 1 m ; **le flux est celui de la face tournée vers le feu**, W/m² : le facteur d'exposition du corps (au plus 0,5, moins assis ; sourcé ou aux deux bouts, pas 4) le ramène au m² de corps entier que L7 additionne ; **le feu de Robinson cuit sous une marmite**, qui prend une part de la chaleur : un feu de veillée chaufferait plutôt plus, l'erreur va à l'inverse du biais de L7 et les deux se compensent en partie, sans qu'on sache de combien (relecture de la session sim) ; débit tenu constant en v1, il viendra de ce qu'on met au feu à J3 | Robinson (lu) ; Tihay, Tewarson (seconde main) | — |
| L9 | **le feu naturel** | départs par an = densité de foudre × efficacité d'allumage ; 0,94 impact/km²/an (Palouse) ; 0,3 (cultures) à 2,4 (forêt) feux pour 1 000 impacts ; prairie et steppe : la fourchette entière, aux deux bouts | | Palouse 2019 (lu) ; Tasmanie, Catalogne (seconde main) | — |
| L10 | **chauffer le silex** | ténacité K_Ic 1,77 (non chauffé) → 1,32 (250 °C) → 0,89 MPa·m^½ (350 °C) ; la force de détachement de L1 suit K_Ic en proportion (Griffith, σ = K_Ic / √(π a)) | 110-350 °C, roche de ténacité non chauffée 1,2-1,85 (silex, silcrètes mesurés) ; interpolée entre les points mesurés (la remontée à 300 °C gardée) ; hors domaine, la valeur du bord est gardée et signalée. **Limites** (relecture de la session sim) : la ténacité n'est qu'un indicateur, une roche non siliceuse de K_Ic 1,2-1,85 recevrait la courbe du silex ; au-delà de 350 °C, garder 0,89 rend la surchauffe aussi profitable que la bonne chauffe, alors qu'un silex trop chauffé se fendille (qualitatif, bien connu) : c'est le bout « trop facile » de la règle 10, vérifié au pas 5 (C1b, C8a) ; la remontée mesurée à 300 °C est signalée au balayage C9 | Nickel et Schmidt 2022, Schmidt 2019 (lus) | **F2** |
| L11 | **la chauffe change l'ocre** | goethite → hématite entre 250 et 350 °C | | doi:10.1007/s10973-010-0756-2 (passe 2) | **F5** |
| L12 | **le brai de bouleau** | l'écorce chauffée vers 450 °C ou moins donne ≈ 1 g de brai pour 100 g (monticule de cendres), 9,6 g sur structure surélevée | chauffe directe seulement en v1 (le monticule, 1 g / 100 g) ; fenêtre 350-400 °C (tube scellé), en rampe de 300 à 350 et de 400 à 450 °C (forme entre deux points non mesurée ; **la largeur de 50 °C est un choix**, à prendre aux deux bouts si L12 sert un jour un verdict) ; ne sert aucun besoin de la v1 | Kozowyk et al. 2017 (passe 2) | **F3** |
| L13 | **l'écrasement du talon** (J1 v2b, pas V) | un coup qui détache écrase le talon avec la probabilité logistique de cote ×1,24 par joule, ancrée à 19 % à 4,4 J (ordonnée déduite, −2,40) ; deux formes au banc : l'énergie totale du coup (la mesure), ou l'excès sur le requis du talon + 3,16 J (le requis du talon central favorable du silex) ; talon écrasé : l'éclat naît, le rognon n'a plus de talon | silex (K_Ic 1,68-1,86), 0-20 J | Nonaka, Bril et Rein 2010 (lu, passe 17) | 19 %, 7 %, 61 % de talons écrasés (experts, intermédiaires, novices) |

### L2 en ordre de grandeur, et ce qu'il dit de L1
Percuteur de 0,625 kg (R ≈ 39 mm) en quartzite sur du silex (E* ≈ 36 GPa) : F_max ≈ 2 kN à 0,3 m/s,
8,5 kN à 1 m/s, 49 kN à 4,3 m/s, 110 kN à 8,5 m/s. **Le seuil de force de L1 (0,5-2 kN pour un
éclat de quelques grammes) est donc dépassé par presque tout coup** : ce n'est pas la force qui limite
la taille, c'est la géométrie (épaisseur du talon, angle extérieur dans 55-95°) et le domaine où la
loi a été mesurée. Le contact élastique s'arrête à la rupture : F_max n'est atteinte que si l'éclat ne
part pas avant. Question ouverte pour le contradicteur : un coup qui ne détache rien, dans ce registre,
ne peut venir que d'une géométrie hors domaine.

## 2 bis. Hors du domaine d'une loi (débat des seuils, axe 2)

Aucune loi ne s'arrête au bord de son domaine par une porte : hors domaine, elle **se prolonge
continûment** (même équation), et le harnais **compte les essais faits hors domaine** dans chaque run ;
C9 balaie les bords (règle 10 : une porte tout ou rien doit être une impossibilité physique).
- **L1** : hors de PD 1,5-19 mm et d'EPA 55-95°, l'équation est prolongée ; la part d'éclats hors
  domaine est rapportée. Aucun drapeau « conchoïdal » : L1 s'applique à toute roche dont le registre
  donne E et K_Ic (verre, obsidienne, silex, basalte suivent la même relation, Dogandžić 2020) ; la
  force suit K_Ic (L10).
- **L4** : au-delà du rayon de l'émoussé, la force d'amorce est prolongée linéairement (hors
  domaine, compté). Le rayon de la lame émoussée de McCarthy n'est pas mesuré : il est pris **entre 5
  et 20 µm, aux deux bouts** ; la pente de BSI(r) en dépend (×4). Sur la peau de B1, la force atteint
  celle de la main (L5) vers 74-154 µm (émoussé à 5 µm, selon J) ou 300-730 µm (émoussé à 20 µm).
  **Ce qui est robuste : un bord d'au moins ≈ 0,7 mm (un galet) ne coupe pas une peau à la main**,
  aux deux bouts de l'émoussé et de J ; pour un bord plus fin, le résultat dépend du bout choisi
  (relecture de la session sim, 2026-11-27).
- **L7** : air calme seulement ; le vent n'est pas dans la version 1 (limite écrite, `J1.md` §5).
- **L8** : un feu dure tant qu'il a du bois, à 2,1 kg/h (même source) ; l'entretenir, c'est y
  remettre du bois. Le transporter n'a pas de loi : un feu reste où il est.

## 3. Les gestes et ce qui leur manque

L'ensemble **G** des gestes du modèle et des nuls (`J1-nuls.md` §1) : **frapper**, **frotter**,
**chauffer**, **mouiller ou sécher**, **lier**, appliqués à un ou deux objets.

| Geste | Lois qui lui donnent un effet | Ce qui manque (version 1 : le geste n'a pas d'autre effet) |
|---|---|---|
| frapper | L1, L2, L3, L6 | — |
| frotter | aucune | l'abrasion (aiguiser, polir une pointe d'os) et le feu par friction ne sont pas sourcés |
| chauffer | L8, L10, L11, L12 | la chauffe du bois (F1) n'a qu'un sens, pas de chiffres : elle reste un fait de test, sans loi |
| mouiller ou sécher | aucune en v1 (révision 1.2, 2026-11-27, pas 4) | le 0,35 m²·K/W d'une peau de renne « séchée et tannée » (Rangifer 1996, seconde main) ne dit ni si le pelage reste, ni comment l'isolation passe du frais au sec : sans loi du séchage, sécher ne change rien |
| lier | aucune | la résistance d'un lien ou d'un emmanchement |

Ces trous ne sont pas comblés par des constantes libres : un geste sans loi ne produit rien de
nouveau. Conséquence pour les nuls (`J1-nuls.md` §6) : N-H gaspille les essais de ces gestes ; le
rapport donne la part de ses essais qui changent quelque chose.

## 4. Les matières de départ

Les propriétés des matières (passes 2 et 11) : silex (E 74,8 GPa, K_Ic 1,7, conchoïdal), quartzite
(50-90 GPa), grès (5-50 GPa, non conchoïdal), bois (frêne, hêtre, bouleau : densité, module de
rupture, module d'élasticité ; Wood Handbook), os de cerf (B3), peau de cerf (B1), fourrure (L7),
écorce de bouleau (L12), ocre jaune (L11). Abondance par milieu : libre (`J1-nuls.md` §4).

## 5. Ce que ce registre a pu manquer
- **Aucune loi ne fait un tranchant d'un objet qui n'est pas un éclat** (os brisé, bois fendu), et
  aucune transformation n'améliore une couverture (la peau tannée, 0,35, isole moins que la fourrure
  brute, 0,93) : chaque besoin n'a qu'un chemin de découverte (débat des seuils, point 4 ; `J1.md` §3.1, C3).
- **L6 repose sur un pont** (le coup de bris vaut le coup de taille) ; trois mesures indirectes le
  soutiennent en ordre de grandeur, aucune ne le prouve.
- **L4 ne connaît pas la coupe glissée** (le geste de boucherie réel), plus facile que
  l'enfoncement : les forces de B1 sont un majorant.
