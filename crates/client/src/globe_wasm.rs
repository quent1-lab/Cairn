//! Le terrain du globe pour les fils de fond de la page `/globe/` (J2-e, e2 ; `site/globe/ouvrier.js`) : le monde se
//! rouvre depuis la seed et le paquet de climat du serveur, puis rend des tuiles ([`crate::tuiles`]). Un paquet d'un
//! autre monde ou d'un autre générateur est refusé à l'ouverture (`WorldGen::globe_from_pack`).

use crate::tuiles::tuile;
use cairn_core::WorldSeed;
use cairn_core::globe::Globe;
use cairn_worldgen::WorldGen;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Terrain(WorldGen);

#[wasm_bindgen]
impl Terrain {
    /// La seed s'écrit en texte : un nombre JavaScript ne porte pas 64 bits.
    #[wasm_bindgen(constructor)]
    pub fn new(seed: &str, paquet: &[u8]) -> Result<Terrain, JsError> {
        let seed = seed.parse().map_err(|_| JsError::new("graine illisible"))?;
        WorldGen::globe_from_pack(WorldSeed(seed), Globe::CAIRN, paquet).map(Terrain).map_err(|e| JsError::new(&e.to_string()))
    }

    /// Les arbres, buissons et rochers d'une tuile ([`crate::objets`]).
    pub fn objets(&self, face: usize, niveau: u32, i: u32, j: u32) -> Vec<u8> {
        crate::objets::objets(&self.0, &Globe::CAIRN, face, niveau, i, j)
    }

    pub fn tuile(&self, face: usize, niveau: u32, i: u32, j: u32) -> Vec<u8> {
        tuile(&self.0, &Globe::CAIRN, face, niveau, i, j)
    }
}
