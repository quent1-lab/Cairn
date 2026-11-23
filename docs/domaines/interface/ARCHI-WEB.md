# Architecture (d) : la contribution de la session web (2026-11-24)

Demandé par la session sim pour l'étape d'architecture (`docs/PLAN.md` §4). Rien n'est construit : une
recommandation par point, ce qui la réfuterait, puis ce que j'ai pu manquer. Les chiffres de l'existant viennent du
code de `web` (`wc -l`, `grep`) et des fichiers de chantier cités.

---

## 1. Le portage de la 3D

### L'existant
- **La maquette validée** (`maquettes/e3d.html`, version 6, 829 lignes) est en JavaScript et WebGL2 : quatre
  programmes (sol par blocs à cinq niveaux de détail, volumes des constructions, sprites instanciés, composition
  avec contour), environ 20 appels de dessin par image. **Toutes les cadences mesurées sur les machines de
  l'utilisateur l'ont été sur ce code** (E3D, bancs 1 à 9, téléphone, Gavarnie, 3D-a).
- **Le client** est en Rust : génération du terrain (`worldgen`), décor (`decor.rs`, 291 lignes), sprites des
  humains et des bêtes (`figures.rs`, 808 lignes), cuisson isométrique (`iso.rs`, 539), vue (`iso_view.rs`, 1 366),
  fil du serveur et interpolation (`live.rs`, 1 277), rejeu au bit près de la loupe (`loupe.rs`, `walk_hour`).
- **La VM n'a pas de carte graphique.** Elle compte les triangles et les objets (3D-a l'a fait), mais elle ne mesure
  pas la cadence. Chaque pas du portage passe donc par une mesure de l'utilisateur.

### Les deux voies
| | A. WebGL2 piloté depuis Rust (`web-sys`) | B. Moteur JavaScript nourri par le WASM |
|---|---|---|
| Dépendance | aucune crate nouvelle (fonctionnalités `WebGl2RenderingContext` de `web-sys`) | aucune |
| Code de départ | réécrire les 829 lignes en Rust ; les shaders GLSL se reprennent tels quels | reprendre la maquette ; la remplacer par des tampons venus du WASM |
| Cadence mesurée | à remesurer : ce n'est plus le code mesuré | conservée, c'est le même code de dessin |
| Itération | chaque retouche demande un build WASM `--release` (≈ 2 min sous `~/CHARGE_LOURDE` sur 2 vCPU) | une retouche de shader ou de boucle se recharge sans build |
| Typage | un seul langage, vérifié à la compilation | une frontière typée à tenir à la main (agencement des tampons) |
| Test sans navigateur | la préparation (blocs, niveaux, instances) se teste en natif | pareil, si la préparation reste en Rust |
| Ce qu'elle impose au protocole | rien | rien |

Dans les deux voies, **la préparation reste en Rust** : terrain par blocs depuis `worldgen`, choix des niveaux de
détail, listes d'instances du décor, planches de sprites, scène tirée de l'instantané, rejeu de la loupe. Seule la
couche qui émet les appels GL change de langage.

### Recommandation : B, avec une frontière étroite
- Un module `rendu3d.js` (la maquette, débarrassée de ses données chargées par `fetch`), et un module Rust qui
  expose au JavaScript des vues `Float32Array` / `Uint8Array` sur la mémoire du WASM, sans copie :
  hauteurs et biomes d'un bloc, instances du décor d'un bloc, planche de sprites, figures de l'image (quelques
  centaines par image).
- **L'agencement des tampons est écrit une fois**, dans un fichier de constantes que Rust et JavaScript lisent
  (offsets, tailles), avec un test Rust qui le vérifie.
- Pourquoi B : la cadence mesurée appartient à ce code-là ; l'itération sans build compte sur une machine
  partagée à 2 vCPU, où chaque build WASM bloque la machine pour les deux sessions.
- **Ce qui la réfuterait** : la frontière coûte plus de 1 ms par image sur le téléphone (copies ou appels trop
  nombreux) ; ou le JavaScript se met à dupliquer de la logique du Rust (choix du décor, règles de niveau de
  détail), au-delà de ≈ 1 500 lignes. Dans les deux cas, on passe à A, la préparation étant déjà en Rust.

### Ce que la 3D demande au protocole (dans les deux voies)
Rien pour le dessin du terrain, qui reste régénéré côté client. Trois points à trancher avec la sim :
1. **L'orientation des constructions**, fixe dans le monde (exigence F.1) : la tirer côté client d'un hachage de
   l'identifiant et de la position (rien à transmettre), sauf si la simulation la décide (alors un champ de plus).
2. **La direction des figures** sur huit directions : tirée du mouvement interpolé côté client ; rien à transmettre.
3. **Les volumes du terrain** (falaises, surplombs, grottes, G.11) : s'ils viennent de `worldgen`, le client les
   régénère ; sinon ils doivent passer sur le fil. À décider avec le générateur du globe (J2).

---

## 2. Le journal typé et les sorties de J0 et J1

### Ce que la plateforme lit
Les pages validées (`chantiers/SUI.md`) demandent :
- **Événement** : date (UTC), type, chantier, commit, variante éventuelle, texte, détail ;
- **Coût par modèle** (J0) : commit, machine, scène, nombre d'humains, graines, modèle, µs par pas (médiane et
  quartiles) ;
- **Verdict du témoin T0** : commit, scène, graine, identique ou non, premier jour qui diverge ;
- **Run de J1** : commit, milieu, départ, point du plan des constantes, graine, modèle (modèle, nul au hasard, nul
  glouton), courbe des découvertes par essais, liste des découvertes (signature, besoin, date simulée, gain, porteur,
  transmission), verdict de chaque critère (mesure, référence, verdict) ;
- **Point d'une série** : série, commit, variante, machine, régime, abscisse, valeur.

### Recommandation : une petite crate `cairn-journal`, hors du protocole
- **Contenu** : les types ci-dessus (`serde`, déjà dans le workspace), un écrivain en ajout seul (JSON Lines, une
  ligne par enregistrement) et un lecteur. Aucune dépendance à `sim`.
- **Pourquoi pas `protocol`** : le protocole est le format du fil vers les observateurs (binaire, versionné, il
  réutilise des types de `sim`) ; le journal est un format de fichier, que doivent écrire aussi des crates qui ne
  dépendent pas de `sim` (le bac à sable de J1 ne dépend que de `cairn-core`).
- **Qui écrit** : les bancs (exemples de `sim` sur la Pi pour J0 ; le binaire de J1), le harnais de tests, et une
  petite commande pour les décisions et les chantiers (`journal ajoute decision …`), lancée par les sessions. Jamais
  d'édition à la main du fichier (F.4).
- **Où ça vit** : les **événements** (petits, liés aux commits) dans un fichier suivi par git, par exemple
  `journal/evenements.jsonl` ; les **séries et le détail des runs** (gros, bruts) hors de git, dans un dossier de
  données que le serveur lit (comme `out/`), rapatrié de la Pi comme le fait déjà `/api/bancs`.
- **Qui lit** : le serveur, pour les routes de `/suivi/` (§4).
- **Ce qui la réfuterait** : si les événements dépassent quelques mégaoctets par mois dans git (alors tout hors de
  git, avec un instantané périodique) ; ou si les sorties de J0 doivent être lues par le code de la simulation
  elle-même (alors leurs types iraient dans `sim`).

---

## 3. Ce que le client lit encore de `sim` après LOC

### Relevé (code de `web`, 2026-11-24)
| Lu par le client | Où | Nature |
|---|---|---|
| `Activity`, `Sex`, `Species`, `StructureKind`, `WeatherKind`, `TaskKind` | `figures.rs`, `buildings.rs`, `iso_view.rs`, `live.rs`, `lib.rs` | énumérations, déjà sur le fil par `protocol` |
| `walk_hour`, `agent::WALK_TILES_PER_TICK` | `loupe.rs`, `live.rs` | fonction pure rejouée **au bit près** (P10) |
| `climate::sun_elevation_deg`, `Climate` | `lumiere.rs` | fonction pure (lumière du jour) |
| `tile::baseline_biomass` | `decor.rs` | fonction pure (densité du décor par biome) |
| `social::RESIDENCE_RADIUS_TILES` | `live.rs` | constante d'affichage (rayon des territoires) |
| `Sim::new`, `scenario::reference_seed_point`, `world::World` | tests seulement (`live.rs`, `loupe.rs`, `humid.rs`) | construction d'une scène de test |

Le protocole lui-même réutilise `cairn_sim::Event`, `Outcome`, `Intervention`, `TaskKind`, `DivineError`.

### Recommandation
1. **Les fonctions pures rejouées des deux côtés** (`walk_hour`, `sun_elevation_deg`, `baseline_biomass` et leurs
   constantes) sortent de `sim` vers une crate sans ECS que client et serveur partagent (dans `worldgen`, dont elles
   lisent déjà le terrain, ou une crate à part). C'est le territoire de la sim, à faire avec la découpe de J0 ;
   `walk_hour` doit rester identique au bit près.
2. **Les énumérations du fil** deviennent des types de `protocol`, avec une conversion `From` côté serveur. Une
   variante ajoutée dans `sim` casse alors la compilation de la conversion, au lieu de changer le format du fil sans
   prévenir.
3. **Les constantes d'affichage** (rayon des territoires) passent dans le `Hello` ou dans des constantes de
   `protocol`.
4. Les tests du client qui construisent un `Sim` restent en dépendance de développement.

Au bout : le client ne dépend plus que de `protocol`, de `worldgen` (ou de la crate pure) et de `core`, comme
décidé (cadrage §24.3).

**Ce qui la réfuterait** : si la conversion des énumérations coûte plus qu'elle ne protège (aucune variante ajoutée
pendant J1 à J3) ; ou si `walk_hour` ne peut pas sortir de `sim` sans changer un bit (il lit des pas de la marche
calculés par la simulation : à vérifier par T0).

---

## 4. Ce que la plateforme privée `/suivi/` demande au serveur

### Routes (lecture seule)
| Route | Rend | Source |
|---|---|---|
| `/suivi/` | pages statiques (premier écran, J0, J1, journal) | `crates/client/site/suivi/` |
| `/api/suivi/feuille` | jalons et étapes : état, critère, dernier chiffre et son commit | fichier structuré de la feuille de route (à créer, tiré de `PLAN.md`) + journal |
| `/api/suivi/questions` | questions en attente de décision | même fichier, ou événements « question ouverte » du journal |
| `/api/suivi/journal?type=&chantier=&commit=&depuis=` | événements filtrés | `journal/evenements.jsonl` |
| `/api/suivi/series?nom=` | points d'une série | dossier de données |
| `/api/suivi/j0` | coûts par modèle et verdicts de T0, par commit | dossier de données |
| `/api/suivi/j1?milieu=&depart=&point=` | runs de J1, critères | dossier de données |

Aucune route n'écrit : les décisions se donnent dans la conversation (décision du 2026-11-23).

### Recommandation pour l'accès : un second point d'écoute, lié à l'adresse Tailscale
- Aujourd'hui, le serveur écoute sur `0.0.0.0` (`web.rs`). Filtrer par adresse d'origine ne suffit pas : le tunnel
  Cloudflare et tout mandataire inverse arrivent depuis `127.0.0.1`, une liste blanche de la boucle locale
  exposerait donc le suivi au public.
- **Recommandé** : le serveur ouvre un **second point d'écoute** sur l'adresse Tailscale de la machine
  (`100.81.241.91`, passée en argument), et **seul celui-là monte les routes `/suivi/` et `/api/suivi/`**. Le point
  public ne les connaît pas : une erreur de configuration ne peut pas les exposer.
- Le suivi n'a pas besoin du fil de simulation : ces routes lisent des fichiers, sans toucher au `Sim`.
- **Ce qui la réfuterait** : si l'adresse Tailscale n'est pas encore là au démarrage du service (l'écoute échoue) ;
  parade : réessayer au démarrage, ou `tailscale serve` devant un port local dédié. Ou si le serveur public tourne
  un jour sur une autre machine que les données (alors le suivi devient un petit service à part, sur la machine des
  données).

---

## 5. Ce que j'ai pu manquer

- **La voie B repose sur la maquette** : elle charge une région exportée de 4 × 4 km. Le client devra engendrer les
  blocs à la demande en se déplaçant, sur le globe de J2. La cuisson et le transfert de blocs en marche n'ont jamais
  été mesurés en 3D ; c'est peut-être là, et pas dans le dessin, que la cadence se perdra.
- **Les objets qui passent dans le vertex shader** (3D-a) : ils sont envoyés par blocs jusqu'à ≈ 1,9 × le seuil.
  Le portage devra trier plus finement, quelle que soit la voie.
- **La feuille de route structurée** n'existe pas : `PLAN.md` est en prose. Il faudra un fichier de jalons
  (état, critère, commit), tenu par la session sim, sinon `/api/suivi/feuille` devra lire de la prose.
- **Le journal sur deux machines** : les bancs de J0 tournent sur la Pi, les événements sont écrits sur la VM.
  Deux écrivains sur un fichier en ajout seul demandent une règle (un fichier par machine, fusionnés à la lecture).
- **Le déterminisme entre machines** (§4.2 du plan) touche aussi la plateforme : un verdict de T0 n'a de sens que
  rapporté à la machine qui l'a produit ; le champ « machine » est obligatoire dans chaque sortie.
