# Monde — terrain, climat, lumière, météo, eau

Ce que le code fait aujourd'hui dans ce domaine, la référence (BRIEF ou réalité) et les
décisions de l'utilisateur. Lu dans le code, tenu à jour à chaque jalon.

## Modules
- worldgen
- climate (lumière de MAR-1 ; `insolation`, `growth_response`, `growth_weight` de POU-1 ; `anomaly_sigma`, `anomaly`, `ANOMALY_SCALE` d'ANO)
- anomaly (champ d'anomalie de température du jour, ANO ; garé, × 0 sur `main`)
- weather
- hydrologie

## Référence
- BRIEF : (citer la section)
- Réalité : voir `SOURCES.md`

## Décisions de l'utilisateur
(datées, les plus récentes en bas)
- 2026-11-16 (ANO) : **température seule** (la pluie attend PLU, qui doit d'abord lui donner une saison) ; **échelle régionale** (champ lent dans l'espace, fonction pure de seed, position et temps) ; **les extrêmes (hivers volcaniques, sécheresses pluriannuelles) plus tard**, dans un chantier à part. Détail : `chantiers/ANO.md` §4.
- 2026-11-16 (ANO) : **jour et mois** (les deux composantes du bruit rouge) ; **amplitude proportionnelle** à la demi-amplitude saisonnière locale, nulle à l'équateur du modèle (écart assumé, les tropiques attendent PLU). `chantiers/ANO.md` §7.
- 2026-11-16 (ANO) : la **mise bas** (reverdissement qui déclenche les naissances) lit le **printemps moyen**, équivalent de la photopériode réglée sur le printemps moyen du lieu ; le fourrage suit le vrai temps. `chantiers/ANO.md` §10. La date de mise bas devient un chantier à part (MBA, domaine faune).
- 2026-11-16 (ANO, POU-1) : la pousse passe de la porte binaire aux **degrés-jours puis à lumière × chaleur** ; **seuil gardé à 5 °C**. Détail : `../flore/chantiers/POU.md`.
- 2026-11-16 (ANO) : **ANO garée** (`ANOMALY_SCALE` = 0 sur `main`) et **FRD d'abord** : le froid humain se lit avant que l'anomalie se rallume. `chantiers/ANO.md` §16.
