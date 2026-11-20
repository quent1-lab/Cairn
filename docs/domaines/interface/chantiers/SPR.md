# SPR — homme et femme sur les sprites

## Revue d'entrée (2026-11-20)
- Constat (ISO-2, ISO.md) : homme et femme se distinguent mal. Lu dans la planche : à
  64 px de tuile (zoom maximal), un humain fait ~33 px et sa tête **3 px** ; la barbe,
  prévue, ne se dessinait jamais (taille arrondie à 4 cm : `g` = 0,999… < 1, corrigé).
- Contrainte : la simulation n'a **pas de vêtement** ; le dessin ne peut pas en
  inventer. Seul le corps porte la différence : taille (déjà), épaules et hanches,
  poitrine, cheveux, barbe.
- Planche `out/spr_planche.png` (`examples/sexes_planche.rs`), rangées à 64 puis 32 px :
  1. accentuation 0 (dessin d'ISO-2, barbe corrigée) ;
  2. accentuation 1 : épaules et hanches marquées, poitrine, cheveux de femme plus longs,
     plus de chevelure longue chez l'homme ;
  3. accentuation 2 : cheveux jusqu'au milieu du dos (le corps plafonne à 1 : au-delà,
     la figure devient un sac) ;
  4. accentuation 2 et **tête ×1,35** (style : la taille totale reste réelle).
- Lecture : seule la rangée 4 se lit sans chercher (tête détachée du buste, chevelure
  sombre de la femme, barbe de l'homme). À 32 px, rien ne se lit vraiment : il reste la
  taille et la masse des cheveux.
