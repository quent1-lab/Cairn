//! L'humidité du globe sur une grille précalculée (HUM-2a, `docs/domaines/monde/chantiers/HUM-2.md`).
//!
//! La même physique que la remontée de [`crate::humidity`] (recharge en mer, pluie de base et orographique sur les
//! terres, la part ρ rendue par la terre), calculée **à l'état stationnaire sur une grille** au lieu d'être rejouée
//! le long d'un trajet par requête, et avec **le mélange par les tourbillons** : l'air qui arrive en un point est la
//! moyenne de l'air autour de son point de départ, étalé de σ₁ par composante à chaque pas (la diffusion d'une
//! bouffée ; σ₁ par [`crate::humidity::eddy_spread`]).
//!
//! - Grille en latitude et longitude, mailles de 0,75° (4 km à l'équateur du globe de Cairn), centres décalés d'une
//!   demi-maille : aucun centre sur un pôle. Longitude périodique ; aux pôles, l'interpolation s'arrête à la dernière
//!   rangée.
//! - Une itération est un pas de temps du modèle (semi-lagrangien) : départ x₀ = x reculé du vent sur 4 km (grand
//!   cercle) ; quatre échantillons à s = √2 σ₁ de x₀ (est, ouest, nord, sud), interpolés, moyennés ; puis le pas du
//!   rejeu avec la part de mer et la montée **de x₀ à x** (le relief se lit le long du vent seul : un échantillon de
//!   diffusion qui gravit une pente ne fait pas pleuvoir).
//! - Gauss-Seidel en place, sens de balayage alternés (déterministe : l'ordre est fixe), jusqu'à ce que l'humidité ne
//!   bouge plus de [`TOLERANCE`].

use cairn_core::globe::Globe;
use cairn_core::Portable;
use std::f64::consts::{FRAC_PI_2, PI};

use crate::altitude::AltitudeField;
use crate::humidity::{coefficients, eddy_spread, elevation_globe, HumidityConfig};
use crate::wind::WindField;

/// Le pas de la grille en degrés : 4 km à l'équateur du globe de Cairn (305,6 km × 0,75° × π / 180 = 4,0 km), le pas
/// de la remontée (`step_tiles`).
pub const CELL_DEG: f64 = 0.75;
/// L'itération s'arrête quand aucune maille ne bouge plus de cette quantité en un balayage.
pub const TOLERANCE: f64 = 1e-9;
/// Plafond du nombre de balayages (jamais atteint au réglage par défaut : mesuré dans le chantier).
pub const MAX_SWEEPS: usize = 20_000;

/// Un point d'interpolation bilinéaire : quatre mailles et leurs poids.
type Stencil = [(u32, f64); 4];

/// L'humidité du globe, à l'état stationnaire, sur la grille.
pub struct HumidityGrid {
    nlon: usize,
    nlat: usize,
    m: Vec<f64>,
    /// Balayages faits jusqu'à la tolérance (instrument).
    pub sweeps: usize,
}

/// Le point unitaire de la sphère à (latitude, longitude), en radians : la convention de `Globe::lat_lon`.
fn unit(lat: f64, lon: f64) -> [f64; 3] {
    let ((sa, ca), (so, co)) = (lat.sin_cos_p(), lon.sin_cos_p());
    [ca * co, ca * so, sa]
}

/// Est et nord locaux au point (latitude, longitude).
fn frame(lat: f64, lon: f64) -> ([f64; 3], [f64; 3]) {
    let ((sa, ca), (so, co)) = (lat.sin_cos_p(), lon.sin_cos_p());
    ([-so, co, 0.0], [-sa * co, -sa * so, ca])
}

/// Avance de `(de, dn)` (est, nord locaux, en tuiles) depuis (latitude, longitude), le long du grand cercle ; rend la
/// nouvelle (latitude, longitude).
fn advance(radius: f64, lat: f64, lon: f64, de: f64, dn: f64) -> (f64, f64) {
    let d = de.hypot_p(dn);
    if d == 0.0 {
        return (lat, lon);
    }
    let p = unit(lat, lon);
    let (e, n) = frame(lat, lon);
    let t = [(de * e[0] + dn * n[0]) / d, (de * e[1] + dn * n[1]) / d, (de * e[2] + dn * n[2]) / d];
    let (s, c) = (d / radius).sin_cos_p();
    let q = [p[0] * c + t[0] * s, p[1] * c + t[1] * s, p[2] * c + t[2] * s];
    (q[2].clamp(-1.0, 1.0).asin_p(), q[1].atan2_p(q[0]))
}

impl HumidityGrid {
    /// Calcule la grille du globe (une fois par monde).
    pub fn build(altitude: &AltitudeField, wind: &WindField, cfg: &HumidityConfig, globe: &Globe, centre: [f64; 3]) -> Self {
        let (nlon, nlat) = ((360.0 / CELL_DEG).round() as usize, (180.0 / CELL_DEG).round() as usize);
        let cell = CELL_DEG.to_radians();
        let centre_of = |i: usize, j: usize| (-FRAC_PI_2 + (j as f64 + 0.5) * cell, -PI + (i as f64 + 0.5) * cell);
        let elevation = |lat: f64, lon: f64| elevation_globe(altitude, globe, centre, globe.from_sphere(unit(lat, lon)));
        let stencil = |lat: f64, lon: f64| stencil(nlon, nlat, lat, lon);
        let s = std::f64::consts::SQRT_2 * eddy_spread(cfg, globe);
        let mixing = cfg.eddy_ratio > 0.0;
        // Par maille : les coefficients du pas (recharge e, part gardée keep) et les échantillons de l'amont.
        let mut cells: Vec<(f64, f64, Vec<Stencil>)> = Vec::with_capacity(nlon * nlat);
        for j in 0..nlat {
            for i in 0..nlon {
                let (lat, lon) = centre_of(i, j);
                let (east, poleward) = wind.east_poleward(lat.abs() / FRAC_PI_2);
                let north = if lat < 0.0 { -poleward } else { poleward };
                let (lat0, lon0) = advance(globe.radius, lat, lon, -east * cfg.step_tiles, -north * cfg.step_tiles);
                let (e, keep) = coefficients(cfg, elevation(lat0, lon0), elevation(lat, lon));
                let samples = if mixing {
                    [(s, 0.0), (-s, 0.0), (0.0, s), (0.0, -s)]
                        .iter()
                        .map(|&(de, dn)| {
                            let (la, lo) = advance(globe.radius, lat0, lon0, de, dn);
                            stencil(la, lo)
                        })
                        .collect()
                } else {
                    vec![stencil(lat0, lon0)]
                };
                cells.push((e, keep, samples));
            }
        }
        // L'état de départ : la mer pleine partout ; l'itération en sèche les terres.
        let mut m = vec![1.0; nlon * nlat];
        let mut sweeps = 0;
        while sweeps < MAX_SWEEPS {
            let mut change: f64 = 0.0;
            let (rev_j, rev_i) = (sweeps % 2 == 1, (sweeps / 2) % 2 == 1);
            for jj in 0..nlat {
                let j = if rev_j { nlat - 1 - jj } else { jj };
                for ii in 0..nlon {
                    let i = if rev_i { nlon - 1 - ii } else { ii };
                    let k = j * nlon + i;
                    let (e, keep, samples) = &cells[k];
                    let up = samples.iter().map(|st| st.iter().map(|&(c, w)| w * m[c as usize]).sum::<f64>()).sum::<f64>()
                        / samples.len() as f64;
                    let new = ((up * (1.0 - e) + e) * keep).clamp(0.0, 1.0);
                    change = change.max((new - m[k]).abs());
                    m[k] = new;
                }
            }
            sweeps += 1;
            if change < TOLERANCE {
                break;
            }
        }
        Self { nlon, nlat, m, sweeps }
    }

    /// L'humidité au point (latitude, longitude), en radians, par interpolation bilinéaire.
    pub fn at(&self, lat: f64, lon: f64) -> f64 {
        stencil(self.nlon, self.nlat, lat, lon).iter().map(|&(c, w)| w * self.m[c as usize]).sum()
    }
}

/// Les quatre mailles qui entourent le point (latitude, longitude) et leurs poids bilinéaires.
fn stencil(nlon: usize, nlat: usize, lat: f64, lon: f64) -> Stencil {
    let cell = CELL_DEG.to_radians();
    let fj = ((lat + FRAC_PI_2) / cell - 0.5).clamp(0.0, (nlat - 1) as f64);
    let fi = (lon + PI) / cell - 0.5;
    let (j0, i0) = (fj.floor().min((nlat - 2) as f64), fi.floor());
    let (b, a) = (fj - j0, fi - i0);
    let (j0, i0) = (j0 as usize, i0.rem_euclid(nlon as f64) as usize);
    let i1 = (i0 + 1) % nlon;
    let idx = |i: usize, j: usize| (j * nlon + i) as u32;
    [
        (idx(i0, j0), (1.0 - a) * (1.0 - b)),
        (idx(i1, j0), a * (1.0 - b)),
        (idx(i0, j0 + 1), (1.0 - a) * b),
        (idx(i1, j0 + 1), a * b),
    ]
}

/// **Le second compteur de la grille** (instrument, HUM-2a) : l'humidité au point (latitude, longitude) estimée par
/// `n` trajets au hasard du même schéma, sans grille. Chaque trajet recule pas à pas : départ x₀ = p reculé du vent,
/// le pas du rejeu de x₀ à p, puis un saut tiré parmi les quatre échantillons de la grille (s = √2 σ₁ vers l'est,
/// l'ouest, le nord ou le sud de x₀) ; il s'arrête après assez de pleine mer ou au plafond `steps`, et l'air part du
/// point fixe de son dernier pas. La moyenne des trajets est la solution du schéma de la grille (l'humidité est
/// affine en l'air de l'amont, l'espérance d'un saut au hasard est la moyenne des quatre échantillons), sans l'erreur
/// d'interpolation de la grille. Tirages par un générateur congruentiel fixe : hors simulation.
#[allow(clippy::too_many_arguments)]
pub fn random_walks(
    altitude: &AltitudeField,
    wind: &WindField,
    cfg: &HumidityConfig,
    globe: &Globe,
    centre: [f64; 3],
    lat: f64,
    lon: f64,
    n: usize,
) -> f64 {
    let elevation = |lat: f64, lon: f64| elevation_globe(altitude, globe, centre, globe.from_sphere(unit(lat, lon)));
    let s = std::f64::consts::SQRT_2 * eddy_spread(cfg, globe);
    let memory = (crate::humidity::SEA_MEMORY_TOLERANCE.ln() / (1.0 - cfg.ocean_evaporation).ln()).ceil() as usize;
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15 ^ lat.to_bits() ^ lon.to_bits().rotate_left(17);
    let mut total = 0.0;
    let mut coefs: Vec<(f64, f64)> = Vec::new();
    for _ in 0..n {
        coefs.clear();
        let (mut la, mut lo) = (lat, lon);
        let mut e_here = elevation(la, lo);
        let mut at_sea = 0;
        for _ in 0..cfg.steps {
            let (east, poleward) = wind.east_poleward(la.abs() / FRAC_PI_2);
            let north = if la < 0.0 { -poleward } else { poleward };
            let (la0, lo0) = advance(globe.radius, la, lo, -east * cfg.step_tiles, -north * cfg.step_tiles);
            let e0 = elevation(la0, lo0);
            coefs.push(coefficients(cfg, e0, e_here));
            at_sea = if e0 <= -crate::humidity::COAST_THICKNESS / 2.0 { at_sea + 1 } else { 0 };
            if at_sea > memory {
                break;
            }
            (la, lo) = if s > 0.0 {
                state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                let (de, dn) = [(s, 0.0), (-s, 0.0), (0.0, s), (0.0, -s)][(state >> 62) as usize];
                advance(globe.radius, la0, lo0, de, dn)
            } else {
                (la0, lo0)
            };
            e_here = elevation(la, lo);
        }
        // Rejeu de l'amont vers le point : l'air part du point fixe du dernier pas.
        let (e, keep) = *coefs.last().unwrap();
        let mut m = e * keep / (1.0 - (1.0 - e) * keep);
        for &(e, keep) in coefs.iter().rev() {
            m = (m * (1.0 - e) + e) * keep;
        }
        total += m.clamp(0.0, 1.0);
    }
    total / n as f64
}
