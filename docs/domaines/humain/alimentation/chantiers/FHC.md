# FHC — la famine d'hiver des clans trop gros

Ouvert le 2026-11-21 (décision de l'utilisateur), né de SOM-2 (`../../corps/chantiers/SOM.md`, « Série de fusion »,
« (A) Le bruit du modèle contre lui-même »).
**Constat mesuré** (scène froide, 1 an, `main` + IDH, `out/som2n/`) : froid 42 a des morts de faim dans 7 départs sur 8,
777 dans 7 sur 8, 314 dans 1 sur 8 ; à froid 42, les 15 morts d'une famine sont **toutes du seul clan** (53-57
membres au premier mort), adultes de 19 à 39 ans, en 17-20 jours de plein hiver (j220-261 du banc) ; la famine s'arrête
quand le clan revient à ~40. Les réserves passent de pleines à zéro en 20 à 60 jours : c'est la famine du clan entier.
**Porte A ou B, à trancher par la lecture** : les mécanismes qui devraient l'éviter existent — **lever le camp** quand le
pays rend moins que l'habitude (MAR-6b, `camp.rs`, valeur marginale de Charnov) et **la fission** d'un clan trop nombreux
(`social.rs`, cohésion et rivalité) ; le réel (chasseurs-cueilleurs des hautes latitudes) se disperse en hiver en petits
groupes. Avant tout chantier de code : savoir lequel ne joue pas, et pourquoi.

## Étape 1 — mesure, sans code de simulation (prédictions écrites avant)
Instrument (`froid.rs`, observation seule) : par clan et par jour, membres, position du camp, kcal de cueillette et de
chasse de ses membres, heures de cueillette, stock. Banc : froid 42 et 777 aux 8 départs, froid 7 et 1337 (sans faim)
à j135, `main` actuel.
**Prédictions** : dans les runs avec famine, (a) un clan de plus de 45 membres l'hiver ; (b) son camp **ne bouge pas**
(moins de 2 km) dans les 30 jours avant le premier mort ; (c) les kcal de cueillette par heure de ses membres
**baissent de plus de moitié** sur ces 30 jours. Dans les runs sans famine : clans plus petits, ou camp déplacé.
**Ce qui réfuterait** : un camp qui bouge et une cueillette qui ne baisse pas avant la famine (la cause serait ailleurs :
dépense, chasse, stock).
