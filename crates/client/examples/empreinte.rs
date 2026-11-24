//! REJ : le rapport d'empreintes du client, en natif (à comparer au WASM,
//! `crates/client/rejeu.sh`).

fn main() {
    print!("{}", cairn_client::empreinte::rapport());
}
