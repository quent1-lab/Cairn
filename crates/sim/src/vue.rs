//! Les vues du monde (J0, étape 4) : ce qu'un modèle lit du store, et ce qu'il y fait,
//! passe par une vue qui nomme chaque accès. Une vue ne change rien : chaque méthode
//! délègue au store, mêmes valeurs, même ordre d'appel (le store compte ses accès pour son
//! ordre d'éviction, D7). C'est la couture où la perception (cadrage C.1) viendra se poser :
//! le cerveau ne lira plus le monde, il lira sa vue.

use cairn_core::WorldSeed;

use crate::tile::Tile;
use crate::world::World;

/// La terre telle que le cerveau d'un humain la lit en délibérant (`brain`) : la tuile, la
/// nourriture végétale, l'eau, le relief, et la seed de ses tirages.
pub struct Terrain<'a> {
    world: &'a mut World,
}

impl<'a> Terrain<'a> {
    pub fn new(world: &'a mut World) -> Self {
        Terrain { world }
    }

    /// La tuile `(x, y)` (la charge si son chunk n'est pas résident).
    pub fn tile(&mut self, x: i64, y: i64) -> Tile {
        self.world.tile(x, y)
    }

    /// La nourriture végétale comestible autour de `pos` (maille de cueillette, D10).
    pub fn edible_kcal(&mut self, pos: (f64, f64), tick: u64) -> f64 {
        self.world.edible_kcal(pos, tick)
    }

    /// La source d'eau la plus proche de `from`, à `radius_chunks` chunks au plus.
    pub fn nearest_spring(&mut self, from: (i64, i64), radius_chunks: i64) -> Option<(i64, i64)> {
        self.world.nearest_spring(from, radius_chunks)
    }

    /// L'altitude du terrain de base (fonction pure de la seed).
    pub fn elevation(&self, x: i64, y: i64) -> f64 {
        self.world.worldgen().elevation(x, y)
    }

    /// La seed du monde, d'où dérivent les tirages.
    pub fn seed(&self) -> WorldSeed {
        self.world.seed()
    }
}

/// La terre telle qu'un humain la touche en agissant (`sim::execution`) : ce qu'il voit
/// sous ses pas, ce qu'il cueille, broute ou cultive, et le relief où il marche.
pub struct Geste<'a> {
    world: &'a mut World,
}

impl<'a> Geste<'a> {
    pub fn new(world: &'a mut World) -> Self {
        Geste { world }
    }

    /// La tuile `(x, y)` (la charge si son chunk n'est pas résident).
    pub fn tile(&mut self, x: i64, y: i64) -> Tile {
        self.world.tile(x, y)
    }

    /// La tuile `(x, y)` à modifier (récolte, culture) ; marque son chunk sale.
    pub fn tile_mut(&mut self, x: i64, y: i64) -> &mut Tile {
        self.world.tile_mut(x, y)
    }

    /// Cueillir jusqu'à `want` kcal dans la maille de `pos` ; rend ce qui a été pris.
    pub fn gather(&mut self, pos: (f64, f64), tick: u64, want: f64) -> f64 {
        self.world.gather(pos, tick, want)
    }

    /// Le terrain de base (fonction pure de la seed) : la marche s'y calcule.
    pub fn worldgen(&self) -> &cairn_worldgen::WorldGen {
        self.world.worldgen()
    }

    /// La seed du monde, d'où dérivent les tirages.
    pub fn seed(&self) -> WorldSeed {
        self.world.seed()
    }
}
