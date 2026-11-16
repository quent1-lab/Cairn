# ANO — le climat varie d'une année à l'autre

Ouvert le 2026-11-16, suite de l'ordre (`docs/CODE.md` §5.2, après REP). Type B (mécanisme
absent par construction, règle 11). Voisins : faune (HIV, NEI, CHA-5), flore (POU), monde (PLU).

## 1. Lecture (code au commit 7ae9049)

- **Température** (`sim/src/climate.rs`) : `daily_mean = tile.temperature + seasonal_offset`, où
  `seasonal_offset = -ℓ · 18 °C · cos(2π · phase)`. Fonction **périodique d'un an exactement** :
  l'année N et l'année N+1 sont identiques au bit près, partout. Aucune anomalie, ni d'année, ni
  de saison, ni de jour (hors cycle diurne).
- **Précipitations** : l'humidité de tuile est une moyenne annuelle figée (worldgen) ; la seule
  variation est `weather.rs` (cellules de 1,5 km, 5 jours, 6 %/jour, **nées près des humains
  seulement**), effet ±40 % sur la capacité végétale (`ecology.rs:129`) et ±70 sur l'humidité
  perçue (feu). Aucune corrélation dans le temps ; pas de pays sans humains qui sèche.
- **Qui lit la température du jour** :
  - `Climate::grows` (porte à 5 °C) → repousse végétale (`ecology.rs:258`, `:375`) et drapeau
    « hiver » de la faune (`fauna.rs:2054`) ;
  - `daily_mean` → sens de la migration (`fauna.rs:1793`) ;
  - `instant` → physiologie humaine (froid ressenti, `sim.rs:1428`).
  La température n'a d'effet sur la pousse que par la porte des 5 °C : une anomalie déplace le
  début et la fin de la saison de pousse, rien d'autre.

## 2. Référence

BRIEF §2.5 : « Événements stochastiques **corrélés dans le temps** (chaînes de Markov ou bruit
rouge), pas des tirages indépendants : sécheresses pluriannuelles, hivers volcaniques, crues,
années fastes. La pression climatique est le principal moteur exogène d'innovation. »
Réel : les températures saisonnières et annuelles varient d'une année à l'autre (écart-type et
autocorrélation à sourcer, par latitude et par saison), avec une échelle spatiale régionale.

## 3. Porte (type B)

1. Phénomène réel et sourcé, absence lue dans le code : **oui** (§1, périodique au bit près).
2. Entrées sourcées en fourchette : **à faire** (sourceur) — écart-type des anomalies
   saisonnières et annuelles par latitude, autocorrélation d'une année à l'autre, échelle
   spatiale de corrélation, idem pour les précipitations si elles entrent.
3. Contre le statu quo : le modèle en place a σ = 0 ; toute valeur sourcée non nulle en est plus
   proche. Tient dès que (2) est sourcé.
4. Terrain qui valide en ordre de grandeur : la variabilité de la mortalité d'hiver du cerf
   d'une année à l'autre (Okarma, déjà cité dans NEI), la variabilité de la faim des adultes
   d'une année à l'autre dans le témoin (REP : 0,5 à 32 % dans un même run, sans climat variable).

**Questions de périmètre posées à l'utilisateur** (2026-11-16) : voir §4.

## 4. Décisions de l'utilisateur

- 2026-11-16 : **température seule** (la pluie attend PLU, qui doit d'abord lui donner une
  saison) ; **échelle régionale** (champ lent dans l'espace, fonction pure de seed, position et
  temps : deux clans voisins vivent la même année, deux clans éloignés non) ; **les extrêmes
  (hivers volcaniques, sécheresses pluriannuelles) plus tard**, dans un chantier à part.

## 5. Sources (2026-11-16)

Le sourceur n'a trouvé que deux chiffres de seconde main (publications en 403). Les fourchettes
sont donc **calculées par moi** sur des séries publiques (HadCET, Berkeley Earth, 1901-2000,
détendancées ; `scripts/ano/`, chiffres dans `../SOURCES.md`). Ce qu'elles disent :

1. **La variabilité vit surtout au jour** : anomalie journalière σ ≈ 2,7 °C (Angleterre centrale),
   autocorrélation 0,80 à 1 j, 0,27 à 5 j, 0,13 à 10 j : une composante rapide (τ ≈ 3-4 j) qui
   porte ~93 % de la variance, plus une composante lente faible (0,03-0,05 jusqu'à 60 j).
2. **Elle grandit avec l'amplitude saisonnière** : σ de l'hiver / demi-amplitude locale = 0,20
   dans les cinq régions (6 à 13 °C de demi-amplitude) ; l'été vaut 0,07-0,13 ; l'hiver varie
   ×1,4 (au jour) à ×2,5 (à la saison) plus que l'été.
3. **Presque aucune mémoire d'une année à l'autre** : autocorrélation de la moyenne annuelle
   0,1-0,2 (erreur type 0,1), de l'été ≈ 0. Une année froide n'annonce pas la suivante.
4. **Échelle régionale** : corrélation 0,5 vers 1000-1400 km (mois), plus courte l'été (~1000 km),
   plus longue l'hiver (~1500-1900 km) ; cohérent avec Hansen & Lebedeff (0,5 à 1200 km).

Conséquence pour la vision : la variabilité **ordinaire** de la température ne fait pas de
« sécheresses pluriannuelles » ni de suites d'années fastes (BRIEF §2.5). Ce qui varie d'une
année à l'autre, c'est l'**accumulation** des écarts du jour et du mois sur une saison (une date
de dégel, un hiver dur). La mémoire pluriannuelle viendra de la pluie (PLU) et des extrêmes
(chantier à part).

## 6. Porte : passée (2026-11-16)

Type B : (1) absence lue dans le code ; (2) entrées en fourchette, calculées sur séries réelles ;
(3) statu quo σ = 0, hors de toute fourchette ; (4) terrain de validation : variabilité de la
mortalité d'hiver du cerf (Okarma), dates de dégel.

## 7. Mécanisme proposé (choix soumis à l'utilisateur)

`anomaly(x, y, t)` ajoutée à `daily_mean` (donc à `instant`, `grows`, la migration) :
- **fonction pure** de (seed, position, jour), comme la saison : pas d'état, déterministe, lisible
  partout sans avoir simulé le passé ;
- **espace** : bruit lisse à nœuds de ~1200 km (interpolé) ;
- **temps** : deux composantes de bruit rouge, rapide (τ ≈ 3-4 j) et lente (τ ≈ 1-2 mois) ;
- **amplitude** : σ proportionnel à la demi-amplitude saisonnière locale (ℓ · 18 °C), plus fort
  l'hiver que l'été ; nulle à l'équateur du modèle (le réel y a ~0,5 °C : écart assumé tant que
  les tropiques n'ont pas de saison des pluies, PLU).
Les fourchettes sourcées tournent **aux deux bouts** (règle 11-B2).

- 2026-11-16 (§7) : **jour et mois** (les deux composantes, le réel entier) ; **amplitude
  proportionnelle** à la demi-amplitude saisonnière locale, nulle à l'équateur du modèle (écart
  assumé, les tropiques attendent PLU).
