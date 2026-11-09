# PRE — ce que prennent les prédateurs

Ouvert le 2026-11-09 (décision de l'utilisateur, après la suspension de LCH) : PRE-1, le loup choisit
ses proies (âge, condition) ; PRE-2, les prédateurs des faons (plus tard). Vient de la lecture
« Ce qui borne le gibier », point 6 (`CHA-5.md`), et de la mesure de LCH : avec 0,14-0,17 loup /km²,
le gibier n'est toujours pas borné en 10 ans.

## Lecture (2026-11-09, `main`, code identique à `ef904f0`)

Référence : la prédation réelle (sources demandées au `sourceur`, en cours).

Lu dans `crates/sim/src/fauna.rs` : la chasse de la meute (`update_packs`, ~l. 2440-2500),
`attack_success`, `Kill`, `apply_kills`, `Herd`, `Species::vital`.

- Une rencontre donne **une attaque** ; elle réussit avec `attack_success(taille de la meute, espèce)`
  (MacNulty 2012 : wapiti ~2 % pour un loup seul, ~20 % dès 4 loups). **La réussite ne dépend ni de
  l'âge de la proie, ni de sa condition** (`Herd::condition`, réserves du troupeau, existe et n'est pas
  lue).
- Une réussite tue **une tête** ; `apply_kills` la retire **à proportion** des classes : jeunes,
  subadultes, gestantes et adultes perdent tous la même fraction. La viande vaut
  `edible_kcal() / 1 200` d'une tête **adulte**, même si la bête tuée est « en moyenne » un peu faon.
- Le troupeau n'a pas de vieux : mortalité de fond de 3 %/an à tout âge adulte (pas de sénescence,
  point 8 de la lecture de CHA-5 ; hors de PRE-1).
- La mortalité des jeunes hors faim est 0,10 par an (choix ; réel sans prédateurs à Rùm : 19-35 %
  de faons morts avant 1 an, surtout en fin d'hiver).

**Classement** : défaut de **modèle**. Ce qui manque est un mécanisme : l'attaque porte sur une bête,
et la bête qui se fait prendre est celle qui fuit le moins bien (le jeune, l'affaiblie). Rien n'est à
poser comme un taux de sélection : la sélection doit **naître** d'une réussite qui dépend de la proie
attaquée (règle 10), et le rapport de sélection réel **valide**.

## Ce que PRE-1 peut faire au gibier (à écrire en prédictions avec les sources)

Le sens n'est pas évident, et il faut le dire avant la mesure : prendre des faons au lieu d'adultes
retire des bêtes de moindre valeur reproductive, qui seraient en partie mortes de toute façon (une
prédation **compensatoire**), ce qui **affaiblit** l'effet des loups sur la croissance. Mais un faon
pèse moins : pour la même viande, une meute doit tuer plus de têtes, ce qui **renforce** la
prédation en nombre. Le bilan des deux se mesure, il ne se déduit pas. PRE-1 n'est pas fait pour
borner le gibier : il est fait pour que la prédation soit juste. Si le gibier reste non borné, ce
sera une connaissance (l'amont est alors l'hiver, NEI, et les prédateurs des faons, PRE-2).
