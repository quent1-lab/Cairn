# Sources — Flore — végétation et ce qui se mange

Chiffres réels, pour **juger** le modèle, jamais pour régler une constante (règle 10).
Une ligne par chiffre : valeur et unité · population, âge, contexte · lien · date · trouvé
par (moi, sous-agent `sourceur`) · lu en entier ou de seconde main.

## La saison de pousse (POU-1, 2026-11-16)

Trouvé par le sous-agent `sourceur`, tel que consigné dans `chantiers/POU.md` ; les liens ne sont pas
reportés dans ce fichier du chantier (à compléter par le sourceur si besoin).

- Température de base de la pousse : **4 °C** (ray-grass) · Peacock 1975 · **seconde main** ; **4 °C**
  (`t_0`) · ModVege, Jouven et al. 2006 · documentation de deux implémentations, lue en entier.
- Élongation foliaire mesurée : **0 °C** de base, linéaire de 5 à 15 °C · Nagelmüller et al. 2016 · lu en
  entier.
- Forme de la réponse : nulle sous 4 °C, linéaire de 4 à 10 °C, plateau de 10 à 20 °C, décroissante
  jusqu'à 0 à 35-40 °C ; entrée = moyenne des 10 derniers jours · ModVege, documentation de deux
  implémentations · lue en entier. Maximum vers 20 °C · Hunt & Halligan 1981 · seconde main.
- Courbes de pousse (kg MS/ha/j) : Angleterre (AHDB) janv. 0, févr. 5, mars 10, avr. 25, mai 45, juin 30,
  juil. 20 ; Irlande (PastureBase) pic de mai 75, décembre-janvier 3 à 8 · seconde main.
- La lumière limite la pousse d'hiver · Frontiers 2016 · qualitatif ; ModVege multiplie la température
  par le rayonnement reçu.
- Calcul propre (non sourcé, à lire comme tel) : insolation hors atmosphère, FAO-56 éq. 21
  (`climate::insolation`) ; températures mensuelles de l'Irlande approchées (`scripts/ano/lum.py`).

## La perte de l'herbe sur pied (HER, 2026-11-25)

Trouvé par le sous-agent `sourceur`, **tout de seconde main** (extraits de recherche) ; τ calculés et détail dans
`chantiers/HER.md`.

- Bouteloue + agropyre, « sandy plains » : −28 % du 6 juillet au 2 octobre 1960, −7 % du 2 octobre au 16 avril 1961 ;
  stipe ≈ −60 % l'automne, −12 % l'hiver ; « deep sand » −50 % de la fin de l'été à l'hiver · J. Range Manage.,
  https://journals.uair.arizona.edu/index.php/jrm/article/download/5887/5497 (texte bloqué, attribution non confirmée).
- Fétuque, Alberta : −24, −43, −56 % de l'automne au printemps (trois communautés) ; piémont, hiver : graminées −27 %,
  autres herbacées −58 % · Willms et al. 1996, cité par https://scholarworks.montana.edu/server/api/core/bitstreams/4f543f3b-c962-44d1-87a3-55ac2346214c/content.
- Fétuque élevée reportée : −25 à −30 % de matière sèche sur l'hiver · Mississippi State Extension P2461 ; ≈ −25 %
  (Oregon State Extension).
- Pâtures reportées, Wisconsin : ≈ −50 % d'octobre à mars · https://fyi.extension.wisc.edu/forage/stockpiling-pastures/
  (source primaire inconnue).
- Annuelles de Californie, saison sèche : −54,4 % (46,5-61,5) du pic à la fin de la saison sèche, 7,3-9,7 % par mois ·
  Larsen et al. 2021, Rangeland Ecol. Manage. 76(1), doi:10.1016/j.rama.2021.02.010.
- Non trouvé (liste à chercher : `A-CHERCHER.md`) : taux de chute du mort sur pied vers la litière ; persistance des rameaux d'hiver et du lichen ; série
  mensuelle de Hays (ORNL DAAC doi:10.3334/ORNLDAAC/208, compte Earthdata).

## Perte de l'herbe sur pied, texte d'origine (HER, 2026-11-27 ; fourni par l'utilisateur, `out/sources/faune_flore/Sims_Lovell_Hervey_1971_…pdf`)

- Prairie à herbes de sable (Nouveau-Mexique ou alentours), une seule année (1960-61), deux sites : *sandy plains* −28 % de juillet à octobre (≈ 37 g/m²) puis −7 % d'octobre à avril, soit −35 % ; *deep sand* −29 % (≈ 25 g/m²) puis −22 % (≈ 20 g/m²), soit −50 % ; disparition depuis le pic ≈ 0,14 g/m²/jour ; production apparente nette 144 g/m² (*sandy plains*) et 90 g/m² (*deep sand*) ; ne compte pas la persistance d'une année sur l'autre · Sims, Lovell et Hervey 1971, J. Range Manage. 24(1):55-59, doi:10.2307/3896067 (valeurs du classeur de l'utilisateur ; c'est la source d'origine des 300 j de la persistance d'avant HER)
