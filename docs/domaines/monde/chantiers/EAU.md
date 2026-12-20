# EAU — une seule échelle de temps pour l'eau du globe

Ouvert le 2026-12-20 au point de cap de NEI (décision de l'utilisateur, « Suspendre NEI, l'eau d'abord », la
recommandation ; `NEI.md`, « Point de cap »). Type B (règle 11) : la durée de l'eau dans l'air du globe est fausse par
construction et se contredit.

## Cap

Bloc lu par le garde-fou (`.claude/garde/garde.py`). Seul l'utilisateur accorde une dérogation.
- **Statut** : ouvert
- **Sert** : J2 (le globe), J2-c (le climat vrai) ; la pluie en mm que demandent la neige (NEI), l'eau des sols et les
  rivières.
- **Ouvert le** : 2026-12-20
- **Échéance** : 2026-12-27
- **Critère de fin** : (1) la vitesse du transport de la vapeur |Q| / W sur la Terre, transport par les perturbations
  compris, et la longueur de recyclage qui s'en déduit, mesurées ou sourcées ; (2) la durée du pas et la pluie de base
  du globe tirées de ces mesures (une seule échelle de temps pour le mélange et la pluie), la part de désert et la
  pluie en mm des terres jugées sur 4 seeds contre la Terre (GPCP, bandes), seuils écrits avant ; (3) le réglage
  gardé, plan au bit près, ou le mécanisme manquant nommé et une question « point de cap ».
- **Chaîne** : J2 → J2-c → EAU
- **Profondeur** : 1
- **Profondeur autorisée** : 1
- **Dernier point de cap** : OUVERTURE (2026-12-20, ouverture)
- **Dérogations** : —

## Ce qui est su (NEI-a, 2026-12-20, `b8280c37` ; détail dans `NEI.md`)

- Portée en mm (P = W_mer × `base_rainout` × p / Δt), la pluie des terres du globe vaut **4,7 fois** celle de la Terre
  (2,8 à 10,1 selon la bande ; 20-30° la plus forte) : le globe vide l'eau de l'air des terres en **1,3 jour**, la
  Terre en 6 à 18 jours (W / P) ; le même modèle garde **τ = 8,9 jours** pour le mélange (Δt = τ / 100 = 2,1 h, choix de
  Claude de HUM-2a, non sourcé). Seul le rapport u / λρ est contraint par W / P (identité, contre-lecture de NEI).
- Sur la Terre (NCEP R1, écoulement moyen de chaque mois seul) : |Q| / W ≈ 2,7 m/s sur les terres, 5,0 sur la sphère ;
  λρ = W u / E ≈ 2 800 km sur les terres ; tous deux sans doute trop bas (perturbations absentes, niveaux sous le sol,
  déserts écartés par E > 0,2).
- Les déserts de SEC (λρ = 1 600 km, décision de l'utilisateur) tiennent peut-être à ce désaccord : un mélange par pas
  plus fort (u plus lent, Δt plus long) les effaçait dans la première version de SEC.

## Premières étapes (proposées par la contre-lecture de NEI)

1. Les deux compteurs dans `globe_pluie_mm` : h × W_mer contre W des terres de la Terre, et P contre GPCP, par bande ;
   p / h (la part orographique) ; le vent des terres du modèle (son |v| médian contre la sphère).
2. Le transport complet : q, u, v de R1 à 4 relevés par jour sur un an (quelques Go ; ou le u de van der Ent et
   Savenije 2011 sourcé), W intégré depuis la pression de surface et comparé à `pr_wtr`.
3. Prédictions écrites, puis la part de désert et la pluie en mm sur 4 seeds pour (N = 100, 1 600 km), (N tiré de u,
   1 600 km), (N tiré de u, λρ tiré de la Terre) : un changement par commit.
