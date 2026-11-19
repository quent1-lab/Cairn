# Résultats — Interface

## ISO-0 — relief et coût de cuisson (2026-11-19, avant intégration au navigateur)

Mesuré par `examples/relief` et `examples/iso_preview` (natif, release, cette machine
2 vCPU partagée, sous `nice`), seed 42, scène tempérée, base `b0f4637` + `iso.rs`.

**Relief du worldgen à l'échelle de la vue isométrique** (altitude = élévation × 4 000 m) :
| Lieu | Altitude | Amplitude sur 360 m | Amplitude sur 2 km |
|---|---|---|---|
| là où vit le peuple (749 860, 1 049 860) | 6 m | 2,6 m | 7,6 m |
| rive du lac (757 800, 1 047 400) | 0 m | 0,8 m | 3,2 m |
| le plus vallonné à moins de 40 km (748 860, 1 059 860) | 135 m | 6,8 m | 49 m |
| idem, autre départ (743 800, 1 058 400) | 159 m | 8,9 m | 47 m |

Rendu : relief invisible à ×1, à peine une ombre à ×4 et ×10 (aperçus `out/iso_42_8_x*.png`).
Le terrain où vivent les humains est une plaine ; le worldgen n'a pas de relief à
l'échelle de la centaine de mètres. Une seule seed : à vérifier sur d'autres.

**Coût de cuisson d'un bloc** (natif ; le WASM sera plus lent, non mesuré) :
| Tuile | Bloc | ms par bloc | Blocs pour un écran 1440×900 (marge comprise) | Mémoire |
|---|---|---|---|---|
| 8 px | 32 tuiles | 4,2-4,7 | 158-253 | 22-34 Mo |
| 16 px | 16 tuiles | 2,0-2,7 | 253 | 34-35 Mo |
| 32 px | 16 tuiles | 3,6-3,8 | 105 | 56-57 Mo |
Un premier écran coûte donc de 0,4 à 1 s de cuisson en natif : il faudra cuire
progressivement (quelques blocs par image) et resserrer la marge.
