# cairn-client

## Le site

`build.sh` assemble le site dans `dist/` :

| Adresse | Contenu | Source |
|---|---|---|
| `/` | accueil : les mondes | `site/index.html` |
| `/doc/` | documentation des modèles | `site/doc/index.html` |
| `/monde/` | la vue du monde (client WASM) | `index.html` + `src/` |

`site/style.css` porte les valeurs de `docs/domaines/STYLE.md` (seul endroit du code) ;
les polices (Inter, Pixelify Sans, licence SIL OFL 1.1) sont servies par le site,
`site/fonts/`. Un chemin en `/` sert l'`index.html` du dossier ; un dossier demandé sans
`/` final est redirigé (`cairn-server` et l'exemple `serve`).

Client web (WASM) de Cairn : une fenêtre plein écran sur le monde **vivant**.
Le monde tourne sur `cairn-server` ; le client reçoit ses instantanés, régénère
le terrain depuis la seed et dessine : vue de dessus au loin, isométrique sous
8 km, loupe sur un humain. Il ne fait tourner aucune simulation.

## Paramètres d'URL

- `?server=hôte:port` : un autre serveur que celui qui a servi la page.
- `?iso=0` : garde la vue de dessus à tous les zooms.
- `?mesures=1` : affiche les mesures de l'isométrique (images par seconde, cuisson).
- `#humain-<id>` : ouvre la fiche d'un humain.
- `?live=1`, l'ancien sélecteur du mode observateur, est sans effet : c'est le seul
  mode.

La touche **D** ouvre le panneau des outils (légende, effectifs).

## Construire et lancer

```sh
rustup target add wasm32-unknown-unknown

crates/client/build.sh                              # → crates/client/dist/
cargo run --release -p cairn-client --example serve # sert dist/ sur :8080
# puis ouvrir http://localhost:8080 (accueil) ou /monde/ (vue du monde)
```

`build.sh` compile le wasm et lance `wasm-bindgen`. Le serveur `serve`
(std pur, faute de `python`) sert `dist/` avec le bon type MIME
`application/wasm`. Installation de `wasm-bindgen-cli` : voir la note d'env.

Commandes : **glisser** pour déplacer la carte, **molette** pour zoomer
(géométrique, centré sur le curseur).

## Vérifier le rendu sans navigateur

La logique de rendu (`src/render.rs`) est isolée du DOM et testable nativement :

```sh
cargo run --release -p cairn-client --example preview -- biome 80
# → out/client_biome.png  (mêmes couleurs que le canvas)
```

Pour vérifier le **rendu vivant** (terrain + agents + faune) en PNG — même
`render_to_buffer`, caméra cadrée sur la population ; l'exemple fait tourner la
simulation en natif :

```sh
cargo run --release -p cairn-client --example client_render -- [seed] [ticks]
# → out/client_<seed>_<ticks>.png
```

> **Note d'environnement** : sur cette machine, Edge **headless** ne capture
> pas le calque canvas 2D (le DOM et la simulation, eux, tournent — les
> bandeaux d'état se mettent à jour). Vérifier le rendu via `client_render`
> ci-dessus, ou dans un vrai navigateur.

## Note d'environnement (toolchain windows-gnu) — RÉSOLU

Installer `wasm-bindgen-cli` a demandé de contourner deux limites de cette
machine (`x86_64-pc-windows-gnu`, pas de runtime VC++/UCRT complet) :

1. `windows-sys` (dép. de wasm-bindgen-cli) appelle `dlltool` → l'assembleur
   `as.exe`, absent du set « self-contained » de rustup. Fourni depuis un
   mingw-w64 winlibs : `as.exe`, `dlltool.exe` et `libwinpthread-1.dll` copiés
   dans `~/.cargo/bin` (sur le PATH). **Ne pas** mettre tout le `bin/` de
   winlibs sur le PATH : son `gcc` UCRT deviendrait le linker et produirait des
   binaires liés UCRT qui ne tournent pas ici.
2. `ring` (via `wasm-bindgen-test-runner`) veut un compilateur C → on l'écarte
   avec `--no-default-features`. Rust linke alors avec son `gcc` self-contained
   (MSVCRT, `msvcrt.dll` présent partout) et le binaire tourne.

Commande qui marche ici :
```sh
cargo install --force wasm-bindgen-cli --version 0.2.126 --no-default-features
```
(avec `as.exe`/`dlltool.exe`/`libwinpthread-1.dll` dans `~/.cargo/bin`).
