# COTE — le client voit la mer au-delà du bord de l'île (2026-11-24)

Demande de la session sim, décidée par l'utilisateur (`docs/CADRAGE.md` §31.6) : depuis AGR-1, la
scène de référence est une île de 200 km (`WorldGen::set_land`, élévation −0,5 hors des terres) ;
le client refaisait le terrain depuis la seed seule et peignait de la terre sur la mer.

- **Mode** : léger (affichage ; aucun comportement simulé touché).
- **Fin** : `Hello` porte les terres, le client les pose avant la première tuile, et la côte se
  voit sur un rendu.

## Le changement
- `cairn-protocol` : `Hello::land: Option<Land>` (rectangle de tuiles `[x0, x1) × [y0, y1)`,
  la forme de `cairn_worldgen::Land`) ; `PROTOCOL_VERSION` 6.
- Serveur : les terres se lisent une fois, quand le fil de simulation a posé la scène
  (`Shared::land`) ; une connexion attend qu'elles soient connues avant d'envoyer son `Hello`
  (la scène met environ une minute à se poser).
- Client : `cairn_client::world_of(&Hello)` refait le monde, terres comprises ; `live.rs` s'en
  sert à la réception du `Hello`, avant toute tuile.

## Vérification : `crates/client/examples/cote.rs`
Le chemin réel sans navigateur : scène du serveur, `Hello` encodé puis décodé, `world_of`.

**Prédiction (écrite avant la mesure)**, seed 42 :
1. élévation du client = élévation de la simulation **au bit près** sur tous les points d'une
   croix qui traverse les quatre bords (0 différence) ;
2. hors des terres, **tous** les points à l'élévation de la mer ; dedans, aucun ;
3. témoin : un client sans bord peint en terre **une partie** des points hors des terres (plus
   de zéro), sinon la mesure ne distingue rien ;
4. sur l'image, une côte **droite** à environ 100 km du foyer (le domaine est centré sur la
   maille du foyer), terre d'un côté, océan de l'autre.
Ce qui réfuterait : une seule différence en 1 ou 2 ; une côte qui n'est pas droite.

**Mesure** (2026-11-24, seed 42, cette machine, release) : terres x [700 000, 800 000)
y [1 000 000, 1 100 000), 200 × 200 km, foyer à 100,0 km de chaque bord.
1. 29 160 points : **0** élévation du client différente de la simulation. **Tenue.**
2. Hors des terres, **580 / 580** points en mer ; dedans, 0 à l'élévation de la mer. **Tenue.**
3. Témoin : un client sans bord peint **580 / 580** de ces points en terre. **Tenue** (la mesure
   distingue les deux).
4. `out/cote/bord_est.png` (20 km de côté) : côte droite verticale, forêt à l'ouest, océan
   profond à l'est ; `out/cote/ile.png` : l'île carrée entière dans sa mer. **Tenue.**

## Ce que j'ai pu manquer
- **Pas de rivage** : la côte passe de la forêt à l'océan profond sans plage ni eau peu profonde
  (`SEA_ELEVATION` = −0,5, choix d'AGR-1). C'est ce que simule le serveur ; si l'on veut une
  côte qui ressemble à une côte, c'est une question pour la simulation, pas pour le client.
- **Vérifié hors navigateur** : `world_of` est le code même de `live.rs`, et la vue 3D et la
  mini-carte lisent le même `WorldGen` ; mais aucun onglet n'a été ouvert sur un serveur réel.
- **Un client ouvert avant le redémarrage du serveur** parle encore le protocole 5 : il est
  refusé et invité à recharger la page, comme prévu.
