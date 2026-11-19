# ECH — l'échelle du monde dans la vue isométrique

## Revue d'entrée (2026-11-19)

Retour de l'utilisateur : « tout paraît gigantesque ». Précisé le même jour : **ce n'est
pas la projection isométrique, c'est le terrain lui-même** — l'échelle du monde paraît
surdimensionnée par rapport aux arbres et aux humains ; réaliste ou mal représenté ?

Deux questions séparées :
1. **Le monde** (worldgen, territoire sim) : à quelle échelle le terrain varie-t-il
   (biome, relief, eau), comparée à un paysage réel ? Si le monde est trop uniforme à
   l'échelle de la centaine de mètres, c'est une demande à la session sim (comme P6).
2. **La représentation** (client, territoire web) : la vue montre-t-elle ce que le monde a
   (sources, humidité, capacité) et le dessine-t-elle à la bonne taille ?

### Lecture du code (avant mesure)
- Projection : 2:1 = caméra à 30° de hauteur. Une hauteur de 1 m devrait faire
  0,306 × tw px (cos 30° × échelle horizontale 0,354 tw/m) ; le code met tw/4 = 0,25 tw :
  **hauteurs 18 % trop courtes**. Les largeurs des sprites suivent aussi tw/4 au lieu de
  0,354 tw : **sprites 29 % trop étroits**. Les objets sont donc dessinés *plus petits*
  que le vrai, pas plus grands.
- Décor : herbe dessinée 1,2 m de large et 0,6 m de haut (commentaire : « une trentaine de
  centimètres ») ; rocher 1,6 m ; buisson 2,2 m. Une touffe d'herbe deux à quatre fois
  trop grande sert d'étalon à l'œil.
- Décor tiré uniformément par tuile dans un biome : ni bosquets, ni clairières, ni
  lisières ; un biome s'étend tant que le worldgen ne change pas de biome.
- Le monde : relief le plus fin à ~290 m de longueur d'onde (10 octaves depuis 150 km) ;
  humidité interpolée sur une grille de 4 km ; température à 250 km. Pas de cours d'eau
  dans la simulation : des sources ponctuelles d'une tuile, ~500 m à 1,7 km d'écart
  (`chunk.rs`), **non dessinées** dans la vue isométrique.

### Prédictions (écrites avant le banc `echelle`)
- Plage de même biome le long d'un transect : médiane **> 2 km**, p90 > 10 km.
- Variation d'altitude : médiane < 0,5 m sur 100 m, < 5 m sur 1 km.
- Réfuterait « le monde est trop uniforme » : des plages de biome médianes de quelques
  centaines de mètres, ou un relief de plus de 10 m par km.

### Mesures (banc `echelle`, commit de base 55a51df, worldgen de `main` au 2026-11-19)
Régime : transects est-ouest de 20 km, entièrement sur terre, départ en forêt tempérée,
prairie, taïga ou steppe, autour de la latitude du peuple (y = 1 049 860 ± 50 km),
départs espacés de 150 km. Biome du worldgen (`WorldGen::biome`).

| seed | transects | plage de biome méd / p90 (m) | changements par km | Δalt 100 m méd | Δalt 1 km méd | source tous les |
|---|---|---|---|---|---|---|
| 42 | 13 | 20 000 / 20 000 | 0,02 | 0,45 m | 3,7 m | ~640 m |
| 7 | 71 | 15 800 / 20 000 | 0,04 | 1,3 m | 10,7 m | ~1 200 m |
| 1234 | 11 | 20 000 / 20 000 | 0,00 | 0,57 m | 5,2 m | ~600 m |
| 99 | 0 | — (aucun transect retenu) | | | | |

(« plage » plafonnée par la longueur du transect ; « source tous les » = maille moyenne
tirée de la densité du modèle, pas une distance mesurée.)

- **Biome : prédiction confirmée, et au-delà** : sur trois seeds, un transect de 20 km
  ne change presque jamais de biome (0 à 0,04 changement par km). La vue isométrique
  (200 à 400 m de large) montre donc toujours un seul biome, décoré uniformément.
- **Relief : prédiction réfutée en partie** : 0,45 à 1,3 m sur 100 m, 3,7 à 10,7 m sur
  1 km. C'est l'ordre de grandeur d'une plaine à basse terre réelle (< 5 à 20 m/km,
  Meybeck 2001, statistique max − min, voisine mais pas identique). Le relief n'est pas
  la cause principale ; il est seulement invisible sans ombrage fin.
- **Eau** : aucun cours d'eau ; des sources d'une tuile tous les 600 m à 1,2 km, non
  dessinées. Réel : 2 à 5 km de chenaux par km², donc un chenal tous les 200 à 500 m.
- Seed 99 : aucun transect retenu (pas de terre tempérée continue sur 20 km à cette
  latitude) ; trois seeds vont dans le même sens.

### Lecture
L'impression « monde surdimensionné » ne vient pas de la taille des arbres ni des humains
(proportions justes, plutôt trop petites) : elle vient de l'**absence de structure entre
2 m et ~10 km**. Un paysage réel, à 300 m de large, montre une lisière, une trouée, un
bosquet, un ruisseau ; ici, une pelouse uniforme où les seuls repères sont la tuile de
2 m (grille de couleur) et des touffes d'herbe dessinées 3 fois trop grandes. L'œil
prend la touffe pour l'étalon et tout le reste paraît géant.

Ce qui relève du client (variantes en captures) : herbe à taille réelle, sol sans grille,
arbres en bosquets et trouées (dessin, densité moyenne gardée), proportions de la
caméra, sources dessinées. Ce qui relève du monde (demande à la session sim, comme P6) :
une structure de végétation et d'eau à l'échelle de 100 m à 1 km (lisières, ruisseaux).

### Variantes (2026-11-19)
Module provisoire `ech.rs` : `?ech=<bits>` dans le navigateur, `CAIRN_ECH` pour
`iso_preview` ; captures `out/iso_42_16_x1_e<bits>.png` (point du peuple, seed 42,
forêt tempérée, tuile 16 px, 405 m de large). 1 herbe, rochers, buissons à taille réelle ;
2 proportions de la caméra à 30° ; 4 sol sans grille de 2 m ; 8 bosquets et trouées
(+4 % d'éléments de décor : densité moyenne gardée à peu près) ; 15 tout.
Lu sur les captures : la forêt d'origine est un tapis de houppiers identiques, sans
trouée ; avec 8, des trouées et des lisières apparaissent et la scène se lit à l'échelle
d'une forêt. Le groupe témoin (adulte, enfant, barre de 10 m) disparaît sous les
houppiers : à 16 px, un humain fait 7 px pour un arbre de 40 px, ce qui est juste.

### Décisions de l'utilisateur (2026-11-19)
- Taille jugée « bien, c'est mieux comme ça » : les quatre variantes sont intégrées, un
  commit chacune (herbe réelle 39023b7, proportions 354da8c, sol par taches 61ddf1c,
  bosquets 6b3ebd4) ; le module provisoire `ech.rs` est retiré.
- Demande à la session sim : **oui** → `PROTOCOLE.md` P7.
- Gêne restante : la vue isométrique ne commence qu'à 2 km de large et « ne montre pas
  assez au global » ; essayer l'isométrique jusqu'à 4 ou 8 km, et le décor sous 8 px de
  tuile → ISO-3 (paliers de zoom), à instruire.
