# Coexistence des prédateurs (suspendu sans code le 2026-12-11, à reprendre avec J2)

**Décision de l'utilisateur (2026-12-11, `docs/CADRAGE.md` §55)** : la forme cible est un mélange de (d) et (e), des
espèces nommées et réelles, chacune décrite par une ligne de traits sourcés (masse, ration, portée, proies). Pas la
priorité : suspendu jusqu'à J2, où le globe porte tous les biomes. Premier pas à la reprise : la mesure (a).

Sorti de LOU (`docs/CADRAGE.md` §54.2). Sur l'île de 60 ans (voie B, `e552633`, 4 seeds), les lions remplacent les
loups sur les 4 seeds (93-99 % des prédateurs à l'an 60). Question de vision posée à l'utilisateur le 2026-12-11 : la
place du lion en pays tempéré ; il ne tranche pas seul et ajoute que deux prédateurs (loup, lion des cavernes) lui
semblent pauvres pour tous les biomes.

## Débat (2026-12-11, contre-lecture avant la question de vision)

Contradicteur, sur `LOU.md`, `CADRAGE.md` §41-§54, `fauna.rs`. Vérifié dans le code par moi pour le point 1.

1. **Le lion est un loup sous un autre nom.** `attack_success(pack, prey)` ne dépend que de la taille du groupe et de
   la proie ; ration, estomac, portée, mortalité passent par les constantes `WOLF_*` ; la lutte compte une tête de lion
   pour une tête de loup (`STRIFE_ODDS_PER_WOLF`), sans regarder l'espèce. Différences : le lion disperse en groupe
   (§49.1), il est posé à 40 % en prairie, steppe, savane, désert chaud (`predator_for_biome`), il blesse plus un
   humain (`danger`, `combat.rs`). « Le loup ne retient que le cerf » (LOU, §54) ne peut donc pas venir d'un régime
   propre : ce que mange chacun vient du lieu et de la taille du groupe.
   → **Retenu.** Autres explications à départager : coalitions de lions contre loups solitaires dans la lutte (×2,4 par
   tête d'écart), groupes plus gros qui prennent mieux l'aurochs, lieu de pose.
2. **Le remplacement n'est pas nouveau.** LOU (runs (c), `96c0fa3`, « R2 sans objet ») : dans la boîte fine, les lions
   éliminent déjà les loups sur 3 seeds sur 4, attribué à la lutte entre espèces non sourcée. La phrase de LOU « le
   modèle fin n'a jamais tourné avec les deux espèces sur le même domaine » est fausse.
   → **Retenu** : correction notée dans `LOU.md` et §54.
3. **Le gibier de l'île est cassé indépendamment des prédateurs** (seed 7 : plus de cerfs dès l'an 1, gazelles
   293 000 → 26). Le déclin des loups peut venir de la chute des cerfs autant que des lions.
   → **Retenu** : un bras de l'île sans lions sépare les deux ; la mortalité de fond du renne et de la gazelle est à
   regarder avant de juger la guilde.
4. **Le réel (de mémoire du contradicteur, à sourcer)** : le lion des cavernes vivait de l'Ibérie à la Béringie dans
   la steppe à mammouths, avec le loup, l'hyène des cavernes, les ours, la panthère, le lynx, le dhole, le glouton ;
   régimes séparés par les isotopes (renne pour certains lions, cheval pour l'hyène ; le cheval manque à Cairn).
   Ailleurs : savane (lion, hyène, léopard, guépard, lycaon), Asie tropicale (tigre, léopard, dhole), Amérique
   (lion américain, loup sinistre, smilodon), Australie (thylacoléo, thylacine). Le BRIEF §3.3 demande des espèces
   générées à partir de traits fonctionnels, plusieurs par biome.
   → **Retenu** comme piste ; rien n'entre sans source (`sourceur`).
5. **Retirer le lion des pays tempérés** serait une porte tout ou rien sans impossibilité physique (règle 10), et le
   réel l'y place. → **Écarté** comme option.

**Options remontées à l'utilisateur** : (a) mesurer d'abord sur l'île (prises par prédateur et par proie, morts de
loups par cause, un bras sans lions ; environ deux nuits de Pi) ; (b) donner au lion ses propres valeurs sourcées
(chantier de type B, une valeur à la fois) ; (d) ajouter des espèces nommées ; (e) des prédateurs générés par traits
(masse → ration, portée, taille des proies), forme du BRIEF, le plus gros chantier.
**Recommandation** : (a), puis (b) ; pas d'élargissement tant que deux prédateurs ne diffèrent pas par leurs traits ;
la forme de l'élargissement, (d) ou (e), est la question de vision.

**Le chantier sert-il encore son but ?** Recadré : non plus « la coexistence loup-lion » mais « des prédateurs qui
diffèrent par ce qu'ils sont ».

Axes notés : un test qui casse aujourd'hui (un lion et un loup de même groupe, même proie : réussites et besoins
différents) ; relever d'office prises et morts par espèce de prédateur dans tout banc à plusieurs espèces.
