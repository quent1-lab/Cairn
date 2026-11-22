# LOUPE — suivre un humain à 1:1

## Revue d'entrée (2026-11-20)
- Besoin : voir un humain agir de près, en isométrique, alors qu'un marcheur fait 4 km
  par tick et que l'observateur ne reçoit qu'un instantané tous les 4 ticks
  (`PUBLISH_HZ` 5 pour 20 ticks/s, `crates/server/src/main.rs:32`).
- Le monde du serveur est partagé : on ne peut pas le ralentir pour un seul spectateur
  (IHM.md §4, voie B).
- La marche sous l'heure existe dans la sim et elle est jetée (IHM.md §9.1, voie D) :
  avec la cible et les étapes de route, le client peut rejouer la vraie marche.

### Décisions de l'utilisateur (2026-11-20)
- **P1 demandée maintenant** à la session sim, sans attendre le jalon FRD : cible,
  étapes de route et fonction pure de marche (`PROTOCOLE.md`, « P1 avancée »).
- **Bulle temporelle = différé ralenti** : le client garde les dernières heures de
  l'humain suivi et les rejoue au ralenti, avec le retard sur le direct affiché
  (« il y a 2 h ») et un retour au direct. Les gestes (cueillir, chasser) sont dessinés
  et marqués comme tels ; la marche est rejouée par le calcul de la sim.
- Les sprites homme et femme (SPR) viennent après.

### Ce qu'il faut sur le fil
- Pour l'humain suivi, **chaque tick** (et non un sur quatre) : position de début
  d'heure, tâche, cible, étapes de route. Le serveur (`crates/server`, territoire web)
  peut tenir l'anneau des derniers ticks de cet humain ; le message d'abonnement et sa
  réponse sont dans `crates/protocol` (partagé) : demandés avec P1.

## LOUPE-1 — réalisée (2026-11-20)
P1 livrée par la sim (`walk_hour`, `AgentDot::target`/`chasing`, `routes` ; `Follow`,
`Unfollow`, `Trail` repris de la branche `p1-trail`, version 4 du protocole).
- **Serveur** (`hub.rs`) : `Hub::follow`, `Hub::record` après chaque pas (rien si
  personne ne suit), anneau de `TRAIL_KEEP` = 32 ticks par observateur, envoyé entier à
  chaque publication sur une seconde boîte `watch` ; `web.rs` relaie `Follow`/`Unfollow`.
  Test `le_suiveur_recoit_chaque_tick_de_son_humain` (scène des bancs, 33 pas) : ticks
  consécutifs, anneau borné, et chaque heure de même plan rejouée par `walk_hour`
  retombe **au bit près** sur le tick suivant (au moins une marche réelle exigée : la
  première version passait sans rien vérifier, l'humain seul sur carte vide ne bougeait
  pas). ~4 min en debug.
- **Client** (`loupe.rs`, sans DOM) : fil et instantanés gardés **240 ticks** (dix
  jours) ; chaque heure jugée : **rejouée** (marche de la sim, chemin départ → étapes →
  but coupé au point d'arrivée, parcouru à 4 km/h puis arrêt), **dessinée** (poursuite,
  sans cible, tâche ou cible changée : trait droit au fil de l'heure), **écart**
  (rejeu à plus de 8 tuiles du tick suivant : compté, trait droit). Vitesses : 1 h en
  10 s, 1 min, 10 min, ou direct (le dernier tick complet). Le monde autour se rejoue
  entre les deux instantanés gardés qui encadrent le tick affiché ; l'abonnement se
  centre sur la position **en direct** de l'humain (les instantanés gardés couvrent là
  où on le rejouera). Quatre tests (rejeu, écart et dessin, ralenti et direct, oubli).
- **Vue** (`live.rs`, `iso_view.rs`) : `Figure::at` (position imposée) ; caméra calée
  sur la marche rejouée, zoom au plus près ; date de la barre = date regardée.
- **Page** : bouton « Loupe » sur la fiche ; bandeau : retard (« il y a 2 h 10 »),
  vitesses, nature de l'heure affichée (rejouée ou trait droit), compte des heures.
- **Vérifié dans le navigateur** (2026-11-20, serveur seed 42 tempéré, 1 tick/s, commit a0dcb30) :
  aucune erreur console ; à « 1 h en 1 min », le retard croît d'environ 1 h par seconde
  réelle (le direct avance 60 fois plus vite) ; en 2 min, 38 heures rejouées, 85
  dessinées, 0 écart. **Défaut vu** : un humain en forêt dense (Gava, id 3) est
  invisible sous les houppiers, la loupe montre alors une forêt immobile. La fiche
  de droite reste en direct pendant que la vue est en différé.

## LOUPE-2 — l'humain sous les arbres, la fiche à l'heure regardée (2026-11-20)
Décisions de l'utilisateur : les houppiers s'éclaircissent autour de l'humain suivi ; la
fiche suit l'heure regardée, pas le direct.
- **Houppiers** (`iso_view.rs`, `veils`) : un décor dessiné après l'humain choisi
  (plus profond) dont l'image recouvre sa silhouette passe à l'opacité 0,3 ; vaut pour
  tout humain choisi, loupe ou non. Test rouge d'abord (devant, derrière, à côté,
  jointif). Vérifié dans le navigateur : Gava (id 3) en forêt dense se voit, anneau
  compris.
- **Fiche** (`inspect.rs`) : le serveur garde la fiche de chaque humain suivi à chaque
  tick, `HISTORY_TICKS` = 240 (autant que le fil du client) ; `/api/humain?id=…&tick=…`
  sert la dernière gardée à ce tick, sinon le direct ; la fiche porte son `tick`. La
  page dit « était en train de » et « À l'heure regardée, il y a … », ou « En direct :
  rien de gardé ». Test : la fiche passée se sert à son tick, avant le suivi on a le
  direct, l'arrêt du suivi l'oublie, et **suivre ne change pas le monde** (positions,
  faim, fatigue au bit près contre une simulation non suivie, 4 pas, scène des bancs).
  Coût : une inspection par tick et par humain suivi, sur le fil de simulation (non mesuré).
- **Clic sur un humain : le client paniquait** (vu par l'utilisateur, 2026-11-20 ;
  antérieur à LOUPE). Le clic annonçait le choix à la page pendant l'emprunt de `LIVE` ;
  la page rappelait aussitôt la vue (`suivre_humain`) : « RefCell already borrowed », puis
  tout le client figé (pas de fiche, caméra immobile). Reproduit au navigateur (clic
  balayé : panique, aucune fiche) ; corrigé : l'annonce part à la sortie de `with_live`.
  Après : fiche ouverte au clic, Loupe ouverte depuis la fiche, aucune erreur console.
- **Fiche et bandeau d'accord** : la fiche ne répète plus le retard (« À l'heure regardée
  par la loupe. ») et se recharge dès que l'heure regardée change ; elle s'arrête
  au-dessus de la mini-carte et défile (vérifié au navigateur, 1280 × 800).
- **Téléphone** (retour de l'utilisateur, 2026-11-20 : barre trop présente, impossible de
  toucher un humain). Le toucher marchait, mais un humain au loin fait 1-2 px et le rayon
  de choix était celui de la souris (16 px, 6 px de glissé toléré) : au doigt, 32 px et
  12 px. Barre sur une ligne sous 640 px (date dans le dock, Outils masqué) ; la fiche
  ouverte cache la mini-carte. Vérifié en émulation Pixel 7 : un balayage de touchers
  tous les 40 px trouve un humain, fiche ouverte, aucune erreur.
- **Téléphone, vue d'abord** (demande de l'utilisateur, 2026-11-20 : « réduire le nombre
  d'informations pour que le jeu s'affiche »). Sous 640 px : bandeau de la loupe sur deux
  lignes (retard ; 10 s, 1 min, 10 min, Direct), sans l'explication de l'heure ; fiche
  réduite au nom, à la phrase et aux boutons, besoins et motifs derrière « Détails ».
  Vérifié en émulation Pixel 7 : la vue occupe le milieu de l'écran, l'humain se voit.
- **Suivre en isométrique** (retour de l'utilisateur, 2026-11-20). « Suivre » dézoomait
  à 12 km (hors isométrique) pour que l'humain, qui fait jusqu'à 4 km par tick, reste dans
  la fenêtre reçue. Désormais le zoom ne bouge pas : quand on suit, la fenêtre demandée
  porte au-delà de l'écran deux ticks de marche (`FOLLOW_REACH_TILES`). Vérifié en
  émulation Pixel 7 : 12 s de suivi, toujours en isométrique, anneau au centre. Vu au
  passage : une capture de nuit presque noire (nuit d'ISO-4 ou sol pas encore cuit
  derrière une caméra rapide : non tranché).
- **Forêt dense, heure du jeu** (retour de l'utilisateur, 2026-11-20 : transparence
  insuffisante, heure invisible sur téléphone). Voile à 0,12 (0,3 : les houppiers
  empilés restaient opaques) sur une zone de 2,5 hauteurs d'humain de chaque côté (48 px
  au moins). Le dock donne l'heure (« An 2 · jour 1 · 11 h »), celle qu'on regarde en
  loupe. Vérifié en émulation Pixel 7 (Gava, forêt dense : visible, la zone autour aussi).
- **Voile pour tous, Chronique, arbre des techniques** (retour de l'utilisateur,
  2026-11-20). Le voile vaut pour chaque humain dessiné en personnage (pas au loin :
  la forêt serait mitée). Sous 760 px, la Chronique ouverte cache la mini-carte.
  L'arbre des techniques se zoome (molette, deux doigts, de l'arbre entier à ×8), se
  glisse, et revient entier au double-clic ; un glissé ne choisit pas de technique.
  Vérifié en émulation Pixel 7 (pincement : viewBox 1485 → 297 de large ; mini-carte
  cachée sous la Chronique). Non vérifié en capture : le voile des autres humains.

## LOUPE-3 — la marche de l'heure écoulée (P10, 2026-11-21)
Branche `web` rebasée sur `p10` (sim : `Sim::last_walks`, protocole 5). Chaque tick du
fil porte la marche faite **pendant l'heure qui y mène** (cible effective, la bête du
moment pour une poursuite ; étapes A* suivies), relevée par `Hub::record` dans
`last_walks` ; le client la rejoue depuis la position du tick d'avant. Une heure sans
marche et sans déplacement est exacte (immobile) ; déplacé sans marche relevée : dessin.
Tests rouges d'abord (deux du client, celui du hub), verts ensuite ; le test du hub
exige désormais que **toutes** les marches des 8 humains suivis retombent au bit près.
Navigateur (seed 42 tempéré, 1 tick/s, Gava, 195 s) : **202 heures rejouées, 0 dessinée,
0 écart** (avant : 38 rejouées pour 85 dessinées ; après SOM-2 sans P10 : 0 marche).

## LOUPE-4 — au bout des dix jours (2026-11-21)
Retour de l'utilisateur : réglée à dix jours de retard, la loupe « ne fonctionne plus » et
le temps saute à chaque mise à jour. Cause, dans le code : la fenêtre gardée (240 ticks)
suivait le **direct** ; arrivé au bout, chaque tick reçu effaçait le plus ancien et
`advance` recalait le différé dessus, à l'heure pile. Le différé avançait au pas du
serveur (1 h/s en test), par sauts, sans fraction d'heure : plus de marche, plus de ralenti.
Garder plus ne fait que repousser (mémoire du navigateur).

**Décision de l'utilisateur** : la fenêtre suit **ce qu'on regarde**. On garde les dix
jours qui suivent l'heure affichée ; ce qui arrive au-delà n'est pas gardé (le dernier
envoi, fil et instantané, reste en tête). Au bout de ce qu'on a gardé, **un seul saut**
vers ce dernier envoi, compté et annoncé dans le bandeau (« La loupe ne garde que dix
jours : un saut de … »). Au direct, on lâche ce qui est derrière.

Test rouge d'abord (`a_dix_jours_de_retard_le_ralenti_continue_sans_saut` : 30 s à
1 h/min au bout de la fenêtre donnaient 30 h au lieu d'une demi-heure), puis vert ; un
second fixe le saut unique au bout (`au_bout_de_ce_qu_on_a_garde_un_seul_saut_annonce`).
Ce qui peut manquer : au bout, l'instantané d'atterrissage est le dernier reçu ; à
20 ticks/s (un instantané tous les ~4 ticks), la première heure après le saut peut
s'afficher sur un instantané figé jusqu'au suivant. Navigateur (seed 42 tempéré, serveur à 1 tick/s,
Gava, « 1 h en 10 min », 400 s) : le retard passe 240 h puis 394 h, l'heure affichée
reste sur le même tick (avant : tirée d'une heure par seconde dès 240 h), la scène reste
dessinée. Le saut lui-même n'est vu que par les tests (4 h réelles à 1 h/min).

### LOUPE-4, suite (2026-11-21, retour de l'utilisateur)
- **Fiche à l'heure regardée** : le serveur gardait ses fiches sur les dix derniers jours
  du direct ; au-delà de dix jours de retard, la fiche disait « En direct : rien de gardé ».
  Même correctif que le fil : la fenêtre suit la dernière heure demandée (`inspect::keep`),
  et la fiche servie est celle du tick même (après un saut, celle d'avant serait fausse).
  Test rouge d'abord (`les_fiches_gardees_suivent_l_heure_regardee` : gardé à partir de
  159 au lieu de 10), vert ensuite. Prend effet au redémarrage du serveur.
- **Police du retard** en Inter 600 : dans la police pixel, le 9 se lit comme un S
  (`STYLE.md`, exception).
- **Cadence du serveur** dans la barre (« · 1 h/s ») : mesurée entre deux relevés de
  `/api/status`, pas annoncée.
- **GPU à 80-100 % en loupe** (PC de l'utilisateur) : lu dans le code, la vue
  isométrique redessine toute la scène à chaque image (60 ou 120 par seconde), que
  quelque chose ait bougé ou non ; ce n'est pas propre à la loupe, mais au ralenti
  presque rien ne bouge. Non mesuré ; correctif proposé, en attente de l'utilisateur.
- Serveur de test relancé le 2026-11-22 avec la correction des fiches (LOUPE-4, suite) : le monde repart de l'an 0.
