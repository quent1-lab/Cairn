# RFH — la réponse fonctionnelle de l'herbivore

Ouvert à l'étude le 2026-11-10 (ordre validé le 2026-11-09, révisé le 2026-11-10). Porte de la règle 11
**non passée** à ce stade. Point de départ : HIV, « Condition par troupeau — mesuré » : 13-19 % des cerfs
restent dans leur habitat, sur des mailles partagées où ils ne trouvent que 60-70 % de leur ration, toute
l'année.

## Lecture du code (2026-11-10, `dd486cb`)

**La prise.** `Rangeland::graze` (`fauna.rs` l. 391) : par maille de 2 km et par tick, `eaten =
min(demande, stock)`, et chaque troupeau de la maille reçoit la part `eaten / want`. Quand la demande
dépasse la pousse, le stock tombe à zéro à chaque tick et la part vaut pousse ÷ demande : c'est le
« 60-70 % toute l'année ». La prise elle-même n'est pas en cause (B3, `CHA-5.md` : à b = 2-3 g/m², le
type II du cerf est proche de cette marche).

**Le mouvement du troupeau sauvage** (`fauna.rs` l. 1754-1840) :
- le centre du domaine vital, `Herd.home`, est posé **au premier tour** (naissance, scission, placement)
  et **ne bouge plus** (seul le renne qui migre le déplace) ;
- dans le domaine (rayon 0,98 km pour 3 km²), le troupeau erre vers une des neuf sondes tirée **au
  hasard** (décision de l'utilisateur, CHA-5 coût, 2026-11-08) ; hors du domaine, il y revient ;
- la part de maille (`zone_share`) n'entre que dans la satiété : **rien de ce que mange le troupeau ne
  touche son mouvement ni son domaine**. Le commentaire « un creux de pâture pousse le troupeau vers le
  voisin le plus vert » (l. 1755) ne vaut plus que pour le cheptel ancré ;
- une scission pose la fille à ~200 m (`GROUP_CONTACT_TILES`), qui prend là son domaine.

**Donc, par construction** : un troupeau né sur une maille surchargée y reste à vie, et sa descendance
aussi, à 200 m près par génération. La seule sortie est la mort. Les voisines plus vertes ne sont jamais
perçues.

**Écart à quelle référence.** La réalité : à préciser par `sourceur` (2026-11-10, en cours). Deux lectures
possibles, que le code ne tranche pas :
1. les biches réelles **élargissent ou déplacent** leur domaine quand le fourrage manque (domaine vital
   inversement lié au fourrage chez plusieurs cervidés) : le modèle manquerait un mécanisme (type B) ;
2. les biches réelles **restent** (philopatrie de Rùm), et la dépendance à la densité passe par la
   fécondité et la survie des faons : le modèle serait juste sur ce point, et le « 60-70 % » serait réel.

Classement : **modèle** (amont du bilan d'HIV). Le choix entre 1 et 2 est une question de vision pour
l'utilisateur, après les sources.

## Ce que disent les sources (2026-11-10, `sourceur`, `../SOURCES.md` « Domaine vital et densité »)

Les sources penchent vers la **lecture 2** (les biches restent) :
- à forte densité, le domaine des femelles est **plus petit**, pas plus grand (cerf de Virginie : ~1 km² à
  12-20 /km² contre ~3,9 km² à 1-3 /km²) ; la seule pente sur la nourriture (chevreuil) est faible, et les
  femelles « ne compensent pas entièrement » ;
- à Rùm, quand la densité a doublé, les biches sont restées : leur dispersion est un **élargissement
  graduel** du domaine, pas un départ ; la densité a agi par la fécondité, l'âge de première
  reproduction et la survie d'hiver des faons, avec un effet de la **densité locale** ;
- ce qui part, ce sont les **mâles** (dispersion plus forte à forte densité de biches) ; le modèle ne
  distingue pas les sexes dans un troupeau.

Rien de chiffré sur un déplacement du domaine d'une année à l'autre, ni sur la part des biches qui
dispersent. **Porte de la règle 11, type B, condition 1** : le phénomène « la biche quitte une maille
surchargée » n'est pas sourcé ; ce qui l'est (élargissement graduel, départ des mâles) est qualitatif.
Le comportement du modèle (rester, maigrir, moins mettre bas) est **conforme à Rùm en qualité**.

**Question pour l'utilisateur** (2026-11-10) : clore RFH sans code (la prise n'est pas en cause, le
maintien sur la maille est réel ; le « 60-70 % » est la dépendance à la densité locale que Rùm décrit), ou
ouvrir la dispersion des jeunes mâles comme chantier à part (non sourcé en chiffres).

## Clôture (2026-11-10) — clos sans code

**Décision de l'utilisateur** : RFH clos sans code. La façon dont les cerfs prennent le fourrage
(`min(demande, stock)` par maille) n'est pas en cause (B3), et le maintien des troupeaux sur leur domaine
est conforme à Rùm en qualité : ils restent, maigrissent et mettent moins bas. Le « 60-70 % toute
l'année » des troupeaux sur mailles partagées est la dépendance à la densité locale, pas un défaut.
Aucun banc lancé, aucun code touché.

**Ce que j'ai pu manquer.**
- Le modèle n'a ni dispersion des jeunes mâles, ni élargissement graduel du domaine : ce sont les deux
  phénomènes réels que la clôture laisse de côté, faute de chiffres. À rouvrir si les runs de 50 ans
  montrent des carrés surpeuplés à côté de carrés vides dans le même habitat.
- La fille d'une scission s'installe à 200 m de sa mère : sur 50 ans, c'est le seul moyen pour le gibier
  de recoloniser une zone vidée (par les loups, la chasse, un hiver). Personne n'a mesuré à quelle
  vitesse cela se fait.
- Le domaine du cerf de Virginie rétrécit quand la densité monte (×0,26). Le modèle garde 3 km² à toute
  densité : un rayon fixe, qui n'est pas vérifié aux deux bouts.
- Le commentaire de `fauna.rs` (l. 1755, « un creux de pâture pousse le troupeau vers le voisin le plus
  vert ») est périmé pour le gibier sauvage depuis CHA-5 : à corriger au prochain passage dans ce module.
