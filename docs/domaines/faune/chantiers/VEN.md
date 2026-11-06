# VEN — qui sent l'autre d'abord : le vent

Ouvert le 2026-11-06 depuis CAP 3.3, correction (2) (`CAP.md`). Conception validée par
l'utilisateur le 2026-11-06 (`../CONTEXTE.md`), humains compris ; GRP-1c d'abord.

## Lecture (référence : le réel, `../SOURCES.md` « Loup et proie : qui voit l'autre d'abord »)

- Le code : un troupeau repère **toute** menace (meute ou humain) dans un disque fixe
  (`Species::flee_radius` : cerf 0,7 km, renne 0,6, aurochs 0,4, gazelle 1,0), de jour comme de
  nuit, sous tout vent (`fauna.rs:1410`). Une meute ne prend pour proie que ce qui est dans son
  disque d'odorat, 0,4 km (`PACK_SMELL_TILES`, `fauna.rs:2161`).
- Conséquence : 0,7 > 0,4, **la proie voit toujours la première**. Une meute n'acquiert une proie
  fraîche que par accident (troupeau qui arrive sur elle) ; d'où ~7 rencontres par meute et par
  an au lieu d'une douzaine par prise (CAP.md, correction (1)).
- Le réel : l'odorat porte **dans le sens du vent**. Un loup sent un orignal à ~275 m à bon vent
  (Mech 1966) ; la proie qui a le prédateur sous le vent ne le sent pas, et ne le voit qu'à portée
  de vue. Qui détecte l'autre d'abord dépend donc du vent du jour et de l'angle d'approche — c'est
  un tirage de la nature, pas un réglage.
- Le monde n'a qu'un **vent dominant** de worldgen (`wind.rs`, fonction de la latitude seule,
  sans variation dans le temps). Pas de vent du jour.

Classement : **modèle** (perception parfaite et isotrope), en amont de toute la chasse.

## Conception proposée

### VEN-1 — le vent du jour (observation seule, rien ne s'en sert encore)
- `sim::weather::wind(seed, jour, position) -> (direction, force)`, fonction pure de la seed :
  la direction dominante de worldgen, plus un **écart persistant** tiré jour après jour (marche
  aléatoire amortie, d'une persistance de quelques jours, comme les situations météo), plus des
  **jours calmes**. Uniforme dans l'espace à cette échelle (une scène fait ≤ 40 km).
- Chiffres à sourcer avant d'écrire (`sourceur`) : part du temps où le vent souffle du secteur
  dominant aux latitudes moyennes, persistance d'une direction (jours), fréquence des calmes.
- Test : la distribution des directions sur 10 ans suit le dominant ; déterminisme bit à bit.
- Visible : une colonne « vent » dans `cap_nature` et `longue` ; une flèche dans le client
  plus tard.

### VEN-2 — la détection selon le vent (le changement mesuré)
- Chaque espèce garde **deux portées** : l'odorat, sous le vent de la cible (le cerf : sa
  portée actuelle, 0,7 km ; le loup : 0,27-0,4 km), et la **vue/ouïe**, dans toutes les
  directions (à sourcer : cerf et loup en forêt ; ~200 m en forêt d'après GRP).
- Portée effective vers une cible : la vue, ou l'odorat si la cible est au vent (dans un cône
  autour de la direction d'où vient le vent), la plus grande des deux. Un jour calme : la vue
  seule. **La forme du cône (demi-angle) est un choix non sourcé** : à dire comme tel.
- S'applique **à toutes les menaces**, meutes et humains (la nature reste la nature : une biche
  ne sent pas mieux un loup qu'un homme sous le même vent). Les humains ne choisissent pas encore
  leur angle d'approche : ils subissent le vent au hasard ; approcher sous le vent est une
  technique qui devra s'apprendre (plus tard, par la culture, jamais posée).
- La meute non plus ne choisit pas son approche dans VEN-2 (le loup réel chasse souvent vent de
  face : ce serait VEN-3, un comportement, mesuré à part).

### Prédictions (à écrire en détail avant le code, même régime que GRP-1b)
- Acquisitions **fraîches** des meutes ×2 au moins ; issue des rencontres dans 8-33 % (réel) ;
  loups vivants à l'an 1 sur plus de seeds qu'après GRP-1b (1/4).
- Prises humaines en hausse (les humains sont détectés à 0,7 km seulement s'ils sont au vent) :
  voisin à surveiller, `longue` 42 tempéré.
- Réfuterait : acquisitions fraîches inchangées (la portée de vue, pas le vent, domine) ;
  gibier effondré (prédation sans frein).

## Ce que j'ai pu manquer
- Nuit et jour : la vue la nuit est presque nulle, l'odorat non ; le modèle de VEN-2 n'en tient
  pas compte (piste VEN-4).
- La portée de vue dépend du biome (forêt contre steppe) ; une seule valeur par espèce la fige.
- Le défaut de dissolution de GRP-1b (bête seule effacée sous `HERD_MIN`, `GRP.md`) est en amont
  et biaise toute mesure d'effectifs : à corriger avant ou à part.

## VEN-1 — réalisé (observation seule)

Sources maigres (`../SOURCES.md` « Vent et portées ») : seuls les calmes sont sourcés (~6 %).
Choix non sourcés, dits comme tels dans le code (`weather.rs`) : persistance d'une direction
3 jours (processus AR(1), ρ = e^(−1/3)), écart-type de la direction 60° autour du dominant.
Le vent est une fonction pure de la seed et du jour (aucun état, rien à sauvegarder). Test
`le_vent_du_jour_suit_le_dominant_et_persiste` (10 ans : calmes, moyenne, autocorrélation,
écart-type). Rien ne s'en sert encore : les bancs doivent être identiques au bit près.

**Pourquoi les choix non sourcés pèsent peu** : la meute erre à cap aléatoire et les proies sont
partout autour d'elle ; l'angle d'approche relatif au vent est donc déjà uniforme, quel que soit
le vent. Persistance et dispersion ne comptent que pour ce qui est fixe dans le paysage (un camp,
un domaine vital) — à vérifier par une variante (vent constant) si VEN-2 bouge.

## VEN-2 — conception détaillée et prédictions (écrites avant le code)

- **Odorat** (portée de l'espèce, inchangée : cerf 0,7 km, renne 0,6, aurochs 0,4, gazelle 1,0 ;
  loup 0,4) : ne porte que si la cible est **au vent** de l'observateur, dans un cône de demi-angle
  45° autour de la direction d'où vient le vent. Un jour calme : pas d'odorat. **Demi-angle 45° :
  choix non sourcé** (non trouvé).
- **Vue et ouïe** : dans toutes les directions, bornées par le couvert du lieu de l'observateur.
  Forêts (tempérée, tropicale, taïga) : 200 m (`GROUP_CONTACT_TILES`, portée de perception en
  forêt, Pays et al.) ; milieu ouvert : pas de borne propre (la portée de l'espèce, comme
  aujourd'hui). Donc **en milieu ouvert rien ne change** ; le vent compte sous le couvert, comme
  le dit le réel (distance de fuite plus courte en végétation dense, Wildlife Biology 2004).
- Toutes les menaces (meutes et humains) passent par la même règle. Les humains ne perçoivent pas
  le gibier autrement qu'aujourd'hui.

Prédictions (Pi, grande scène boîte, forêt, j135, 1 an, 4 seeds ; témoin GRP-1c sur la Pi) :
- acquisitions **fraîches** (`acq_fresh`) ×2 au moins sur 4 seeds ; réfutée sous ×1,3 ;
- succès par attaque inchangé (8-33 %, il ne dépend pas de la détection) ;
- loups vivants à j180 sur plus de seeds que le témoin ; si non, la détection n'était pas le
  goulot (dire lequel) ;
- têtes du carré : pas d'effondrement (≥ 70 % du témoin) ;
- `longue` 42 tempéré 1 an : prises humaines (têtes chassées) en hausse, ×1,1 à ×2 ; réfutée si en
  baisse (les humains seraient vus plus tôt, ce qui contredirait la conception).

### VEN-2 — tests rouges et code (2026-11-06)

Tests rouges vus échouer sur leur seconde moitié (la menace / la proie **sous le vent** était
perçue) : `en_foret_un_troupeau_ne_sent_que_la_menace_au_vent` (menace à 500 m),
`en_foret_une_meute_ne_sent_que_la_proie_au_vent` (proie à 300 m). Code : `fauna::perceives`,
`sight_tiles`, `SCENT_CONE_COS` ; `weather::wind_toward` (l'écart du jour se tire une fois par
tour). Suite : 319 verts, rouges connus `les_curieux…` et `un_territoire…` (inchangés).
