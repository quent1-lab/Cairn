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

## Décision de l'utilisateur (2026-11-20)
- **Rangée 4** : `DIMORPH` = 2, `HEAD` = 1,35 (`figures.rs`).

## SPR-1 — réalisé (2026-11-20)
- Test `homme_et_femme_se_distinguent_a_64_px` : chevelure de la femme ≥ celle de
  l'homme + 12 px, barbe ≥ 2 px de face. **Rouge avant** (accentuation 0, tête ×1 :
  femme 15 px, homme 8 px), vert après.
- Défaut d'ISO-2 révélé et corrigé (commit séparé du réglage) : la chevelure partait de
  la nuque **à +35° vers l'avant** (`limb` compte les angles depuis la verticale
  descendante, positifs vers l'avant) : elle tombait sur la poitrine et, plus longue,
  cachait le nourrisson. Elle part maintenant derrière la tête, dessinée avant le
  nourrisson. Planches `out/spr_planche.png` et `out/iso2_poses.png` refaites.
- Client WASM reconstruit ; servi sur 8090. Non vérifié dans le navigateur (le dessin est
  le même code que les planches).
- Note : `build.sh` vide `crates/client/dist/`, dont `maquettes/` (recopiée à la main
  depuis `out/`).
- Ce que j'ai pu manquer : à 32 px et moins, la différence ne tient plus qu'à la taille
  et à la masse des cheveux ; la tête grossie change aussi les enfants et les anciens
  (non jugés un à un) ; la barbe corrigée apparaît aussi chez les anciens ; poses autres
  que debout et marche (cueillette, sommeil, combat) non regardées avec la nouvelle tête.
