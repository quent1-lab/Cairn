# E3D — essai d'une vue 3D pixel-art (2026-11-23)

Décision de l'utilisateur (cadrage §22, §23) : une 3D stylisée serait la plus agréable pour
se promener dans le monde, dans le même style pixel-art, à condition d'en connaître le coût.
Cet essai mesure ce coût **avant** de décider ; il ne touche pas au client.

- **Objectif** : savoir si une 3D pixel-art tient la cadence sur les machines de
  l'utilisateur, avec le vrai terrain, les arbres et les objets en nombre réel, caméra en
  mouvement, et si son rendu reste dans le style (`docs/domaines/STYLE.md`).
- **Maillon** : le regard (expérience n° 2, se promener et suivre un humain).
- **Jalon** : la décision de rendu (cadrage, compilation I.1 question 2) avant la maquette
  de la plateforme.
- **Budget** : une session de travail. Au-delà, on garde l'essai tel qu'il est et on écrit
  ce qui manque.
- **Fin** : la page publiée avec son banc intégré, les chiffres de l'utilisateur relevés ici,
  la décision écrite.

## Conception
- **Données réelles** : seed 42, une région de 4 km × 4 km autour du camp de la scène de
  référence, tirée de `worldgen` (altitude, biome par la grille d'humidité du client) et du
  décor du client (`decor::decor_at` : arbres, buissons, rochers ; sans les herbes, rendues
  par la couleur du sol). Autour, un terrain lointain de 32 km × 32 km à 64 m de pas.
  Exemple d'export : `crates/client/examples/e3d_export.rs`.
- **Rendu** (WebGL2, page autonome) : scène rendue en basse résolution (÷ 2 à ÷ 4) puis
  agrandie sans lissage ; éclairage par la pente en quelques paliers, trame ordonnée 4×4
  légère ; contour tiré des écarts de profondeur ; arbres et objets en sprites pixel face à
  la caméra (instanciés) ; eau sous le niveau de la mer.
- **Caméra** : tourner autour d'un point, incliner, zoomer de la vue large (≈ 30 km) à la
  loupe (≈ 30 m), se déplacer ; projection en perspective ou orthographique (l'isométrique
  devient un angle de la caméra).
- **Banc intégré** : trois vues (large, moyenne, loupe), chacune 8 s caméra en rotation ;
  relève la médiane d'images par seconde et le 95ᵉ centile du temps d'image.
- **Réglages exposés** : pas du maillage (4, 8, 16 m), portée des arbres, facteur de pixel,
  exagération du relief.

## Prédictions (écrites avant la mesure)
- Nombre d'objets dans la région : 100 000 à 600 000 (forêt tempérée : ≈ 0,1 à 0,15 arbre
  par tuile de 2 m).
- **PC de l'utilisateur** (machine de référence de ISO) : cadence de l'écran (≥ 55 images/s
  médianes) aux trois vues, maillage à 4 m et tous les arbres.
- **Téléphone de l'utilisateur** : 15 à 30 images/s avec tout ; ≥ 30 avec un maillage à 8 m
  et les arbres à moins de 500 m.
- Ce qui réfuterait : le PC sous 30 images/s avec tout. Il faudrait alors des niveaux de
  détail (terrain par blocs, arbres lointains en texture) et le coût estimé (2 000 à
  4 000 lignes) monterait.

## Seuil de décision (écrit avant)
La 3D est retenue si : PC ≥ 55 images/s médianes et 95ᵉ centile < 25 ms aux trois vues ;
téléphone ≥ 30 images/s médianes en vue moyenne, caméra en mouvement ; **et** l'utilisateur
juge le rendu dans la ligne pixel-art. Sinon, on garde le canvas 2D (au plus quatre angles
fixes).

## Fait (2026-11-23)
- Export : `cargo run --release -p cairn-client --example e3d_export 42 749860 1049860 out/e3d`
  (2 min 19 de compilation, 22 s d'export). Région proche 1 025 × 1 025 sommets (4 m),
  lointain 501 × 501 (64 m). **809 438 objets** : 646 350 feuillus, 163 088 buissons ; ni
  conifère, ni palmier, ni rocher (la région est en forêt tempérée et en prairie). Relief
  presque plat à l'échelle vraie (d'où le réglage « relief ×2, ×4 »).
- **Prédiction du nombre d'objets réfutée** : 809 000, au-dessus de la fourchette de 100 000 à
  600 000.
- Page : `docs/domaines/interface/maquettes/e3d.html`, publiée à
  https://claude.ai/artifact/19BprhmBStHcGDxkuW6i8n (données en base64 : le service ne sert
  pas les `.bin`). Données brutes dans `out/e3d/` (hors git).
- Choix de dessin ajoutés en route : une clairière de 22 m autour du camp, et les arbres
  entre l'œil et la cible qui s'effacent (sinon la loupe ne voit que des houppiers), comme
  les houppiers éclaircis de la loupe actuelle. Une hutte, deux abris, cinq humains et un
  feu posés au camp pour juger l'échelle.
- Vérifié sur la VM en rendu logiciel (réglages légers : maillage 16 m, arbres à 300 m,
  pixel ×4) : les trois vues s'affichent, aucune erreur. **La VM ne dit rien de la cadence** :
  les chiffres viennent des machines de l'utilisateur.

## Mesures de l'utilisateur
Coller ici le résultat du banc (bouton « Copier le résultat »), réglages par défaut
(maillage 4 m, tous les arbres, pixel ×3, relief vrai, perspective), sur le PC puis sur le
téléphone.

### PC de l'utilisateur, banc 1 (2026-11-23, 11 h 49, page `c04fb44`)
Intel HD Graphics (ANGLE Direct3D11), écran 1 591 × 849, dpr 1, **pixel ×2, arbres à 300 m,
relief ×4**, maillage 4 m, perspective ; 809 445 objets, 2,6 millions de triangles.

| vue | médiane (images/s) | pire 5 % (ms) | images |
|---|---|---|---|
| large | 90 | 11,1 | 721 |
| moyenne | 90 | 11,1 | 718 |
| loupe | 90 | 22,2 | 677 |

- 90 images/s = la cadence de l'écran (11,1 ms par image) : plafond de synchronisation, la
  marge réelle n'est pas mesurée. À la loupe, au moins 5 % des images en sautent une.
- **Seuil du PC tenu dans ce régime** (≥ 55 images/s, pire 5 % < 25 ms ; la loupe à 22,2 ms
  est juste dessous), sur une carte graphique intégrée.
- **Pas encore le régime du seuil** : les arbres étaient limités à 300 m (les réglages par
  défaut les montrent tous). Le pixel ×2 coûte plus que le ×3 par défaut ; les 809 000 objets
  passent quand même dans le vertex shader (le tri par distance s'y fait). Reste : le banc
  avec tous les arbres, le téléphone, le jugement du rendu en mouvement.

### PC de l'utilisateur, banc 2 (2026-11-23, 11 h 52) : le régime du seuil, tous les arbres
Mêmes machine et réglages que le banc 1, **arbres : tous**.

| vue | médiane (images/s) | pire 5 % (ms) | images en 8 s | moyenne (images/s) |
|---|---|---|---|---|
| large | 90 | 22,2 | 685 | ≈ 86 |
| moyenne | 90 | 22,2 | 605 | ≈ 76 |
| loupe | 90 | 22,2 | 643 | ≈ 80 |

- **Seuil du PC tenu** aux trois vues (médiane ≥ 55, pire 5 % < 25 ms), mais **de peu** : en
  vue moyenne, environ une image sur six en saute une (moyenne ≈ 76 contre 90). Pixel ×2,
  plus exigeant que le ×3 par défaut ; carte graphique intégrée.
- Marge connue si besoin, non essayée : ne pas envoyer au vertex shader les arbres hors de
  portée (tri par blocs côté processeur), arbres lointains en texture.
- Reste : le téléphone, le jugement du rendu en mouvement.

### Téléphone de l'utilisateur (2026-11-23, 11 h 54)
Samsung Xclipse 540 (ANGLE, Vulkan 1.3), tampon 768 × 1 350 (dpr 2,81 plafonné à 2), pixel
×3, **tous les arbres**, maillage 4 m, relief ×1, **isométrique** (orthographique).

| vue | médiane (images/s) | pire 5 % (ms) | images en 8 s |
|---|---|---|---|
| large | 60 | 16,8 | 480 |
| moyenne | 60 | 16,8 | 481 |
| loupe | 60 | 16,8 | 481 |

- La cadence de l'écran (60), **aucune image sautée** (480 images en 8 s). Prédiction (15 à
  30 images/s avec tout) **réfutée par le haut**.
- **Seuil du téléphone tenu** largement (≥ 30 en vue moyenne).

## Bilan des chiffres
Les deux seuils chiffrés sont tenus avec le vrai terrain et ses 809 000 objets : le PC
(carte intégrée, pixel ×2) à la cadence de l'écran avec peu de marge, le téléphone sans
aucune image sautée. Reste le troisième critère : le jugement du rendu par l'utilisateur.

## Ce que l'essai ne couvre pas
- Une région plate de forêt tempérée et de prairie : ni relief marqué, ni conifères, ni
  rochers, ni côte.
- Rien ne bouge : pas de bêtes ni d'humains animés, pas de constructions en nombre, pas de
  simulation ni d'interface qui tournent dans le même onglet.
- 4 km de détail seulement : le chargement en continu des régions, le globe et ses niveaux
  de détail ne sont pas essayés.
- 8 s par vue : ni l'échauffement du téléphone, ni la batterie, ni la mémoire sur une
  longue séance.

## Retours de l'utilisateur sur la version 1 (2026-11-23, midi)
- Un grand disque sans arbres en bas de l'écran : l'effacement des arbres devant la caméra
  (tous ceux à moins de 0,8 × la distance de l'œil) était bien trop large.
- Dézoomé, les arbres ne ressemblent à rien et scintillent un peu (sprites plus petits que
  quelques pixels).
- Sur PC, impossible de se déplacer (le clic droit ne marchait pas : `e.button` est faux
  pendant un déplacement de pointeur) ; sur le téléphone, oui.
- Un carré d'arbres seulement : seule la région proche (4 km) avait du décor.
- Le relief ne change rien ; pixel ×2 jugé bien ; style, couleurs et fondus à retravailler.

## Version 2 (2026-11-23)
- **Relief mesuré** : le point le plus vallonné à moins de 150 km du camp (seed 42) n'a que
  **51 m d'amplitude sur 2 km** (49 m à moins de 20 km). Le générateur actuel n'a presque pas de
  relief à l'échelle d'une promenade : c'est une limite du monde, pas du rendu (cadrage §11.4,
  P7). La version 2 se centre sur ce point (`e3d_export … colline 150`, 772 911 objets).
- **Houppiers au loin** : au-delà de la distance où un arbre de 14 m fait 7 pixels du tampon,
  les sprites laissent la place à une texture de houppiers tirée du couvert du client
  (`decor::canopy_cover`, exporté par sommet, sur les 32 km) ; passage étalé par la trame et
  par un seuil propre à chaque arbre. Plus loin encore, quand un houppier ferait moins de
  2,5 pixels, la forêt devient une trame de sa densité (rien de plus fin que deux pixels :
  contre le scintillement).
- Effacement des arbres seulement dans un couloir étroit entre l'œil et la cible, et
  seulement de près (moins de 250 m).
- Commandes : souris, glisser = se déplacer, clic droit (ou Ctrl, Maj) = tourner ; deux
  doigts = zoomer, tourner, incliner ; clavier.
- Style : prés et taches à trois échelles, fondu tramé entre biomes, eau selon la
  profondeur avec un liseré, ciel en dégradé tramé ; pixel ×2 par défaut.
- Vérifié sur la VM en rendu logiciel : trois vues, aucune erreur.

### PC de l'utilisateur, banc 3 (2026-11-23, 12 h 13, version 2)
Intel HD Graphics, **écran 2 509 × 1 153 (dpr 1,25)** (le banc 1-2 : 1 591 × 849, dpr 1), pixel ×2,
tous les arbres, maillage 4 m, relief vrai, perspective ; 772 911 objets.

| vue | médiane (images/s) | pire 5 % (ms) | images en 8 s |
|---|---|---|---|
| large | 72 | 34,8 | 510 |
| moyenne | 72 | 34,8 | 486 |
| loupe | 72 | 35,0 | 479 |

- **Seuil du PC non tenu** dans ce régime : pire 5 % ≈ 35 ms (seuil 25), ≈ 60 images/s en
  moyenne.
- **Deux choses ont changé à la fois** : l'écran (tampon basse résolution ×1,37, composition
  à pleine résolution ×2,1) et le rendu (version 2 : bruits du sol, houppiers au loin). Le
  banc ne dit pas laquelle coûte. D'où le réglage « Sol : riche / simple » de la version 3,
  qui isole le coût du sol sur le même écran.
- Retour de l'utilisateur : « il manque la diversité dans l'affichage des éléments ».

## Version 3 (2026-11-23)
- **Diversité** (cadrage §14 : la simulation garde des types fonctionnels, l'affichage les
  décline en essences) : huit essences de feuillus (chêne, peuplier, bouleau, hêtre, jeune,
  sec, fruitier, tilleul), réparties en peuplements par un bruit de ~110 m, avec quelques
  jeunes, fruitiers et arbres secs isolés ; huit variantes de buissons (baies, fleurs,
  fougère), de rochers (dont moussus), de conifères, de palmiers ; par objet, une taille
  (×0,78 à ×1,22), un miroir et une teinte tirés de sa position. Au camp : dix humains de
  peau et de chevelure différentes, hutte de branches, hutte de peaux, pare-vent. Au loin, la
  texture des houppiers prend la teinte du peuplement. Des fleurs dans les prés, de tout près.
- **Réglage « Sol »** : riche (version 2 et plus) ou simple (sans les bruits du sol ni les
  houppiers dessinés au loin, seulement leur trame), pour mesurer le coût du sol.
- Diversité purement dessinée, tirée de la position : rien n'est simulé (une essence n'a ici
  aucune propriété). Dans le cadrage, l'essence viendra des traits de la flore (§14).

### PC de l'utilisateur, bancs 4 et 5 (2026-11-23, 12 h 22 et 12 h 28, version 3)
Grand écran (2 509 × 1 153, dpr 1,25), pixel ×2, tous les arbres, maillage 4 m, relief ×4.

| sol | vue | médiane (images/s) | pire 5 % (ms) | images en 8 s |
|---|---|---|---|---|
| riche | large | 72 | 27,8 | 568 |
| riche | moyenne | 72 | 27,9 | 529 |
| riche | loupe | 72 | 27,9 | 513 |
| simple | — | **invalide** | 1 000 à 32 000 | 42, 2, 1 |

- Le banc « simple » s'est figé : des images de 1 à 32 s, c'est la page passée en
  arrière-plan (le navigateur suspend l'animation). Inexploitable ; la version 4 interrompt
  le banc et le dit quand cela arrive.
- Sol riche, version 3 : pire 5 % ≈ 28 ms, contre ≈ 35 ms pour la version 2 au banc 3, alors
  que la version 3 fait plus de travail. **L'écart entre deux bancs du même régime est donc de
  l'ordre de 7 ms** : un seul banc ne départage pas deux variantes ; il en faudra au moins
  deux par variante, à la suite, page au premier plan.
- Seuil du PC (pire 5 % < 25 ms) **non tenu sur le grand écran** (≈ 28 ms), tenu sur l'écran
  du portable (banc 2).

Retours de l'utilisateur : « c'est mieux, mais on sent qu'il y a une fonction mathématique là
dedans » (les peuplements en taches de bruit ; à reprendre avec le moteur du serveur, quand la
flore portera ses essences) ; l'isométrique actuel est **beaucoup plus net** que la 3D : il
faut du **pixel art « haute résolution »**.

## Version 4 (2026-11-23)
- **Sprites à plusieurs résolutions** : chaque forme est décrite en coordonnées continues et
  redessinée pixel par pixel à quatre niveaux (12 × 18 à 96 × 144 pixels par case), contour
  d'un pixel compris ; la carte choisit le niveau dont un texel vaut à peu près un pixel du
  tampon. C'est le principe de l'isométrique actuel (un sprite généré par taille de tuile).
- **Pixel ×1** ajouté et choisi par défaut (le tampon à la résolution de l'écran en pixels CSS).
- Les houppiers dessinés commencent à la portée choisie quand elle est plus courte que le seuil.
- Le banc s'interrompt si la page passe en arrière-plan.

### PC de l'utilisateur, bancs 6 et 7 (2026-11-23, 12 h 36 et 12 h 39, version 4, pixel ×1)
Grand écran (2 509 × 1 153, dpr 1,25), tous les arbres, maillage 4 m, relief vrai,
perspective. Un banc par variante (deux étaient demandés) : l'écart entre deux bancs du même
régime a déjà atteint ≈ 7 ms (bancs 3-4).

| sol | vue | médiane (images/s) | pire 5 % (ms) | images en 8 s |
|---|---|---|---|---|
| riche | large | 72 | 41,6 | 485 |
| riche | moyenne | **49** | 41,7 | 421 |
| riche | loupe | 72 | 41,9 | 434 |
| simple | large | 72 | 27,9 | 546 |
| simple | moyenne | 72 | 34,7 | 479 |
| simple | loupe | 72 | 34,6 | 476 |

- **Pixel ×1 sur le grand écran : seuil non tenu**, sol riche ou simple (pire 5 % 28 à 42 ms ;
  seuil 25). Le sol riche coûte ≈ 7 à 14 ms au pire 5 % et fait tomber la médiane à 49 en vue
  moyenne : écart au-dessus du bruit observé pour la médiane, à la limite pour le pire 5 %.
- Netteté jugée meilleure par l'utilisateur ; des cimes coupées net : des masses de houppier
  sortaient de leur case (hêtre, chêne, fruitier, palmes). Recentrées (version 5, vérifié :
  aucune masse à moins d'une unité du bord).

## Bilan au budget (2026-11-23)
| machine | réglage | verdict |
|---|---|---|
| téléphone (Xclipse 540) | ×3, tout | tenu, sans image sautée |
| PC, écran du portable (1 591 × 849) | ×2, tout | tenu de peu (pire 5 % 22 ms) |
| PC, grand écran (2 509 × 1 153) | ×2, sol riche | non tenu (≈ 28 ms) |
| PC, grand écran | ×1 (le rendu net voulu) | non tenu (28 à 42 ms) |

La version brute — tout le terrain à 4 m (2,6 millions de triangles) et les 773 000 objets
traités à chaque image, bruits du sol calculés pixel par pixel — tient sur le téléphone et sur
l'écran du portable, pas sur le grand écran au rendu net, avec une carte graphique intégrée.
**Optimisations connues, non essayées** : terrain par blocs à niveaux de détail (de 2,6
millions à quelques centaines de milliers de triangles), tri des objets par blocs côté
processeur (n'envoyer que ceux à portée), bruits du sol précalculés en texture. Leur gain
n'est pas mesuré.

## Exigence de l'utilisateur (2026-11-23) : les constructions ne suivent pas la caméra
Dans l'essai, huttes et pare-vent sont des sprites tournés vers la caméra, comme les arbres.
Pour des villages structurés (rues, alignements, murs communs, cadrage §17), une construction
doit garder **son orientation dans le monde**, sinon les plans et les chemins deviennent
incohérents dès qu'on tourne.
- **R** : les constructions en **volumes simples** (quelques dizaines de faces : dôme, cône,
  pan incliné, murs), texturés en pixel art et éclairés par paliers comme le terrain, avec le
  même contour ; les arbres et les plantes restent des sprites face à la caméra (ils sont à
  peu près symétriques autour de leur axe) ; les humains et les bêtes en sprites **orientés**
  (huit directions, selon leur cap et l'angle de la caméra).

## Version 6, le dernier essai (2026-11-23, décision de l'utilisateur)
Même rendu que la version 5, trois optimisations et les constructions en volumes :
- **Terrain par blocs** de 256 m (16 × 16) à cinq niveaux de détail (4 à 64 m) : chaque bloc
  prend le plus gros pas dont une maille fait au plus 4 pixels, jamais plus fin que le
  réglage « maillage » ; une jupe bouche les fentes entre niveaux ; blocs derrière la caméra
  ignorés. Terrain lointain au pas de 128 m.
- **Objets triés par blocs** de 256 m côté processeur : seuls les blocs à portée et devant la
  caméra vont à la carte graphique (avant : les 773 000 à chaque image).
- **Bruit du sol lu dans une texture** de 128 × 128 (bilinéaire, mipmaps) au lieu d'être
  calculé (≈ 30 hachages par pixel avant).
- **Constructions en volumes fixes dans le monde** (exigence de l'utilisateur) : un village le
  long d'un chemin de 90 m — dômes de branches et tentes de peaux tournés vers le chemin,
  porte ou ouverture sombre, un pare-vent ; motif de branches ou de peaux, éclairage par
  paliers. Chemin en terre battue et sol foulé autour. Humains et feu restent des sprites.
- Le banc relève aussi les triangles et les objets dessinés par image (médiane par vue).
- Vérifié sur la VM en rendu logiciel : trois vues, aucune erreur (un premier passage
  n'affichait aucun sprite : tampon non lié avant `vertexAttribPointer`, corrigé).
- Ce qui n'est pas fait : humains et bêtes orientés sur huit directions (R de l'exigence).

### PC de l'utilisateur, bancs 8 et 9 (2026-11-23, 12 h 47 et 12 h 49, version 6, pixel ×1)
Grand écran (2 509 × 1 153, dpr 1,25 ; **l'écran rafraîchit à 144 Hz**, d'où des médianes de
72 ou 144), tous les arbres, maillage 4 m, relief vrai, perspective.

| sol | vue | médiane | pire 5 % (ms) | images en 8 s | triangles | objets dessinés |
|---|---|---|---|---|---|---|
| riche | large | 144 | 7,3 | 1 099 | 171 k | 0 |
| riche | moyenne | 48 | 41,7 | 407 | 2 109 k | 760 k |
| riche | loupe | 72 | 27,8 | 595 | 1 440 k | 420 k |
| simple | large | 144 | 7,1 | 1 153 | 171 k | 0 |
| simple | moyenne | 72 | 35,0 | 459 | 2 096 k | 742 k |
| simple | loupe | 140 | 27,8 | 651 | 1 440 k | 505 k |

- **Vue large : seuil tenu très largement** (7 ms, la cadence d'un écran à 144 Hz) ; avant
  (version 4) : 42 ms. Les blocs et les niveaux de détail font leur travail quand le terrain
  est loin.
- **Vue moyenne et loupe : seuil non tenu** (28 à 42 ms). Les compteurs disent pourquoi : en
  pixel ×1, le critère « une maille fait au plus 4 pixels » garde le terrain à 4 m sur
  presque toute la région (2,1 millions de triangles), et le seuil « un arbre fait au moins
  7 pixels » envoie les arbres jusqu'à ≈ 2,9 km (760 000 objets en vue moyenne, 420 000 à la
  loupe, qui regarde vers l'horizon). Les deux critères ont été posés pour le pixel ×2-×3.
- **Leviers identifiés, non mesurés** : rendre les deux critères relatifs au pixel (maille de
  8 pixels, arbre d'au moins 14 à 16 pixels avant de passer à la texture des houppiers).

## Clôture de l'essai (2026-11-23)
L'utilisateur : « j'aime bien, c'est mieux ; ça suffira pour l'instant ». **Essai clos.**
- Le rendu 3D pixel-art (version 6) plaît : netteté du pixel ×1, diversité, village en
  volumes fixes.
- Coût : tenu sur le téléphone (×3) et sur l'écran du portable (×2) ; en ×1 sur le grand
  écran, tenu en vue large, pas en vue moyenne ni à la loupe ; les deux critères à rendre
  relatifs au pixel sont la suite évidente, à mesurer quand la vue sera construite.
- Décision de rendu (3D ou non) : à écrire au plan de phases ; cet essai en donne les
  chiffres.
- Ce que l'essai n'a pas couvert : le relief marqué (le monde n'en a pas, voir la version 2),
  les bêtes et les humains en mouvement, le globe, la simulation dans le même onglet, la
  batterie sur une longue séance.

## E3D-R : le rendu sur un relief réel (2026-11-23, demande de l'utilisateur)
« Des tests sur de vrais reliefs : montagne, falaise, cascade, grotte. » Le monde de Cairn
n'en a pas (51 m sur 2 km au plus, version 2) : produire ce relief est l'affaire du
générateur (session sim, cadrage §11.4, P7). Pour tester **le rendu**, on prend un relief
terrestre : le **cirque de Gavarnie** (Pyrénées), altitudes Terrarium (Mapzen, AWS Open
Data), tuiles z13 (14 m, suréchantillonnées à 7 m ; z14 a des tuiles vides le long du
méridien de Greenwich, qui traverse le cirque) et z11 au loin (112 m, 56 km).
- Préparation : `scripts/e3d_relief.js` (`node scripts/e3d_relief.js <tuiles> out/e3dr`) :
  décodage PNG maison, mosaïque, écoulement D8 (torrents au-delà de ≈ 0,07 km² de bassin),
  chutes là où un torrent tombe de plus de 1,1 m par mètre (≈ 48°), grottes au pied des pentes
  de plus de 48°, végétation par l'altitude et la pente (hêtraie sous 1 350 m, sapinière
  jusqu'à 1 850, estive, éboulis, névés au-dessus de 2 850 m), camp sur le replat le plus plat
  sous 1 800 m. **Règles de dessin, rien de simulé.**
- Mesuré : altitudes 1 288 à 3 267 m ; 92 749 arbres, 34 932 rochers, 29 mailles de chute,
  4 grottes ; **0,19 % seulement des sommets dépassent 60°** : à 14 m de résolution, les
  parois de 400 m du cirque deviennent des pentes de 50-60°. La « Grande Cascade » ressort
  comme un ruban sur une pente raide, pas comme une chute libre.
- Rendu ajouté (`docs/domaines/interface/maquettes/e3d-relief.html`, publiée à
  https://claude.ai/artifact/U66HVBnwRYaCMpZ2N3ko1F) : roche en strates sur les pentes de plus de
  ≈ 35°, neige sur les replats d'altitude, torrents (rives en biais), chutes d'eau animées en
  rubans qui suivent la pente (du pied à la maille amont), grottes en arches sombres bordées
  de roche (volumes), boutons « Chute » et « Grotte » pour y aller ; l'œil ne passe jamais
  sous le sol.
- Limites vues sur la VM : les parois ne sont pas verticales (résolution des données) ; une
  arche de grotte posée sur une pente douce ressemble à un portail ; les rubans d'eau vus de
  côté font des parallélogrammes ; les strates restent régulières. Un vrai surplomb ou une
  grotte creusée demandent autre chose qu'une carte des hauteurs (des volumes).

### Téléphone de l'utilisateur, relief réel (2026-11-23, 13 h 09)
Samsung Xclipse 540, tampon 768 × 1 350 (dpr 2,81 plafonné à 2 ; pixel ×1 = 384 × 675 pixels
de rendu), sol riche, tous les arbres, maillage 4 m, relief vrai, perspective ; 175 897
objets.

| vue | médiane | pire 5 % (ms) | images en 8 s | triangles | objets dessinés |
|---|---|---|---|---|---|
| large | 60 | 16,7 | 482 | 175 k | 0 |
| moyenne | 60 | 16,7 | 481 | 1 533 k | 119 k |
| loupe | 60 | 16,8 | 481 | 1 104 k | 80 k |

- La cadence de l'écran, **aucune image sautée**, avec 1,5 million de triangles en vue
  moyenne. Le relief marqué ne coûte rien de visible au téléphone ; la scène a 4,4 fois moins
  d'objets que la seed 42 (forêt seulement sous 1 850 m).

### Retour de l'utilisateur et clôture d'E3D-R (2026-11-23)
« Le rendu relief me plaît bien ; les rivières ne sont pas très naturelles, mais ça se
réglera plus tard ; les grottes sont un peu bizarres, juste l'entrée dans le vide, mais ça
va ; les chutes d'eau, ça passe. » **E3D-R clos.** Les falaises verticales, les surplombs et
les grottes creusées (des volumes en plus de la carte des hauteurs) deviennent **un point du
plan de phases** (décision de l'utilisateur).

## 3D-a : les seuils de détail rapportés au pixel (2026-11-23, plan de phases)
Étape du plan (`docs/PLAN.md` §1, `PLAN-WEB.md` §4.1) : rendre les deux critères de niveau de détail relatifs au
pixel, puis faire mesurer la cadence par l'utilisateur sur le grand écran. **Un changement, une chose** : seuls les
deux seuils changent ; tout le reste est la version 6.
- **Changement** (`maquettes/e3d-a.html`, interrupteur « Niveau de détail ») : en v6, une maille fait au plus
  4 pixels du tampon et un arbre au moins 7 ; posés pour le pixel ×2, ils valent 8 et 14 pixels d'écran. « Relatif au
  pixel » les garde en pixels d'écran : maille ≤ max(4, 8/px), arbre ≥ max(7, 14/px) pixels du tampon. Au pixel ×1 :
  8 et 14 ; aux pixels ×2 à ×4 : rien ne change. L'interrupteur permet de comparer v6 et 3D-a dans la même séance.
- **Prédiction** (écrite avant, PLAN-WEB §4.1) : en vue moyenne au pixel ×1, triangles 2,1 M → moins de 0,8 M ;
  objets dessinés 760 k → moins de 250 k ; seuil tenu.
- **Seuil de décision** (celui d'E3D) : médiane ≥ 55 images/s et pire 5 % < 25 ms aux trois vues, sur le grand
  écran (2 509 × 1 153, dpr 1,25), pixel ×1, sol riche, tous les arbres, maillage 4 m, relief vrai, perspective.
  S'il n'est pas tenu : la vue moyenne garde le pixel ×2 sur le grand écran.
- **Ce qui réfuterait** : les comptes ne baissent pas dans ce rapport (le critère n'est pas ce qui limite), ou la
  cadence ne suit pas les comptes (le goulot est ailleurs : remplissage, sprites, texture).
- **Comptes mesurés sur la VM** (2026-11-23, Chromium sans carte graphique, fenêtre de 2 007 × 922 px CSS à dpr 1,25 =
  le grand écran ; caméra fixe ; les comptes ne dépendent pas de la carte graphique, la cadence si) :

  | vue | v6 : k triangles | 3D-a : k triangles | v6 : k objets envoyés | 3D-a : k objets envoyés |
  |---|---|---|---|---|
  | large | 171 | 142 | 0 | 0 |
  | moyenne | 2 105 | 1 162 | 736 | 695 |
  | loupe | 1 475 | 956 | 425 | 425 |

  Les comptes v6 retrouvent ceux des bancs 8-9 de l'utilisateur (171 k, 2 109 k, 1 440 k triangles ; 760 k et
  420 k objets) : même régime. **Prédiction réfutée** : en vue moyenne, 1,16 M triangles (prédit < 0,8 M) et
  695 k objets (prédit < 250 k). Cause, lue dans le code : les objets sont **envoyés par blocs de 256 m** jusqu'à
  ≈ 1,9 × la distance seuil (pour l'arbre le plus haut, à la plus grande échelle), puis écartés un par un dans le
  vertex shader ; en vue moyenne, la région exportée (4 × 4 km autour du camp) tient presque entière dans ce rayon,
  même divisé par deux. Le seuil relatif réduit donc les sprites **dessinés**, pas les objets qui passent dans le
  vertex shader. Levier repéré, non essayé (un changement à la fois) : un tri plus fin que le bloc, ou un rayon
  d'envoi plus serré.
- **À mesurer par l'utilisateur** : la cadence des deux réglages dans la même séance. Si 3D-a tient le seuil, le
  goulot était le terrain ou le remplissage ; sinon, c'est le passage des objets dans le vertex shader.
- **Téléphone de l'utilisateur, 3D-a** (2026-11-23, 23 h 59) : Samsung Xclipse 540 (Vulkan), écran 1 960 × 3 532
  (dpr 2,81), portrait, pixel ×1, niveau de détail « relatif au pixel », sol riche, maillage 4 m, tous les arbres,
  relief vrai, perspective ; 772 917 objets.

  | vue | médiane | pire 5 % (ms) | images en 8 s | k triangles | k objets |
  |---|---|---|---|---|---|
  | large | 60 | 16,8 | 480 | 161 | 0 |
  | moyenne | 60 | 16,8 | 480 | 2 041 | 742 |
  | loupe | 60 | 16,7 | 481 | 1 440 | 505 |

  La cadence de l'écran, aucune image sautée, au pixel ×1 avec la scène entière (2 M triangles en vue moyenne ; le
  tampon en portrait a plus de lignes que celui du grand écran, d'où des comptes proches de la v6 au PC). Pas de
  passage v6 au téléphone, et ce n'est pas le régime de la décision : **le banc du grand écran reste à faire**
  (l'utilisateur, le 2026-11-24).
- **PC de l'utilisateur, v6 puis 3D-a dans la même séance** (2026-11-24, 8 h 40-8 h 42) : Intel HD Graphics
  (ANGLE, Direct3D 11), tampon **2 880 × 1 800** (dpr 2,00, soit 1 440 × 900 px CSS), pixel ×1, sol riche, maillage
  4 m, tous les arbres, relief vrai, perspective ; 772 917 objets.

  | vue | v6 : médiane / pire 5 % | 3D-a : médiane / pire 5 % | v6 : k tri. / k obj. | 3D-a : k tri. / k obj. |
  |---|---|---|---|---|
  | large | 60 / 16,7 ms | 60 / 16,7 ms | 165 / 0 | 142 / 0 |
  | moyenne | 60 / 16,7 ms | 60 / 16,7 ms | 2 067 / 743 | 1 144 / 657 |
  | loupe | 60 / 16,7 ms | 60 / 16,7 ms | 1 449 / 505 | 962 / 505 |

  Seuil tenu par **les deux réglages** : la cadence de l'écran (60 Hz), aucune image sautée. Les comptes 3D-a
  retrouvent ceux de la VM (−45 % de triangles en vue moyenne, −12 % d'objets ; loupe : −34 %, objets inchangés).
  **Le banc ne départage rien** : la v6 tient elle aussi, alors qu'elle échouait au pixel ×1 sur le grand écran
  (28 à 42 ms, médiane 72 : écran plus rapide que 60 Hz). Ce n'est pas l'écran du seuil (2 509 × 1 153, dpr 1,25) :
  le tampon a 1,8 × plus de pixels, mais l'écran plafonne à 60 Hz et cache la marge. Lecture possible, non
  prouvée : la carte et le pilote de ce poste ne sont pas ceux du grand écran, ou le pire 5 % du grand écran venait
  d'images au-delà de 60 Hz qui ratent leur créneau.
- **Verdict** (2026-11-24) : l'utilisateur n'a plus accès au grand écran ; l'écran de référence devient celui-ci
  (2 880 × 1 800, 1,8 × plus de pixels, donc plus exigeant au remplissage). **Seuil tenu, pixel ×1 partout**, par
  la v6 comme par 3D-a. 3D-a reste le réglage par défaut : même cadence, 45 % de triangles en moins en vue moyenne,
  donc plus de marge sous le plafond de 60 Hz (marge non mesurée : le banc ne lit que l'intervalle entre images).
  Le grand écran n'est pas tranché ; ce n'est plus le régime de l'utilisateur. Serveur 8092 arrêté.
