# NIC — les niches par taille : un fourrage vivant et un fourrage mort

Type : **B, mécanisme absent** (règle 11). Ouvert le 2026-11-25 (CADRAGE §32.1 et §32.3). Né d'AGR (run longue au bord,
vague des gazelles : `AGR.md`, sections du 2026-11-25).

## Référence
- **Le défaut** : dans une maille, toutes les espèces prennent la même part d'un même stock (`field.rs`, `replay` : une
  part `share` commune, pondérée par l'habitat ; vivant : `Rangeland::graze`). Recouvrement de régime de 1 entre toutes
  les espèces, au-dessus de toute valeur mesurée (Pianka 0,42-0,98). Conséquence mesurée : sans prédateurs ni échanges,
  les gazelles s'emballent, s'effondrent et quittent 85-98 % de leurs mailles en 30-45 ans.
- **La réalité** (`../SOURCES.md`, « Niches selon la taille ») : ingestion ∝ M^0,763 ; à régime égal la digestibilité ne
  dépend presque pas de la taille (M^−0,025) ; dans la nature, les petits choisissent un régime plus riche (exemple de
  Clauss : M^−0,17 à M^−0,28) ; une prairie n'a plus rien de vivant en hiver (Hays : 0 g/m² vivant, 197-228 g/m² de mort).
- **Le mécanisme décidé** (CADRAGE §32.3) : le fourrage d'une maille en deux compartiments, **vivant** (vert, riche,
  pousse à la saison) et **mort** (pauvre, reste l'hiver, se dégrade) ; chaque espèce a une qualité minimale selon sa
  taille ; la gazelle ne mange que le vivant, l'aurochs les deux.

## La porte B
1. Réel et sourcé : oui (ci-dessus). 2. Entrées en fourchette : les vitesses **vivant → mort** et **disparition du mort**
ne sont pas mesurées ; tirées en fourchette de Hays (mi-janvier 228 g/m² de mort ancien pour 363 g/m²/an produits ;
mi-novembre 197 de mort de l'année, 0 vivant) et de la persistance du modèle (`FORAGE_PERSISTENCE_DAYS` = 300) ; le banc
tourne **aux deux bouts**. 3. Contre le statu quo : le fourrage commun (recouvrement 1) est hors de la fourchette
mesurée. 4. Validation en ordre de grandeur : coexistence durable des gazelles avec les grands herbivores ;
recouvrements de régime entre 0,4 et 1.

## Ordre (à suivre dans une session neuve)
1. **Lire** le fourrage dans le code : `fauna.rs` (`Rangeland`, `fresh_stock`, `grow_one_day`, `graze`,
   `FORAGE_PERSISTENCE_DAYS`, la satiété), `field.rs` (`replay`), ce qui lit le stock (pâturage, satiété, réserves).
   Écrire ici ce qui devra changer, et ce que la qualité minimale veut dire dans le modèle (une part du stock vivant
   accessible ? une satiété moindre sur le mort ?).
2. **Fourchettes** des deux vitesses et des qualités minimales par espèce, écrites ici avant tout code.
3. **Prédictions chiffrées** (gazelles en 50 ans dans le champ seul, aurochs, recouvrement), seuil de décision, puis
   pré-mortem (`contradicteur`).
4. Test rouge, code, T0 (le monde change : témoin refigé), banc `extinctions_champ` aux deux bouts, 4 seeds.
5. Puis le **rodage** avant le jour 0 (CADRAGE §32.2 ; c'est DEP-a du registre, critère déjà écrit : N et 2N années de
   rodage donnent le même minimum et la même médiane sur 4 seeds).
