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
//!   rejeu avec la part de mer et la montée **de x₀ à x**.
//! - **Le mélange paie le relief** (OMB, [`HumidityConfig::eddy_pays_relief`]) : chaque échantillon arrive en x₀ en
//!   payant la montée de son saut, lue par tronçons d'au plus un pas (`step_tiles`) avec la pluie orographique du pas
//!   du vent ; l'air qui passe une crête monte, quel que soit ce qui le porte. La pluie de ces sauts s'ajoute à
//!   l'indice de pluie. Avant OMB, un échantillon qui gravissait une pente ne faisait pas pleuvoir : les sauts
//!   franchissaient les chaînes sans rien perdre.
//! - Gauss-Seidel en place, sens de balayage alternés (déterministe : l'ordre est fixe), jusqu'à ce que l'humidité ne
//!   bouge plus de [`TOLERANCE`].

use cairn_core::globe::Globe;
use cairn_core::Portable;
use std::f64::consts::{FRAC_PI_2, PI};

use crate::altitude::AltitudeField;
use crate::humidity::{coefficients, eddy_spread, elevation_globe, rain_index, vertical_efficiency, HumidityConfig};
use crate::stationary_wind::StationaryWind;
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

/// Un échantillon de l'amont : son point d'interpolation, la part de son eau qui arrive au départ du pas (la montée
/// du saut payée, OMB ; 1 sans relief ou sans mélange) et la pluie tombée en chemin, en part de son eau.
type Sample = (Stencil, f64, f64);

/// Ce que le saut de diffusion de `(lat0, lon0) + (de, dn)` à `(lat0, lon0)` laisse à l'air et fait pleuvoir (OMB) :
/// le saut est lu par `n` tronçons égaux, de l'échantillon vers le départ ; chacun paie sa montée comme le pas du vent
/// ([`crate::humidity::coefficients`], sans la pluie de base ni la recharge, qui sont du pas). Rend (part gardée, pluie
/// en part de l'eau de l'échantillon).
fn jump_cost(
    elevation: &dyn Fn(f64, f64) -> f64,
    cfg: &HumidityConfig,
    radius: f64,
    (lat0, lon0, e0): (f64, f64, f64),
    (de, dn): (f64, f64),
    n: usize,
) -> (f64, f64) {
    let (mut keep, mut rain) = (1.0, 0.0);
    let mut prev = {
        let (la, lo) = advance(radius, lat0, lon0, de, dn);
        elevation(la, lo)
    };
    for j in (0..n).rev() {
        let to = if j == 0 {
            e0
        } else {
            let t = j as f64 / n as f64;
            let (la, lo) = advance(radius, lat0, lon0, de * t, dn * t);
            elevation(la, lo)
        };
        let uplift = (to - prev.max(0.0) - cfg.orographic_threshold).max(0.0);
        let r = (cfg.orographic_rainout * uplift).min(1.0);
        rain += keep * r;
        keep *= 1.0 - r * (1.0 - cfg.land_recycling);
        prev = to;
    }
    (keep, rain)
}

/// L'humidité du globe, à l'état stationnaire, sur la grille.
pub struct HumidityGrid {
    nlon: usize,
    nlat: usize,
    m: Vec<f64>,
    /// L'indice de pluie à l'échelle de h (SUB-1) : p = h × [`rain_index`] du pas qui arrive à la maille ; les deux
    /// valeurs des pôles après les mailles, comme `m`.
    p: Vec<f64>,
    /// Balayages faits jusqu'à la tolérance (instrument).
    pub sweeps: usize,
}

/// **Le cycle de la pluie du globe** (PLU-c, `docs/domaines/monde/chantiers/PLU.md`) : l'indice de pluie p de chaque
/// moment de l'année de HUM-2b (le facteur de saison c = cos 2πt, c = 1 quand les ceintures du vent sont au plus au
/// nord ; sur la Terre, la convergence intertropicale y est de juillet à octobre), sur la grille. Entre les moments, p(c)
/// est le polynôme qui passe par eux (degré n − 1 ; la quadrature de Gauss-Tchebychev à n nœuds est exacte jusqu'au
/// degré 2n − 1 : sa moyenne sur l'année est la pluie annuelle de la grille), borné à 0. Ce que lira la simulation sur
/// le globe (J2-d), qui place c = 1 dans son calendrier.
pub struct RainCycle {
    nlon: usize,
    nlat: usize,
    c: Vec<f64>,
    p: Vec<Vec<f64>>,
}

impl RainCycle {
    /// Les octets du cycle (paquet du climat, [`crate::climate_pack`]).
    pub(crate) fn write(&self, w: &mut crate::climate_pack::Writer) {
        w.len(self.nlon);
        w.len(self.nlat);
        w.f64s(&self.c);
        w.len(self.p.len());
        self.p.iter().for_each(|p| w.f64s(p));
    }

    /// Le cycle relu de ses octets.
    pub(crate) fn read(r: &mut crate::climate_pack::Reader) -> Result<Self, crate::climate_pack::PackError> {
        let (nlon, nlat) = (r.len()?, r.len()?);
        let c = r.f64s()?;
        let n = r.len()?;
        let p: Vec<Vec<f64>> = (0..n).map(|_| r.f64s()).collect::<Result<_, _>>()?;
        if p.len() != c.len() || p.iter().any(|v| v.len() != nlon * nlat + 2) {
            return Err(crate::climate_pack::PackError::Truncated);
        }
        Ok(Self { nlon, nlat, c, p })
    }

    /// Les facteurs de saison des moments.
    pub fn nodes(&self) -> &[f64] {
        &self.c
    }

    /// L'indice de pluie du moment `k` au point (latitude, longitude), en radians, par interpolation bilinéaire.
    pub fn node_at(&self, k: usize, lat: f64, lon: f64) -> f64 {
        stencil(self.nlon, self.nlat, lat, lon).iter().map(|&(i, w)| w * self.p[k][i as usize]).sum()
    }

    /// L'indice de pluie au facteur de saison `c` (dans [−1, 1]) au point (latitude, longitude) : le polynôme de
    /// Lagrange par les moments, borné à 0. Un seul moment (sans saison) : sa pluie.
    pub fn at(&self, lat: f64, lon: f64, c: f64) -> f64 {
        let n = self.c.len();
        let mut v = 0.0;
        for k in 0..n {
            let mut l = 1.0;
            for j in 0..n {
                if j != k {
                    l *= (c - self.c[j]) / (self.c[k] - self.c[j]);
                }
            }
            v += l * self.node_at(k, lat, lon);
        }
        v.max(0.0)
    }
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
    /// Les octets de la grille (paquet du climat, [`crate::climate_pack`]).
    pub(crate) fn write(&self, w: &mut crate::climate_pack::Writer) {
        w.len(self.nlon);
        w.len(self.nlat);
        w.f64s(&self.m);
        w.f64s(&self.p);
        w.len(self.sweeps);
    }

    /// La grille relue de ses octets.
    pub(crate) fn read(r: &mut crate::climate_pack::Reader) -> Result<Self, crate::climate_pack::PackError> {
        let (nlon, nlat) = (r.len()?, r.len()?);
        let (m, p) = (r.f64s()?, r.f64s()?);
        let sweeps = r.len()?;
        if m.len() != nlon * nlat + 2 || p.len() != m.len() {
            return Err(crate::climate_pack::PackError::Truncated);
        }
        Ok(Self { nlon, nlat, m, p, sweeps })
    }

    /// Calcule la grille du globe (une fois par monde).
    /// `stationary` : le vent stationnaire du globe (VLO), ajouté au vent zonal s'il est en service.
    pub fn build(
        altitude: &AltitudeField,
        wind: &WindField,
        stationary: Option<&StationaryWind>,
        cfg: &HumidityConfig,
        globe: &Globe,
        centre: [f64; 3],
    ) -> Self {
        Self::build_with_cycle(altitude, wind, stationary, cfg, globe, centre).0
    }

    /// La grille du globe et le cycle de la pluie de ses moments (PLU-c) : la grille est la moyenne des moments, comme
    /// [`HumidityGrid::build`].
    pub fn build_with_cycle(
        altitude: &AltitudeField,
        wind: &WindField,
        stationary: Option<&StationaryWind>,
        cfg: &HumidityConfig,
        globe: &Globe,
        centre: [f64; 3],
    ) -> (Self, RainCycle) {
        let seasons = Self::build_seasons(altitude, wind, stationary, cfg, globe, centre);
        let cycle = RainCycle {
            nlon: seasons[0].1.nlon,
            nlat: seasons[0].1.nlat,
            c: seasons.iter().map(|(c, _)| *c).collect(),
            p: seasons.iter().map(|(_, g)| g.p.clone()).collect(),
        };
        if wind.season_nodes().is_empty() {
            return (seasons.into_iter().next().expect("la grille annuelle").1, cycle);
        }
        // La saison des vents (HUM-2b) : la vapeur vit 9 jours, bien moins qu'une saison ; à chaque moment de l'année
        // l'humidité est l'état stationnaire du vent de ce moment, et sa moyenne sur l'année celle de ces états.
        let mut mean: Option<Self> = None;
        let w = 1.0 / seasons.len() as f64;
        for (_, g) in seasons {
            match &mut mean {
                None => {
                    mean = Some(Self {
                        nlon: g.nlon,
                        nlat: g.nlat,
                        m: g.m.iter().map(|v| w * v).collect(),
                        p: g.p.iter().map(|v| w * v).collect(),
                        sweeps: g.sweeps,
                    })
                }
                Some(a) => {
                    a.m.iter_mut().zip(&g.m).for_each(|(x, v)| *x += w * v);
                    a.p.iter_mut().zip(&g.p).for_each(|(x, v)| *x += w * v);
                    a.sweeps += g.sweeps;
                }
            }
        }
        (mean.expect("au moins un moment de l'année"), cycle)
    }

    /// Les grilles de chaque moment de l'année (HUM-2b), avec leur facteur de saison c ([`WindField::season_nodes`],
    /// c = 1 au plus au nord) ; sans saison, la seule grille annuelle, à c = 0. [`HumidityGrid::build`] en fait la
    /// moyenne ; PLU lit leur écart (la saison des pluies).
    pub fn build_seasons(
        altitude: &AltitudeField,
        wind: &WindField,
        stationary: Option<&StationaryWind>,
        cfg: &HumidityConfig,
        globe: &Globe,
        centre: [f64; 3],
    ) -> Vec<(f64, Self)> {
        let elevation = |lat: f64, lon: f64| elevation_globe(altitude, globe, centre, globe.from_sphere(unit(lat, lon)));
        let extra = |lat: f64, lon: f64| stationary.map_or((0.0, 0.0), |s| s.at(lat, lon));
        let zonal = |lambda: f64| wind.east_poleward(lambda);
        let nodes = wind.season_nodes();
        if nodes.is_empty() {
            return vec![(0.0, Self::build_with(&elevation, &zonal, &extra, cfg, globe))];
        }
        nodes
            .iter()
            .map(|&c| (c, Self::build_season_with(&elevation, &zonal, &|lat| wind.season_latitude(lat, c), &extra, cfg, globe)))
            .collect()
    }

    /// La grille d'un relief et d'un vent donnés : `elevation(latitude, longitude)`, en radians, le vent zonal
    /// `wind(λ)` = (vers l'est, vers le pôle) à la fraction de latitude λ, et le vent qui varie avec la longitude
    /// `extra(latitude, longitude)` = (vers l'est, vers le nord), ajouté au premier (VLO ; tests : un relief et des vents
    /// posés à la main). La subsidence (SUB-2) ne lit que le vent zonal.
    pub fn build_with(
        elevation: &dyn Fn(f64, f64) -> f64,
        wind: &dyn Fn(f64) -> (f64, f64),
        extra: &dyn Fn(f64, f64) -> (f64, f64),
        cfg: &HumidityConfig,
        globe: &Globe,
    ) -> Self {
        Self::build_season_with(elevation, wind, &|lat| lat, extra, cfg, globe)
    }

    /// La grille d'un moment de l'année (HUM-2b) : en chaque maille de latitude φ, le vent zonal et la subsidence sont
    /// ceux de la latitude annuelle `season(φ)` ([`WindField::season_latitude`]), la composante méridienne orientée vers
    /// le pôle de l'hémisphère de celle-ci ; `season` = l'identité rend [`HumidityGrid::build_with`].
    pub fn build_season_with(
        elevation: &dyn Fn(f64, f64) -> f64,
        wind: &dyn Fn(f64) -> (f64, f64),
        season: &dyn Fn(f64) -> f64,
        extra: &dyn Fn(f64, f64) -> (f64, f64),
        cfg: &HumidityConfig,
        globe: &Globe,
    ) -> Self {
        let (nlon, nlat) = ((360.0 / CELL_DEG).round() as usize, (180.0 / CELL_DEG).round() as usize);
        let cell = CELL_DEG.to_radians();
        let centre_of = |i: usize, j: usize| (-FRAC_PI_2 + (j as f64 + 0.5) * cell, -PI + (i as f64 + 0.5) * cell);
        let stencil = |lat: f64, lon: f64| stencil(nlon, nlat, lat, lon);
        let s = std::f64::consts::SQRT_2 * eddy_spread(cfg, globe);
        let mixing = cfg.eddy_ratio > 0.0;
        let pays = mixing && cfg.eddy_pays_relief;
        // Les tronçons d'un saut : au plus un pas chacun (OMB).
        let pieces = if cfg.eddy_jump_pieces > 0 { cfg.eddy_jump_pieces } else { (s / cfg.step_tiles).ceil().max(1.0) as usize };
        // Par maille : les coefficients du pas (recharge e, part gardée keep), les échantillons de l'amont et l'indice
        // de pluie du pas.
        let mut cells: Vec<(f64, f64, Vec<Sample>)> = Vec::with_capacity(nlon * nlat);
        let mut index: Vec<f64> = Vec::with_capacity(nlon * nlat);
        for j in 0..nlat {
            for i in 0..nlon {
                let (lat, lon) = centre_of(i, j);
                let lat_w = season(lat);
                let (east, poleward) = wind(lat_w.abs() / FRAC_PI_2);
                let north = if lat_w < 0.0 { -poleward } else { poleward };
                let (se, sn) = extra(lat, lon);
                let (east, north) = (east + se, north + sn);
                let (lat0, lon0) = advance(globe.radius, lat, lon, -east * cfg.step_tiles, -north * cfg.step_tiles);
                let (from, to) = (elevation(lat0, lon0), elevation(lat, lon));
                let f = subsidence_at(wind, cfg, lat_w);
                let (e, keep) = coefficients(cfg, from, to, f);
                index.push(rain_index(cfg, from, to, f));
                let samples = if mixing {
                    [(s, 0.0), (-s, 0.0), (0.0, s), (0.0, -s)]
                        .iter()
                        .map(|&(de, dn)| {
                            let (la, lo) = advance(globe.radius, lat0, lon0, de, dn);
                            let (k, r) = if pays {
                                jump_cost(elevation, cfg, globe.radius, (lat0, lon0, from), (de, dn), pieces)
                            } else {
                                (1.0, 0.0)
                            };
                            (stencil(la, lo), k, r)
                        })
                        .collect()
                } else {
                    vec![(stencil(lat0, lon0), 1.0, 0.0)]
                };
                cells.push((e, keep, samples));
            }
        }
        // L'état de départ : la mer pleine partout ; l'itération en sèche les terres. Deux valeurs de plus : les pôles
        // (sud, nord), moyennes des dernières rangées, remises à jour à chaque balayage.
        let mut m = vec![1.0; nlon * nlat + 2];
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
                    let up = samples.iter().map(|(st, k, _)| k * st.iter().map(|&(c, w)| w * m[c as usize]).sum::<f64>()).sum::<f64>()
                        / samples.len() as f64;
                    let new = ((up * (1.0 - e) + e) * keep).clamp(0.0, 1.0);
                    change = change.max((new - m[k]).abs());
                    m[k] = new;
                }
            }
            set_poles(&mut m, nlon, nlat);
            sweeps += 1;
            if change < TOLERANCE {
                break;
            }
        }
        // L'indice de pluie : celui du pas, plus la pluie des sauts (OMB), à la même échelle (rapportée à la pluie de
        // base) ; nulle sans relief payé, et alors p = h × l'indice du pas au bit près.
        let mut p: Vec<f64> = m
            .iter()
            .zip(&index)
            .zip(&cells)
            .map(|((h, q), (_, _, samples))| {
                let jumps = samples.iter().map(|(st, _, r)| r * st.iter().map(|&(c, w)| w * m[c as usize]).sum::<f64>()).sum::<f64>()
                    / samples.len() as f64;
                if jumps > 0.0 && cfg.eddy_jump_rain {
                    h * q + jumps / cfg.base_rainout
                } else {
                    h * q
                }
            })
            .collect();
        p.extend([0.0, 0.0]);
        set_poles(&mut p, nlon, nlat);
        Self { nlon, nlat, m, p, sweeps }
    }

    /// Une grille remplie de valeurs données (tests).
    #[cfg(test)]
    fn from_values(nlon: usize, nlat: usize, mut m: Vec<f64>) -> Self {
        m.extend([0.0, 0.0]);
        set_poles(&mut m, nlon, nlat);
        Self { nlon, nlat, p: m.clone(), m, sweeps: 0 }
    }

    /// L'humidité au point (latitude, longitude), en radians, par interpolation bilinéaire.
    pub fn at(&self, lat: f64, lon: f64) -> f64 {
        stencil(self.nlon, self.nlat, lat, lon).iter().map(|&(c, w)| w * self.m[c as usize]).sum()
    }

    /// L'indice de pluie au point (latitude, longitude), en radians, par interpolation bilinéaire (SUB-1) : la pluie à
    /// l'échelle de h, égale à h sur terre plate ; ce que lisent les biomes du globe.
    pub fn precipitation_at(&self, lat: f64, lon: f64) -> f64 {
        stencil(self.nlon, self.nlat, lat, lon).iter().map(|&(c, w)| w * self.p[c as usize]).sum()
    }
}

/// Les valeurs des pôles (après les mailles) : la moyenne de la dernière rangée de chaque côté.
fn set_poles(m: &mut [f64], nlon: usize, nlat: usize) {
    let mean = |j: usize| m[j * nlon..(j + 1) * nlon].iter().sum::<f64>() / nlon as f64;
    let (south, north) = (mean(0), mean(nlat - 1));
    m[nlon * nlat] = south;
    m[nlon * nlat + 1] = north;
}

/// La divergence du vent de surface à la latitude `lat` (radians), en 1 / rayon : D = (1 / cos φ) ∂(v cos φ)/∂φ, v la
/// composante vers le pôle de `wind(λ)`, λ = |φ| / 90° (SUB-2). Positive, l'air diverge à la surface et descend d'en
/// haut. Différence centrée sur 10⁻⁵ rad (les centres des mailles sont à plus de 0,375° de l'équateur et des pôles).
pub(crate) fn surface_divergence(wind: &dyn Fn(f64) -> (f64, f64), lat: f64) -> f64 {
    let phi = lat.abs();
    let d = 1e-5;
    let flux = |p: f64| wind(p / FRAC_PI_2).1 * p.cos_p();
    (flux(phi + d) - flux(phi - d)) / (2.0 * d * phi.cos_p())
}

/// L'efficacité de la pluie de base à la latitude `lat` (SUB-2, PLU-b) : le mouvement vertical ω = ω_pic × D / D(30°),
/// puis [`vertical_efficiency`] (la descente, et l'ascendance si `ascent_slope` > 0). 1 sans subsidence, ou si le vent
/// ne diverge pas à 30°.
pub(crate) fn subsidence_at(wind: &dyn Fn(f64) -> (f64, f64), cfg: &HumidityConfig, lat: f64) -> f64 {
    if cfg.subsidence_omega_peak <= 0.0 {
        return 1.0;
    }
    let peak = surface_divergence(wind, 30f64.to_radians());
    if peak <= 0.0 {
        return 1.0;
    }
    vertical_efficiency(cfg.subsidence_omega_peak * surface_divergence(wind, lat) / peak, cfg.ascent_slope)
}

/// Les quatre mailles qui entourent le point (latitude, longitude) et leurs poids bilinéaires.
///
/// Au-delà de la dernière rangée (une demi-maille jusqu'au pôle), la **calotte** : la dernière rangée interpolée en
/// longitude, fondue vers la valeur du pôle (la moyenne de cette rangée, rangée après la grille) à mesure qu'on
/// approche du pôle ; sans elle, la valeur sautait au pôle d'une longitude à l'autre (banc `cibles`, 2,8·10⁻³).
fn stencil(nlon: usize, nlat: usize, lat: f64, lon: f64) -> Stencil {
    let cell = CELL_DEG.to_radians();
    let raw = (lat + FRAC_PI_2) / cell - 0.5;
    let fi = (lon + PI) / cell - 0.5;
    let i0f = fi.floor();
    let a = fi - i0f;
    let i0 = i0f.rem_euclid(nlon as f64) as usize;
    let i1 = (i0 + 1) % nlon;
    let idx = |i: usize, j: usize| (j * nlon + i) as u32;
    let top = (nlat - 1) as f64;
    if raw < 0.0 || raw > top {
        // La calotte : t va de 0 sur la dernière rangée à 1 au pôle (une demi-maille plus loin).
        let (row, pole, t) = if raw < 0.0 { (0, nlon * nlat, (-raw / 0.5).min(1.0)) } else { (nlat - 1, nlon * nlat + 1, ((raw - top) / 0.5).min(1.0)) };
        return [(idx(i0, row), (1.0 - t) * (1.0 - a)), (idx(i1, row), (1.0 - t) * a), (pole as u32, t), (pole as u32, 0.0)];
    }
    let fj = raw;
    let j0 = fj.floor().min((nlat - 2) as f64);
    let b = fj - j0;
    let j0 = j0 as usize;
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
    let memory = (crate::humidity::SEA_MEMORY_TOLERANCE.ln_p() / (1.0 - cfg.ocean_evaporation).ln_p()).ceil() as usize;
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
            coefs.push(coefficients(cfg, e0, e_here, subsidence_at(&|l| wind.east_poleward(l), cfg, la)));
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

#[cfg(test)]
mod tests {
    use cairn_core::Portable;
    use super::{HumidityGrid, CELL_DEG};
    use crate::humidity::{eddy_spread, globe_config, HumidityConfig, EARTH_RADIUS_KM};
    use crate::wind::{WindConfig, WindField};
    use cairn_core::globe::Globe;
    use std::f64::consts::{FRAC_PI_2, PI, SQRT_2};

    /// La configuration de l'humidité du globe de Cairn au réglage par défaut (équivalence d'échelle de SEC).
    fn cfg_cairn() -> HumidityConfig {
        let v = WindField::new(WindConfig::default()).mean_magnitude();
        globe_config(&HumidityConfig::default(), &Globe::CAIRN, v)
    }

    /// SUB-1 : les biomes du globe lisent la pluie, à l'échelle de h. Mer à l'ouest du méridien 0, terre plate sur
    /// 40 km, puis une rampe au vent qui monte de 0,03 (120 m) par 4 km ; vent d'est uniforme de 1, sans mélange. Sur
    /// terre plate, l'indice de pluie vaut h au bit près ; sur la rampe, h × (1 + `orographic_rainout` × (montée du pas
    /// − seuil) / `base_rainout`) : 1 + 2,5 × 0,02 / 0,057 ≈ 1,88 au globe de Cairn. Lu au centre d'une maille (à 0,375°
    /// de latitude), à 10⁻³ près sur l'excès. Tant que les biomes lisent h, l'indice vaut h partout : 1 sur la rampe.
    #[test]
    fn la_pluie_d_une_pente_au_vent_s_ajoute_a_celle_de_la_plaine() {
        let g = Globe::CAIRN;
        let v = WindField::new(WindConfig::default()).mean_magnitude();
        let cfg = globe_config(&HumidityConfig { eddy_ratio: 0.0, ..HumidityConfig::default() }, &g, v);
        let km = |lon: f64| lon * g.radius * 2e-3; // radians de longitude à l'équateur → km
        let relief = |lon: f64| if lon < 0.0 { -0.5 } else { 0.1 + 0.03 * ((km(lon) - 40.0).max(0.0) / 4.0) };
        let grille = HumidityGrid::build_with(&|_lat, lon| relief(lon), &|_| (1.0, 0.0), &|_, _| (0.0, 0.0), &cfg, &g);
        let cell = CELL_DEG.to_radians();
        let centre = |i: usize| (0.5 * cell, -PI + (i as f64 + 0.5) * cell);
        // Une maille de la plaine (vers 20 km de la côte) et une de la rampe (vers 80 km).
        let i0 = (PI / cell) as usize;
        let (plaine, rampe) = (centre(i0 + 5), centre(i0 + 20));
        let (hp, pp) = (grille.at(plaine.0, plaine.1), grille.precipitation_at(plaine.0, plaine.1));
        assert!(hp > 0.05 && pp.to_bits() == hp.to_bits(), "plaine : h = {hp}, indice = {pp}");
        let (hr, pr) = (grille.at(rampe.0, rampe.1), grille.precipitation_at(rampe.0, rampe.1));
        let montee = 0.03 * 4.0 / 4.0; // la montée d'un pas de 4 km sur la rampe
        let attendu = 1.0 + cfg.orographic_rainout * (montee - cfg.orographic_threshold) / cfg.base_rainout;
        assert!(
            hr > 0.01 && ((pr / hr - 1.0) / (attendu - 1.0) - 1.0).abs() < 1e-3,
            "rampe : h = {hr:.4}, indice = {pr:.4} : rapport {:.4}, attendu {attendu:.4}",
            pr / hr
        );
    }

    /// SUB-2 : sous la subsidence, la pluie de base n'a que l'efficacité f(ω). Terre plate et basse (20 m, sous le seuil
    /// orographique : depuis OMB, les sauts du mélange partis de la mer paieraient la hauteur d'une côte de 400 m) partout à l'est du méridien 0,
    /// mer à l'ouest, vent par défaut (alizés, vents d'ouest : le vent de surface diverge le plus à 30°, où il est calme ;
    /// le mélange y porte l'air de la mer), ω_pic = 14 hPa/j : à 30° (centre de maille, 29,625°, à 10 km de la côte),
    /// p / h = f(14) = 1 − 0,030 × 14 = 0,58, à 1 % près (la divergence n'y est qu'à 0,5 % de son pic). Sans
    /// subsidence, p = h sur terre plate : 1.
    #[test]
    fn sous_la_subsidence_la_pluie_de_base_perd_son_efficacite() {
        let g = Globe::CAIRN;
        let vent = WindField::new(WindConfig::default());
        let v = vent.mean_magnitude();
        let cfg = globe_config(&HumidityConfig { subsidence_omega_peak: 14.0, ..HumidityConfig::default() }, &g, v);
        let grille = HumidityGrid::build_with(&|_lat, lon| if lon < 0.0 { -0.5 } else { 0.005 }, &|l| vent.east_poleward(l), &|_, _| (0.0, 0.0), &cfg, &g);
        let cell = CELL_DEG.to_radians();
        let (lat, lon) = (-FRAC_PI_2 + ((FRAC_PI_2 + 30f64.to_radians()) / cell).floor() * cell + 0.5 * cell, 2.5 * cell);
        let (h, p) = (grille.at(lat, lon), grille.precipitation_at(lat, lon));
        let attendu = crate::humidity::subsidence_efficiency(14.0);
        assert!(h > 0.01 && (p / h / attendu - 1.0).abs() < 0.01, "à {:.3}° : h = {h:.4}, p = {p:.4}, p / h = {:.4}, attendu {attendu:.3}", lat.to_degrees(), p / h);
    }

    /// PLU-b : sous l'air qui monte, la pluie de base gagne en efficacité. Même terre que le test de la subsidence, à
    /// l'équateur (centre de maille, 0,375°), où le vent de surface converge le plus : ω = − 14 × D(0,375°) / D(30°)
    /// = − 14,0 hPa/j (ω_pic = 14), p / h = 1 + 0,016 × 14,0 = 1,224, à 1 % près. Sans ascendance (SUB-2), 1.
    #[test]
    fn sous_l_ascendance_la_pluie_de_base_gagne_en_efficacite() {
        let g = Globe::CAIRN;
        let vent = WindField::new(WindConfig::default());
        let v = vent.mean_magnitude();
        let cfg = globe_config(
            &HumidityConfig { subsidence_omega_peak: 14.0, ascent_slope: 0.016, ..HumidityConfig::default() },
            &g,
            v,
        );
        let grille = HumidityGrid::build_with(&|_lat, lon| if lon < 0.0 { -0.5 } else { 0.005 }, &|l| vent.east_poleward(l), &|_, _| (0.0, 0.0), &cfg, &g);
        let cell = CELL_DEG.to_radians();
        let (lat, lon) = (-FRAC_PI_2 + (FRAC_PI_2 / cell).floor() * cell + 0.5 * cell, 2.5 * cell);
        let (h, p) = (grille.at(lat, lon), grille.precipitation_at(lat, lon));
        let peak = super::surface_divergence(&|l| vent.east_poleward(l), 30f64.to_radians());
        let omega = 14.0 * super::surface_divergence(&|l| vent.east_poleward(l), lat) / peak;
        let attendu = 1.0 - 0.016 * omega;
        assert!(omega < -13.0, "ω = {omega:.2} hPa/j à {:.3}°", lat.to_degrees());
        assert!(h > 0.01 && (p / h / attendu - 1.0).abs() < 0.01, "à {:.3}° : h = {h:.4}, p = {p:.4}, p / h = {:.4}, attendu {attendu:.3}", lat.to_degrees(), p / h);
    }

    /// SEC : le mélange par pas ne dépend pas de la pluie de base. Le pas garde sa longueur (4 km au vent de 1) ; sa
    /// durée est fixée par le vent, et σ₁ = √(2 D Δt) × s avec elle : ramener la pluie de base à la taille de la
    /// planète (λρ) ne change pas l'étalement d'un pas. σ₁ au globe de Cairn : 6,4 km (HUM-2a) aux trois valeurs de
    /// la fourchette et au statu quo. Avant la correction, σ₁ ∝ √`base_rainout` : 15,3 km à λρ = 1 600 km.
    #[test]
    fn le_melange_par_pas_ne_depend_pas_de_la_pluie_de_base() {
        let g = Globe::CAIRN;
        let v = WindField::new(WindConfig::default()).mean_magnitude();
        let sigma = |l: f64| eddy_spread(&globe_config(&HumidityConfig { recycling_length_km: l, ..HumidityConfig::default() }, &g, v), &g);
        let base = sigma(0.0);
        for l in [500.0, 1600.0, 5000.0] {
            let s = sigma(l);
            assert!((s / base - 1.0).abs() < 1e-12, "λρ = {l} km : σ₁ = {:.2} km, statu quo {:.2} km", s * 2e-3, base * 2e-3);
        }
    }

    /// SEC : les terres sèchent sur la longueur de recyclage de la Terre ramenée au globe. Sans mélange, vent d'est
    /// uniforme de 1, mer à l'ouest du méridien 0, terre plate à l'est : l'air garde 1 − (1 − ρ) × `base_rainout` de son
    /// eau par pas de 4 km, et décroît comme exp(−x / L), avec, par l'équivalence d'échelle,
    /// L = λρ_Terre × (u_vapeur / u_λρ) × s × ρ / (1 − ρ) × |v| / v̄ (s = R / R_Terre, v̄ = 0,715 ; EAU-b2 : λρ = 3 392 km
    /// mesurée à 3,32 m/s, la vapeur du globe à 5,47) : **≈ 700 km** au globe de Cairn (SEC, λρ = 1 600 km lue au v̄ de la
    /// sphère : 199 km). Mesuré à l'équateur entre 30 et 30 + L km de la côte (à l'équateur, le pas tombe juste sur une
    /// maille : pas de diffusion numérique le long du vent) : le rapport vaut e⁻¹ à 5 % près. Avant SEC, la pluie de
    /// base du plan (0,01) donnait L = 1 143 km : un rapport de 0,84.
    #[test]
    fn les_terres_sechent_sur_la_longueur_du_recyclage_ramenee_au_globe() {
        let g = Globe::CAIRN;
        let v = WindField::new(WindConfig::default()).mean_magnitude();
        let brut = HumidityConfig { eddy_ratio: 0.0, ..HumidityConfig::default() };
        let cfg = globe_config(&brut, &g, v);
        let terre = |_lat: f64, lon: f64| if lon < 0.0 { -0.5 } else { 0.1 };
        let grille = HumidityGrid::build_with(&terre, &|_| (1.0, 0.0), &|_, _| (0.0, 0.0), &cfg, &g);
        let rho = brut.land_recycling;
        // EAU-b2 : λρ vaut à la vitesse où elle est mesurée ; la vapeur du globe va à `vapour_speed`.
        let vitesse = if brut.recycling_speed > 0.0 { brut.vapour_speed / brut.recycling_speed } else { 1.0 };
        let l = brut.recycling_length_km * vitesse * (g.radius * 2e-3 / EARTH_RADIUS_KM) * rho / (1.0 - rho) / v;
        let km = |d: f64| d / 2e-3 / g.radius; // km → radians de longitude à l'équateur
        let (a, b) = (grille.at(0.0, km(30.0)), grille.at(0.0, km(30.0 + l)));
        let rapport = b / a;
        assert!(
            a > 0.05 && (rapport / (-1.0f64).exp_p() - 1.0).abs() < 0.05,
            "L attendu {l:.1} km ; humidité à 30 km {a:.4}, à 30 + L km {b:.4} : rapport {rapport:.3}, attendu {:.3}",
            (-1.0f64).exp_p()
        );
    }

    /// VLO : le vent qui varie avec la longitude porte l'air comme le vent zonal. Mer au sud de l'équateur, terre plate
    /// au nord, vent zonal nul, sans mélange ; un vent ajouté (`extra`) de 0,5 vers le nord. Sur terre, chaque pas
    /// (0,5 × 4 km) l'air garde `keep` = 1 − (1 − ρ) × `base_rainout` de son eau : de 20 km à 20 + L km de la côte, h
    /// est divisé par keep^(L / 2 km), à 2 % près. Sans le vent ajouté, l'air immobile au-dessus des terres n'a jamais
    /// vu la mer : 0.
    #[test]
    fn le_vent_ajoute_porte_l_air_de_la_mer() {
        let g = Globe::CAIRN;
        let cfg = HumidityConfig { eddy_ratio: 0.0, ..cfg_cairn() };
        let terre = |lat: f64, _lon: f64| if lat < 0.0 { -0.5 } else { 0.005 };
        let grille = HumidityGrid::build_with(&terre, &|_| (0.0, 0.0), &|_, _| (0.0, 0.5), &cfg, &g);
        let keep = 1.0 - (1.0 - cfg.land_recycling) * cfg.base_rainout;
        let km = |d: f64| d / 2e-3 / g.radius; // km → radians de latitude
        let (d1, l) = (20.0, 40.0);
        let (a, b) = (grille.at(km(d1), 0.3), grille.at(km(d1 + l), 0.3));
        let attendu = keep.powf_p(l / (0.5 * cfg.step_tiles * 2e-3));
        assert!(a > 0.3 && (b / a / attendu - 1.0).abs() < 0.02, "h({d1} km) = {a:.4}, h({} km) = {b:.4} : rapport {:.4}, attendu {attendu:.4}", d1 + l, b / a);
    }

    /// HUM-2a : le mélange porte l'eau de la mer dans les terres sur la longueur d'une diffusion. Air calme, mer à
    /// l'ouest du méridien 0, terre plate à l'est : sur terre, chaque pas l'air garde `keep` = 1 − (1 − ρ) ×
    /// `base_rainout` de son eau et prend la moyenne des quatre échantillons à s = √2 σ₁ ; l'état stationnaire décroît
    /// vers l'intérieur comme exp(−x / L), avec keep × (cosh(s / L) + 1) / 2 = 1 : L ≈ 32 km au globe de Cairn
    /// (r = 0,40, λρ = 1 600 km ; 76 km à la pluie de base du plan, avant SEC).
    /// Mesuré à l'équateur entre 20 et 20 + L km de la côte : le rapport vaut e⁻¹ à 10 % près. Sans le mélange, l'air immobile au-dessus des terres n'a jamais vu la mer : 0.
    #[test]
    fn le_melange_porte_la_mer_dans_les_terres_sur_la_longueur_d_une_diffusion() {
        let (g, cfg) = (Globe::CAIRN, cfg_cairn());
        let terre = |_lat: f64, lon: f64| if lon < 0.0 { -0.5 } else { 0.1 };
        let grille = HumidityGrid::build_with(&terre, &|_| (0.0, 0.0), &|_, _| (0.0, 0.0), &cfg, &g);
        let keep = 1.0 - (1.0 - cfg.land_recycling) * cfg.base_rainout;
        let s = SQRT_2 * eddy_spread(&cfg, &g);
        let c: f64 = 2.0 / keep - 1.0;
        let l = s / (c + (c * c - 1.0).sqrt()).ln_p(); // acosh(c)
        let km = |d: f64| d / 2e-3 / g.radius; // km → radians de longitude à l'équateur
        let (a, b) = (grille.at(0.0, km(20.0)), grille.at(0.0, km(20.0 + l * 2e-3)));
        let rapport = b / a;
        assert!(
            a > 0.05 && (rapport / (-1.0f64).exp_p() - 1.0).abs() < 0.10,
            "L = {:.1} km ; humidité à 20 km {a:.4}, à 20 + L km {b:.4} : rapport {rapport:.3}, attendu {:.3}",
            l * 2e-3,
            (-1.0f64).exp_p()
        );
    }

    /// OMB : le mélange paie la crête qu'il franchit. Air calme (le vent ne porte rien : seul le mélange amène l'eau de
    /// la mer), mer à l'ouest du méridien 0, terre plate (0,1) à l'est, et une crête triangulaire de 0,5 (2 000 m) entre
    /// 10 et 22 km de la côte. Derrière, à 34 km, l'humidité rapportée à celle de la même terre sans crête : l'air qui
    /// passe a monté de 0,5 au moins une fois, soit, par tronçons d'au plus 4 km, une part gardée de ≈ 0,65 pour une
    /// traversée sans retour (moins avec les allers-retours sur les flancs) : le rapport est sous 0,75. Tant que les
    /// sauts du mélange ne paient pas, la crête est transparente à l'air calme : rapport 1.
    #[test]
    fn le_melange_paie_la_crete_qu_il_franchit() {
        let (g, cfg) = (Globe::CAIRN, cfg_cairn());
        assert!(cfg.eddy_pays_relief);
        let km = |lon: f64| lon * g.radius * 2e-3; // radians de longitude à l'équateur → km
        let plat = |_lat: f64, lon: f64| if lon < 0.0 { -0.5 } else { 0.1 };
        let crete = |_lat: f64, lon: f64| {
            if lon < 0.0 {
                -0.5
            } else {
                0.1 + 0.5 * (1.0 - (km(lon) - 16.0).abs() / 6.0).max(0.0)
            }
        };
        let (a, b) = (HumidityGrid::build_with(&plat, &|_| (0.0, 0.0), &|_, _| (0.0, 0.0), &cfg, &g), HumidityGrid::build_with(&crete, &|_| (0.0, 0.0), &|_, _| (0.0, 0.0), &cfg, &g));
        let x = 34.0 / 2e-3 / g.radius;
        let (ha, hb) = (a.at(0.0, x), b.at(0.0, x));
        let rapport = hb / ha;
        println!("à 34 km : sans crête {ha:.4}, derrière la crête {hb:.4} : rapport {rapport:.3}");
        assert!(ha > 0.05 && rapport < 0.75, "à 34 km : sans crête {ha:.4}, derrière la crête {hb:.4} : rapport {rapport:.3}");
    }

    /// HUM-2a : l'humidité de la grille est continue en passant le pôle. Une grille remplie d'un champ lisse,
    /// 0,5 + 0,4 x (x = cos lat cos lon), lue le long du méridien 0 puis 180 à travers le pôle nord : aucun écart d'un
    /// pas de 10⁻⁶ rad (0,3 m ; la pente du champ y vaut 4·10⁻⁷) au suivant ne dépasse 10⁻⁵. Tant que l'interpolation s'arrête à la dernière rangée, la
    /// valeur saute au pôle de la longitude 0 à la longitude 180 (≈ 5·10⁻³ ici ; banc `cibles` : 2,8·10⁻³ au pôle).
    #[test]
    fn l_humidite_de_la_grille_est_continue_au_pole() {
        let (nlon, nlat) = ((360.0 / CELL_DEG).round() as usize, (180.0 / CELL_DEG).round() as usize);
        let cell = CELL_DEG.to_radians();
        let m = (0..nlat)
            .flat_map(|j| (0..nlon).map(move |i| (j, i)))
            .map(|(j, i)| {
                let (lat, lon) = (-FRAC_PI_2 + (j as f64 + 0.5) * cell, -PI + (i as f64 + 0.5) * cell);
                0.5 + 0.4 * lat.cos_p() * lon.cos_p()
            })
            .collect();
        let g = HumidityGrid::from_values(nlon, nlat, m);
        // De 89,5° sur le méridien 0 à 89,5° sur le méridien 180, par le pôle.
        let d = 1e-6;
        let mut prev = g.at(FRAC_PI_2 - 0.5f64.to_radians(), 0.0);
        let mut t = FRAC_PI_2 - 0.5f64.to_radians() + d;
        let mut pire: f64 = 0.0;
        while t < FRAC_PI_2 + 0.5f64.to_radians() {
            let (lat, lon) = if t <= FRAC_PI_2 { (t, 0.0) } else { (PI - t, PI - 1e-12) };
            let v = g.at(lat, lon);
            pire = pire.max((v - prev).abs());
            prev = v;
            t += d;
        }
        assert!(pire < 1e-5, "plus grand écart d'un pas au suivant : {pire:.2e}");
    }
}
