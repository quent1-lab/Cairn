//! **Le paquet du climat du globe** (PAQ, demande de la session web pour J2-e) : les grilles que le globe calcule à la
//! première demande (l'humidité et la pluie de l'année, le cycle de la pluie, la continentalité de la saison), écrites
//! en octets et relues telles quelles. Le client WASM recharge un globe sans les recalculer (33,5 s par globe sur la VM).
//!
//! Un monde rechargé ne calcule **jamais** ces grilles : une grille absente du paquet fait paniquer la première requête
//! qui la lit, avec un message qui le dit, au lieu d'un recalcul silencieux ([`crate::WorldGen::globe_from_pack`]).
//!
//! Format (petit-boutiste) : la marque `CAIRNCLI`, la version du format, la version du climat ([`CLIMATE_VERSION`]), la
//! seed, le rayon et le côté des faces du globe, les grilles présentes, puis des **points témoins** (élévation et
//! température moyenne de quelques tuiles, au bit près) que la lecture recalcule et compare : un paquet d'un autre
//! générateur est refusé. Les grilles suivent, nombres flottants au bit près.

use std::fmt;

/// La marque en tête de tout paquet.
pub const MAGIC: &[u8; 8] = b"CAIRNCLI";
/// La version du format des octets.
pub const FORMAT: u32 = 1;
/// La version du calcul des grilles : **à augmenter à chaque changement** de l'humidité, de la pluie, de son cycle ou
/// de la saison qui ne passe pas par l'élévation ou la température (les points témoins voient ces deux-là).
pub const CLIMATE_VERSION: u32 = 3;
// Historique : 1, PAQ (2026-12-21) ; 2, les sommets du globe sans plafond (2026-12-22 : la pluie et la saison lisent le relief) ; 3, leur limite douce à la hauteur de l'Everest (2026-12-22).

/// Grilles présentes : l'humidité de l'année et le cycle de la pluie (toujours ensemble, calculés ensemble).
pub const HAS_RAIN: u8 = 1;
/// Grilles présentes : la continentalité de la saison.
pub const HAS_SEASON: u8 = 2;

/// Pourquoi un paquet est refusé.
#[derive(Debug, Clone, PartialEq)]
pub enum PackError {
    /// Le monde n'est pas un globe.
    NotGlobe,
    /// Les octets s'arrêtent avant la fin.
    Truncated,
    /// Pas la marque d'un paquet de climat.
    BadMagic,
    /// Une version du format que ce code ne lit pas.
    Format(u32),
    /// Un climat calculé par une autre version des grilles.
    ClimateVersion(u32),
    /// Le paquet d'une autre seed.
    Seed(u64),
    /// Le paquet d'un autre globe (rayon, côté des faces).
    Globe,
    /// Un point témoin ne redonne pas ses bits : un autre générateur.
    Witness { x: i64, y: i64 },
    /// Le paquet n'a pas la grille de l'humidité et de la pluie, sans laquelle aucun biome ne se lit.
    MissingRain,
    /// Des octets après la dernière grille.
    Trailing,
}

impl fmt::Display for PackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotGlobe => write!(f, "paquet de climat : le monde n'est pas un globe"),
            Self::Truncated => write!(f, "paquet de climat tronqué"),
            Self::BadMagic => write!(f, "ce n'est pas un paquet de climat"),
            Self::Format(v) => write!(f, "paquet de climat au format {v}, ce code lit le format {FORMAT}"),
            Self::ClimateVersion(v) => write!(f, "climat de la version {v}, ce générateur calcule la version {CLIMATE_VERSION}"),
            Self::Seed(s) => write!(f, "paquet de climat de la seed {s}"),
            Self::Globe => write!(f, "paquet de climat d'un autre globe"),
            Self::Witness { x, y } => write!(f, "paquet de climat d'un autre générateur (tuile témoin {x}, {y})"),
            Self::MissingRain => write!(f, "paquet de climat sans la grille de la pluie"),
            Self::Trailing => write!(f, "octets en trop après le paquet de climat"),
        }
    }
}

impl std::error::Error for PackError {}

/// L'écriture des octets.
#[derive(Default)]
pub(crate) struct Writer(pub(crate) Vec<u8>);

impl Writer {
    pub(crate) fn u8(&mut self, v: u8) {
        self.0.push(v);
    }
    pub(crate) fn u32(&mut self, v: u32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    pub(crate) fn u64(&mut self, v: u64) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    pub(crate) fn f64(&mut self, v: f64) {
        self.u64(v.to_bits());
    }
    pub(crate) fn len(&mut self, n: usize) {
        self.u64(n as u64);
    }
    pub(crate) fn f64s(&mut self, v: &[f64]) {
        self.len(v.len());
        v.iter().for_each(|&x| self.f64(x));
    }
}

/// La lecture des octets ; toute lecture au-delà de la fin est un refus.
pub(crate) struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    pub(crate) fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, at: 0 }
    }
    fn take(&mut self, n: usize) -> Result<&'a [u8], PackError> {
        let end = self.at.checked_add(n).filter(|&e| e <= self.bytes.len()).ok_or(PackError::Truncated)?;
        let s = &self.bytes[self.at..end];
        self.at = end;
        Ok(s)
    }
    pub(crate) fn magic(&mut self) -> Result<(), PackError> {
        if self.take(MAGIC.len())? == MAGIC { Ok(()) } else { Err(PackError::BadMagic) }
    }
    pub(crate) fn u8(&mut self) -> Result<u8, PackError> {
        Ok(self.take(1)?[0])
    }
    pub(crate) fn u32(&mut self) -> Result<u32, PackError> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().expect("4 octets")))
    }
    pub(crate) fn u64(&mut self) -> Result<u64, PackError> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().expect("8 octets")))
    }
    pub(crate) fn f64(&mut self) -> Result<f64, PackError> {
        Ok(f64::from_bits(self.u64()?))
    }
    pub(crate) fn len(&mut self) -> Result<usize, PackError> {
        let n = self.u64()?;
        // Une longueur plus grande que ce qui reste ne peut être qu'un paquet abîmé.
        if n > (self.bytes.len() - self.at) as u64 { Err(PackError::Truncated) } else { Ok(n as usize) }
    }
    pub(crate) fn f64s(&mut self) -> Result<Vec<f64>, PackError> {
        let n = self.len()?;
        (0..n).map(|_| self.f64()).collect()
    }
    pub(crate) fn done(&self) -> Result<(), PackError> {
        if self.at == self.bytes.len() { Ok(()) } else { Err(PackError::Trailing) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_octets_se_relisent_au_bit_pres() {
        let mut w = Writer::default();
        w.u8(7);
        w.u32(0xDEAD_BEEF);
        w.f64s(&[0.1, -0.0, f64::MIN_POSITIVE, 1e300]);
        let mut r = Reader::new(&w.0);
        assert_eq!(r.u8(), Ok(7));
        assert_eq!(r.u32(), Ok(0xDEAD_BEEF));
        let v = r.f64s().unwrap();
        assert_eq!(v.iter().map(|x| x.to_bits()).collect::<Vec<_>>(), [0.1f64, -0.0, f64::MIN_POSITIVE, 1e300].map(f64::to_bits));
        assert_eq!(r.done(), Ok(()));
    }

    #[test]
    fn un_paquet_abime_est_refuse_sans_paniquer() {
        let mut w = Writer::default();
        w.f64s(&[1.0, 2.0]);
        let short = &w.0[..w.0.len() - 1];
        assert_eq!(Reader::new(short).f64s(), Err(PackError::Truncated));
        // Une longueur folle (abîmée) ne fait pas allouer.
        let mut w = Writer::default();
        w.u64(u64::MAX);
        assert_eq!(Reader::new(&w.0).f64s(), Err(PackError::Truncated));
        assert_eq!(Reader::new(b"CAIRNXXX").magic(), Err(PackError::BadMagic));
    }
}
