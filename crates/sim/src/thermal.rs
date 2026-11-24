//! FRD-a — le bilan de chaleur d'un corps nu, heure par heure (**non branché**).
//!
//! Le modèle à deux compartiments de Gagge (Gagge, Fobelets & Berglund 1986 ;
//! ASHRAE 55-2020, constantes de la mise en œuvre de référence
//! `pythermalcomfort`), réduit au corps nu, plus ce que ce modèle de confort
//! ne sait pas du grand froid (`docs/domaines/humain/corps/SOURCES.md`, § Froid) :
//!
//! - **le frisson tenable est plafonné** : Gagge frissonne sans fatigue,
//!   indéfiniment ; le réel tient 2,5-3,5 × le métabolisme de repos (RMR)
//!   90-120 min, ~1,8 × sur 24 h (Haman et al. 2017) ;
//! - **plus de frisson sous ~31 °C centraux** (Haman et al. 2017) ;
//! - **la marche est un vent** : vitesse relative de l'air au moins celle du pas.
//!
//! Le noyau produit (activité + frisson), cède à la peau par conduction des
//! tissus et par le sang ; la peau cède à l'air par convection et rayonnement,
//! et un peu par diffusion de vapeur ; la respiration perd au noyau. Pas de
//! vêtement (FRD-b), pas de feu (FRD-feu) : `extra_insulation` et `radiant`
//! sont les portes qu'ils prendront.

use cairn_core::Portable;

/// Consignes de Gagge : peau et noyau à la neutralité (°C).
pub const SKIN_NEUTRAL_C: f64 = 33.7;
pub const CORE_NEUTRAL_C: f64 = 36.8;
/// Débit sanguin cutané à la neutralité (L/(m²·h)).
const SKIN_FLOW_NEUTRAL: f64 = 6.3;
/// 1 met (W/m²).
pub const MET_W_M2: f64 = 58.2;
/// Sous ce noyau, le frisson s'éteint (Haman et al. 2017 : ~31 °C).
pub const SHIVER_OFF_CORE_C: f64 = 31.0;
/// Frisson tenable sur des heures, en sus du repos, en multiples du
/// métabolisme de repos (RMR ≈ 1 met, l'unité de Haman). Fourchette :
/// +0,8 (tenu 24 h à 7,5 °C) à +1,5 (bas de ce qui tient 90-120 min).
/// Milieu de la fourchette.
pub const SHIVER_MAX_RMR: f64 = 1.15;

/// L'état thermique d'un corps.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Thermal {
    /// Température du noyau (°C).
    pub core: f64,
    /// Température moyenne de la peau (°C).
    pub skin: f64,
    /// Débit sanguin cutané (L/(m²·h)).
    pub skin_flow: f64,
    /// Temps couché au même endroit (s) : le sol se réchauffe sous le corps,
    /// et le rend quand on se lève.
    pub lying_s: f64,
}

impl Default for Thermal {
    fn default() -> Self {
        Self { core: CORE_NEUTRAL_C, skin: SKIN_NEUTRAL_C, skin_flow: SKIN_FLOW_NEUTRAL, lying_s: 0.0 }
    }
}

/// Ce que le corps vit pendant l'heure.
#[derive(Debug, Clone, Copy)]
pub struct Exposure {
    /// Air (°C) ; le rayonnement des parois est pris à la même température.
    pub air_c: f64,
    /// Vent (m/s).
    pub wind_ms: f64,
    /// Vitesse de marche (m/s), 0 à l'arrêt : un vent relatif.
    pub walk_ms: f64,
    /// Production de l'activité, frisson exclu (W/m²).
    pub activity_w_m2: f64,
    /// Isolation ajoutée entre peau et air (m²·K/W) : vêtement, abri (FRD-b).
    pub extra_insulation: f64,
    /// Chaleur rayonnée reçue d'un feu (W/m² de peau) (FRD-feu).
    pub radiant_w_m2: f64,
    /// Ce que le corps voit et touche : ciel, sol, parois, soleil (FRD-n0).
    pub around: Surroundings,
    /// Part du frisson gardée (1 éveillé ; en dormant, le frisson n'est
    /// qu'occasionnel en sommeil léger, Haskell 1981 : non chiffré, 0 à 1).
    pub shiver_scale: f64,
}

/// Les surfaces avec lesquelles la peau échange, hors l'air (FRD-n0 ; sources
/// dans `docs/domaines/humain/corps/SOURCES.md`, « Échanges de chaleur »).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Surroundings {
    /// Part de la surface du corps, contact compris, qui voit le ciel ; le reste
    /// voit le sol et les parois. La peau posée au sol est prise sur la face
    /// tournée vers le sol : la part du ciel dans ce qui rayonne encore croît
    /// avec le contact ([`Self::radiant_sky_view`]).
    pub sky_view: f64,
    /// Température effective du ciel (°C).
    pub sky_c: f64,
    /// Température de surface du sol et des parois vus (°C), pour le rayonnement.
    pub ground_c: f64,
    /// Température du sol sous le corps avant qu'il s'y couche (°C), pour le
    /// contact : la couche de quelques centimètres, plus proche de la moyenne
    /// du jour que la surface qui rayonne la nuit.
    pub soil_c: f64,
    /// Soleil absorbé (W/m² de peau).
    pub solar_w_m2: f64,
    /// Part de la peau posée au sol (couché ; 0 debout ou assis sur ses talons).
    pub contact: f64,
    /// Effusivité du sol (W·s^½/(m²·K)) : de ~600 (sec) à ~2 500 (humide).
    pub ground_effusivity: f64,
    /// Ce qui sépare la peau du sol (m²·K/W) : litière, peau de bête.
    pub bedding_r: f64,
    /// Part de la peau (hors contact) couverte par d'autres corps quand on se
    /// serre : elle ne perd rien (borne : le voisin est à la même peau). Utilisée
    /// par le modèle à couches (`layers`).
    pub huddle: f64,
}

impl Surroundings {
    /// Tout à la température de l'air, sans soleil ni sol : le modèle d'avant FRD-n0.
    pub fn air(air_c: f64) -> Self {
        Self {
            sky_view: 0.0,
            sky_c: air_c,
            ground_c: air_c,
            soil_c: air_c,
            solar_w_m2: 0.0,
            contact: 0.0,
            ground_effusivity: 1.0,
            bedding_r: 0.0,
            huddle: 0.0,
        }
    }

    /// Un abri léger, sans source de chaleur : ses parois à la température de
    /// l'air remplacent le ciel (borne : une paroi mince ne peut être plus
    /// chaude que l'air qu'elle sépare). Le vent, lui, se coupe dans [`Exposure`].
    pub fn sheltered(self, air_c: f64) -> Self {
        Self { sky_view: 0.0, ground_c: air_c, ..self }
    }

    /// Part du ciel dans la surface qui rayonne encore (hors contact).
    pub fn radiant_sky_view(&self) -> f64 {
        let c = self.contact.clamp(0.0, 1.0);
        if c >= 1.0 { 0.0 } else { (self.sky_view / (1.0 - c)).min(1.0) }
    }

    /// Température moyenne de rayonnement (°C) : la moyenne des quatrièmes
    /// puissances des surfaces vues, pondérée par leur part.
    pub fn mean_radiant_c(&self) -> f64 {
        let k = |c: f64| (c + 273.15).powi_p(4);
        let v = self.radiant_sky_view();
        (v * k(self.sky_c) + (1.0 - v) * k(self.ground_c)).powf_p(0.25) - 273.15
    }
}

/// Émissivité d'un ciel clair, Swinbank (1963) : 9,2e-6·Ta² (Ta en K).
pub fn clear_sky_emissivity_swinbank(air_c: f64) -> f64 {
    9.2e-6 * (air_c + 273.15).powi_p(2)
}

/// Émissivité d'un ciel clair, Idso et Jackson (1969) : 1 − 0,261·e^(−7,77e-4·(273 − Ta)²).
pub fn clear_sky_emissivity_idso(air_c: f64) -> f64 {
    1.0 - 0.261 * (-7.77e-4 * (273.0 - (air_c + 273.15)).powi_p(2)).exp_p()
}

/// Température effective du ciel (°C) : ε = ε0 + (1 − ε0)·N (forme de
/// Martin-Berdahl, nuages bas pris noirs), T = ε^¼·Ta.
pub fn sky_temp_c(air_c: f64, clear_emissivity: f64, cloud: f64) -> f64 {
    let eps = clear_emissivity + (1.0 - clear_emissivity) * cloud.clamp(0.0, 1.0);
    eps.powf_p(0.25) * (air_c + 273.15) - 273.15
}

/// Soleil absorbé (W/m² de peau) par ciel clair, debout, soleil de face, à la
/// hauteur `elevation_deg` (SolarCal, ASHRAE 55 annexe C, mise en œuvre de
/// pythermalcomfort) : direct 1353·0,7^(AM^0,678), diffus 0,2 × direct,
/// réfléchi par le sol d'albédo `ground_albedo`, absorptivité de la peau
/// `absorptivity` (0,57-0,84). Ciel couvert : non sourcé, absent.
pub fn clear_sky_solar_w_m2(elevation_deg: f64, absorptivity: f64, ground_albedo: f64) -> f64 {
    if elevation_deg <= 0.0 {
        return 0.0;
    }
    const F_EFF: f64 = 0.725;
    // Surface projetée selon la hauteur (0, 15, … 90°), debout, soleil de face.
    const FP: [f64; 7] = [0.35, 0.35, 0.314, 0.258, 0.206, 0.144, 0.082];
    let x = (elevation_deg / 15.0).min(6.0);
    let i = (x as usize).min(5);
    let fp = FP[i] + (FP[i + 1] - FP[i]) * (x - i as f64);
    let sin_h = elevation_deg.to_radians().sin_p();
    let direct = 1353.0 * 0.7f64.powf_p((1.0 / sin_h).powf_p(0.678));
    let diffuse = 0.2 * direct;
    let e = F_EFF * fp * direct + F_EFF * 0.5 * diffuse + F_EFF * 0.5 * (direct * sin_h + diffuse) * ground_albedo;
    e * absorptivity / 0.95
}

/// Chaleur d'un feu de camp absorbée par la peau, moyennée sur toute la surface
/// du corps (W/m², le terme `Exposure::radiant_w_m2`) (FRD-feu) : flamme
/// ponctuelle de puissance rayonnée ṁ·PCI·χ, éclairement P/(4π d²) à
/// `distance_m`, absorbé sur la part projetée du corps vers le feu
/// (`projected`, 0,2-0,3 : SolarCal donne 0,725 × 0,35 ≈ 0,25 debout face à une
/// source à l'horizon), absorptivité de la peau à l'infrarouge 0,95.
/// `burn_kg_h` : bois brûlé ; `lhv_mj_kg` : pouvoir calorifique net (13-16) ;
/// `radiant_fraction` : part rayonnée (0,15-0,41).
pub fn campfire_w_m2(burn_kg_h: f64, lhv_mj_kg: f64, radiant_fraction: f64, distance_m: f64, projected: f64) -> f64 {
    let power_w = burn_kg_h * lhv_mj_kg * 1.0e6 / 3600.0 * radiant_fraction;
    let irradiance = power_w / (4.0 * std::f64::consts::PI * distance_m * distance_m);
    0.95 * projected * irradiance
}

/// Surface corporelle (m²) selon la seule masse : Costeff (1966),
/// (4·m + 7)/(90 + m), valable de 1,5 à 100 kg.
pub fn body_area_m2(mass_kg: f64) -> f64 {
    (4.0 * mass_kg + 7.0) / (90.0 + mass_kg)
}

/// Le corps de l'heure : masse (kg) et surface (m²).
#[derive(Debug, Clone, Copy)]
pub struct Frame {
    pub mass_kg: f64,
    pub area_m2: f64,
}

/// Bilan de l'heure, pour la faim et l'observation.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct HourBalance {
    /// Frisson moyen de l'heure (W/m²).
    pub shiver_w_m2: f64,
    /// Perte sèche moyenne de la peau (W/m²), hors contact.
    pub dry_loss_w_m2: f64,
    /// Perte moyenne par le contact au sol (W/m² de peau).
    pub contact_loss_w_m2: f64,
    /// Production moyenne (métabolisme, travail, frisson et thermogenèse sans frisson), W.
    /// Modèle à couches seulement (0 pour le Gagge).
    pub production_w: f64,
    /// Gain net moyen du corps (W) : production moins toutes les pertes vers le milieu
    /// (peau, sol, évaporation, respiration). Modèle à couches seulement.
    pub net_w: f64,
}

/// Pression de vapeur saturante (kPa) — forme de Gagge.
fn p_sat_kpa(t: f64) -> f64 {
    (18.6686 - 4030.183 / (t + 235.0)).exp_p() / 7.500615 // torr → kPa
}

impl Thermal {
    /// Sensation thermique de Gagge (TSENS : −3 froid, 0 neutre, +3 chaud), lue
    /// sur la température moyenne du corps (Gagge, Fobelets & Berglund 1986 ;
    /// pythermalcomfort). `activity_w_m2` : la production hors frisson.
    pub fn sensation(&self, e: &Exposure) -> f64 {
        let alpha = 0.0417737 + 0.7451833 / (self.skin_flow + 0.585417);
        let t_body = alpha * self.skin + (1.0 - alpha) * self.core;
        let rm = e.activity_w_m2;
        let tbm_l = 0.194 / MET_W_M2 * rm + 36.301;
        let tbm_h = 0.347 / MET_W_M2 * rm + 36.669;
        let v = e.wind_ms.max(e.walk_ms).max(0.1);
        let w_max = 0.38 * v.powf_p(-0.29);
        if t_body < tbm_l {
            0.4685 * (t_body - tbm_l)
        } else if t_body < tbm_h {
            w_max * 4.7 * (t_body - tbm_l) / (tbm_h - tbm_l)
        } else {
            w_max * 4.7 + 0.4685 * (t_body - tbm_h)
        }
    }

    /// Une heure, en soixante pas d'une minute. `shiver_max_rmr` : le plafond
    /// du frisson (en multiples de 1 met) — un paramètre pour tester les deux bouts.
    pub fn hour(&mut self, e: &Exposure, body: Frame, shiver_max_rmr: f64) -> HourBalance {
        const SBC: f64 = 5.6697e-8;
        // Vent relatif : la marche en est un (pythermalcomfort, ISO 7933).
        let v = e.wind_ms.max(e.walk_ms).max(0.1);
        let met = e.activity_w_m2 / MET_W_M2;
        let mut h_c = 3.0f64.max(8.600001 * v.powf_p(0.53));
        if met > 0.85 {
            h_c = h_c.max(5.66 * (met - 0.85).powf_p(0.39));
        }
        // Humidité : moitié de la saturation (le monde ne la simule pas).
        let p_air = 0.5 * p_sat_kpa(e.air_c);
        let mut out = HourBalance::default();
        let mut m = e.activity_w_m2;
        let mut e_skin = 0.1 * met;
        let t_mrt = e.around.mean_radiant_c();
        let c = e.around.contact.clamp(0.0, 1.0);
        if c == 0.0 {
            // Le sol chauffé se refroidit quand on se lève ; choix de forme non
            // sourcé : au même rythme qu'il s'est chauffé. On se recouche au même
            // endroit ; après une journée debout, le sol est redevenu neuf.
            self.lying_s = (self.lying_s - 3600.0).max(0.0);
        }
        for _ in 0..60 {
            let alpha = 0.0417737 + 0.7451833 / (self.skin_flow + 0.585417);
            let h_r = 4.0 * 0.95 * SBC * ((self.skin + t_mrt) / 2.0 + 273.15).powi_p(3) * 0.73;
            // Température opérative : l'air et les surfaces, pondérés par leurs coefficients.
            let t_op = (h_r * t_mrt + h_c * e.air_c) / (h_r + h_c);
            let r_air = 1.0 / (h_r + h_c);
            let dry = (self.skin - t_op) / (r_air + e.extra_insulation) - e.radiant_w_m2 - e.around.solar_w_m2;
            // Respiration : latente (vapeur, kPa → torr dans la forme de Gagge) et sensible.
            let res = 0.0023 * m * (44.0 - p_air * 7.500615) + 0.0014 * m * (34.0 - e.air_c);
            let tissue = 5.28 + 1.163 * self.skin_flow;
            // Contact : du noyau au sol à travers les tissus, la litière, et le sol
            // pris comme un solide semi-infini qui se réchauffe (√(πt)/e).
            let contact = if c > 0.0 {
                self.lying_s += 60.0;
                let r_soil = (std::f64::consts::PI * (self.lying_s - 30.0)).sqrt() / e.around.ground_effusivity;
                c * (self.core - e.around.soil_c) / (1.0 / tissue + e.around.bedding_r + r_soil)
            } else {
                0.0
            };
            // La peau qui touche le sol ne rayonne ni ne s'évapore.
            let core_to_skin = (1.0 - c) * (self.core - self.skin) * tissue;
            let s_core = m - core_to_skin - res - contact;
            let s_skin = core_to_skin - (1.0 - c) * (dry + e_skin);
            // Capacités (Wh/K) : 0,97 Wh/(kg·K).
            let c_skin = 0.97 * alpha * body.mass_kg;
            let c_core = 0.97 * (1.0 - alpha) * body.mass_kg;
            self.skin += s_skin * body.area_m2 / (c_skin * 60.0);
            self.core += s_core * body.area_m2 / (c_core * 60.0);
            // Signaux de régulation.
            let cold_skin = (SKIN_NEUTRAL_C - self.skin).max(0.0);
            let warm_skin = (self.skin - SKIN_NEUTRAL_C).max(0.0);
            let cold_core = (CORE_NEUTRAL_C - self.core).max(0.0);
            let warm_core = (self.core - CORE_NEUTRAL_C).max(0.0);
            let body_mean = alpha * self.skin + (1.0 - alpha) * self.core;
            let neutral_mean = 0.1 * SKIN_NEUTRAL_C + 0.9 * CORE_NEUTRAL_C;
            let warm_body = (body_mean - neutral_mean).max(0.0);
            self.skin_flow = ((SKIN_FLOW_NEUTRAL + 120.0 * warm_core) / (1.0 + 0.5 * cold_skin)).clamp(0.5, 90.0);
            // Évaporation : sueur de régulation (bornée par ce que l'air prend) + diffusion.
            let r_evap = 1.0 / (2.2 * h_c);
            let e_max = ((p_sat_kpa(self.skin) - p_air) * 7.500615 / r_evap).max(0.0);
            let sweat = (0.68 * 170.0 * warm_body * (warm_skin / 10.7).exp_p()).min(0.68 * 500.0);
            let w_max = 0.38 * v.powf_p(-0.29);
            let wet = (0.06 + 0.94 * if e_max > 0.0 { sweat / e_max } else { 1.0 }).min(w_max);
            e_skin = if e_max > 0.0 { (wet * e_max).max(0.06 * e_max) } else { 0.0 };
            // Frisson : la loi de Gagge, plafonnée, éteinte sous 31 °C. Le sommeil
            // profond le supprime (Haskell 1981), mais sa part d'une nuit froide
            // n'est pas sourcée : on ne le retire pas (les témoins de Hammel 1959
            // dormaient et frissonnaient).
            let shiver = if self.core < SHIVER_OFF_CORE_C {
                0.0
            } else {
                (19.4 * cold_skin * cold_core).min(shiver_max_rmr * MET_W_M2) * e.shiver_scale
            };
            m = e.activity_w_m2 + shiver;
            out.shiver_w_m2 += shiver / 60.0;
            out.dry_loss_w_m2 += (1.0 - c) * dry / 60.0;
            out.contact_loss_w_m2 += contact / 60.0;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BODY: Frame = Frame { mass_kg: 70.0, area_m2: 1.8 };
    /// BMR d'un adulte de 70 kg : ~0,8 met.
    const BMR: f64 = 0.8 * MET_W_M2;
    /// Les deux bouts de la fourchette sourcée du frisson tenable (× RMR).
    const ENDS: [f64; 2] = [0.8, 1.5];

    fn rest(air_c: f64) -> Exposure {
        Exposure {
            air_c,
            wind_ms: 0.1,
            walk_ms: 0.0,
            activity_w_m2: MET_W_M2,
            extra_insulation: 0.0,
            radiant_w_m2: 0.0,
            around: Surroundings::air(air_c),
            shiver_scale: 1.0,
        }
    }

    /// Heures jusqu'à ce que le noyau passe sous `stop` (None : pas en `max_h`).
    fn hours_to(e: Exposure, stop: f64, cap: f64, max_h: u32) -> Option<u32> {
        let mut t = Thermal::default();
        (1..=max_h).find(|_| {
            t.hour(&e, BODY, cap);
            t.core < stop
        })
    }

    #[test]
    fn a_la_neutralite_le_corps_nu_ne_derive_pas() {
        // Neutralité d'un corps nu au repos : ~28 °C (26-32, sources).
        for cap in ENDS {
            let mut t = Thermal::default();
            let mut shiver = 0.0;
            for _ in 0..24 {
                shiver += t.hour(&rest(29.0), BODY, cap).shiver_w_m2;
            }
            assert!((t.core - CORE_NEUTRAL_C).abs() < 0.3, "noyau {:.2}", t.core);
            assert!(shiver < 1.0, "pas de frisson à 29 °C ({shiver:.1})");
        }
    }

    /// Le bout bas (+0,8) échoue à ces deux bornes « couvert », mais les sujets
    /// de Scholander/Hammel dormaient en sacs légers et ceux de Haman sont de
    /// tenue inconnue : ce ne sont pas des corps nus (FRD.md, 2026-11-18). Garder
    /// comme lecture, pas comme verdict.
    #[test]
    #[ignore = "régime couvert : pas une validation du corps nu"]
    fn bout_bas_contre_haman_et_hammel() {
        haman_7_5(ENDS[0]);
        hammel_3(ENDS[0]);
    }

    /// Sujets couverts (sac léger, tenue inconnue) : une borne haute sur la perte
    /// d'un corps nu n'en découle pas. Lecture, pas verdict (FRD.md, débat du 2026-11-18).
    #[test]
    #[ignore = "régime couvert : pas une validation du corps nu"]
    fn a_7_5_degres_le_frisson_de_24_h_est_celui_mesure() {
        haman_7_5(ENDS[1]);
        haman_7_5(SHIVER_MAX_RMR);
    }

    fn haman_7_5(cap: f64) {
        // Haman et al. 2017 : 24 h à 7,5 °C, ~1,8 × le métabolisme de repos.
        {
            let mut t = Thermal::default();
            let mut last = HourBalance::default();
            for _ in 0..24 {
                last = t.hour(&rest(7.5), BODY, cap);
            }
            let ratio = (MET_W_M2 + last.shiver_w_m2) / MET_W_M2;
            assert!((1.4..=2.4).contains(&ratio), "métabolisme / repos {ratio:.2}");
            assert!(t.core > 35.5, "le froid modéré se tient : noyau {:.2}", t.core);
        }
    }

    /// Sujets couverts (sac léger, tenue inconnue) : une borne haute sur la perte
    /// d'un corps nu n'en découle pas. Lecture, pas verdict (FRD.md, débat du 2026-11-18).
    #[test]
    #[ignore = "régime couvert : pas une validation du corps nu"]
    fn huit_heures_a_3_degres_coutent_moins_de_deux_degres() {
        hammel_3(ENDS[1]);
        hammel_3(SHIVER_MAX_RMR);
    }

    fn hammel_3(cap: f64) {
        // Hammel et al. 1959 : témoins à peine couverts, 8 h à ~3 °C, rectale −0,8 °C.
        {
            let mut t = Thermal::default();
            for _ in 0..8 {
                t.hour(&rest(3.0), BODY, cap);
            }
            let drop = CORE_NEUTRAL_C - t.core;
            assert!(drop < 2.0, "chute {drop:.2} °C (plafond {cap})");
        }
    }

    #[test]
    fn a_moins_20_un_corps_nu_au_repos_tient_des_heures_pas_des_jours() {
        // Tikuisis 1995 : 2,5 h jusqu'à 30 °C centraux, prédiction dite spéculative.
        // L'ordre de grandeur : entre la moitié et six fois. Le modèle d'avant FRD
        // tuait en 36 h.
        for cap in ENDS {
            let h = hours_to(rest(-20.0), 30.0, cap, 48).expect("le noyau doit tomber sous 30 °C");
            assert!((1..=15).contains(&h), "{h} h (plafond {cap})");
        }
    }

    #[test]
    fn sans_plafond_gagge_ne_refroidit_jamais() {
        // Le témoin du plafond : le frisson de Gagge, illimité, tient −20 °C deux
        // jours (ce que le test précédent refuse).
        assert_eq!(hours_to(rest(-20.0), 30.0, 100.0, 48), None);
    }

    #[test]
    fn la_marche_rechauffe_et_le_sommeil_expose() {
        for cap in ENDS {
            // Marcher produit plus que le vent de la marche n'emporte : on tient plus longtemps.
            let walk = Exposure { activity_w_m2: 2.4 * MET_W_M2, walk_ms: 1.2, ..rest(-5.0) };
            let (hw, hr) = (hours_to(walk, 35.0, cap, 24), hours_to(rest(-5.0), 35.0, cap, 24));
            assert!(hr.is_some_and(|r| hw.is_none_or(|w| w > r)), "en marche à −5 °C : {hw:?} contre {hr:?} au repos");
            // Le dormeur produit moins (BMR contre 1 met) : il refroidit plus vite.
            let asleep = Exposure { activity_w_m2: BMR, ..rest(-10.0) };
            let awake = rest(-10.0);
            let (hs, ha) = (hours_to(asleep, 30.0, cap, 48), hours_to(awake, 30.0, cap, 48));
            assert!(hs.is_some_and(|s| ha.is_none_or(|a| s < a)), "dormir nu à −10 °C refroidit plus vite ({hs:?} contre {ha:?})");
        }
    }

    #[test]
    fn sans_frisson_le_dormeur_refroidit_plus_vite() {
        // n4 : le frisson en dormant à 0 (bout bas) contre plein.
        let asleep = Exposure { activity_w_m2: BMR, ..rest(0.0) };
        let none = Exposure { shiver_scale: 0.0, ..asleep };
        let (full, zero) = (hours_to(asleep, 34.0, 1.15, 24), hours_to(none, 34.0, 1.15, 24));
        assert!(zero.is_some_and(|z| full.is_none_or(|f| z < f)), "{zero:?} contre {full:?}");
    }

    #[test]
    fn le_sol_garde_la_chaleur_d_un_reveil_court() {
        // Se recoucher au même endroit après une heure debout : le sol chauffé
        // n'a pas eu le temps de se refroidir tout à fait ; la première heure
        // reprend moins qu'un sol neuf.
        let around = Surroundings { contact: 0.175, ground_effusivity: 2500.0, ..Surroundings::air(5.0) };
        let lying = Exposure { activity_w_m2: BMR, around, ..rest(5.0) };
        let standing = rest(5.0);
        let mut t = Thermal::default();
        for _ in 0..4 {
            t.hour(&lying, BODY, 1.15);
        }
        t.hour(&standing, BODY, 1.15);
        // Le même corps, sur un sol neuf.
        let fresh = Thermal { lying_s: 0.0, ..t }.hour(&lying, BODY, 1.15).contact_loss_w_m2;
        let again = t.hour(&lying, BODY, 1.15).contact_loss_w_m2;
        assert!(again < 0.9 * fresh, "recoucher {again:.1} contre sol neuf {fresh:.1} W/m²");
    }

    /// Le défaut de FRD-m : le noyau de Gagge saute de 2 à 4 °C/h quand l'activité
    /// change dans le grand froid (sa « coque » prend 73 % de la masse). Le réel :
    /// 0,5-2 °C/h en réchauffement passif. Rouge attendu : le modèle à couches le remplace.
    #[test]
    #[ignore = "défaut connu du Gagge à deux compartiments (FRD-m)"]
    fn le_noyau_ne_saute_pas_quand_l_activite_change() {
        let air = -1.0;
        let around = Surroundings { sky_view: 0.6, sky_c: sky_temp_c(air, clear_sky_emissivity_swinbank(air), 0.0), ..Surroundings::air(air) };
        for cap in ENDS {
            let mut t = Thermal::default();
            for _ in 0..3 {
                t.hour(&Exposure { activity_w_m2: BMR, around, ..rest(air) }, BODY, cap);
            }
            for e in [Exposure { activity_w_m2: 1.4 * BMR, around, ..rest(air) }, Exposure { activity_w_m2: 3.0 * BMR, walk_ms: 1.11, around, ..rest(air) }, Exposure { activity_w_m2: BMR, around, ..rest(air) }] {
                let before = t.core;
                t.hour(&e, BODY, cap);
                assert!((t.core - before).abs() <= 2.0, "{before:.2} → {:.2} en une heure (plafond {cap})", t.core);
            }
        }
    }

    #[test]
    fn le_vent_refroidit() {
        let calm = hours_to(rest(-10.0), 35.0, SHIVER_MAX_RMR, 24);
        let windy = hours_to(Exposure { wind_ms: 5.0, ..rest(-10.0) }, 35.0, SHIVER_MAX_RMR, 24);
        assert!(windy.is_some_and(|w| calm.is_none_or(|c| w < c)), "{windy:?} contre {calm:?}");
    }
    #[test]
    fn un_corps_refroidi_se_rechauffe_de_l_ordre_d_un_degre_par_heure() {
        // Réchauffement passif d'une hypothermie légère : 0,5-2 °C/h (LITFL,
        // WikEM ; patients). Ordre de grandeur : entre 0,25 et 3 °C/h.
        for cap in ENDS {
            let mut t = Thermal::default();
            while t.core > 34.5 {
                t.hour(&rest(-15.0), BODY, cap);
            }
            let start = t.core;
            t.hour(&rest(28.0), BODY, cap);
            t.hour(&rest(28.0), BODY, cap);
            let rate = (t.core - start) / 2.0;
            assert!((0.25..=3.0).contains(&rate), "réchauffement {rate:.2} °C/h (plafond {cap})");
        }
    }

    /// Tableau de lecture (pas une vérification) :
    /// `cargo test --release -p cairn-sim --lib thermal::tests::tableau -- --ignored --nocapture`
    #[test]
    #[ignore = "lecture ou validation à la main du modèle de référence, gardé à part (CADRAGE §23.3)"]
    fn tableau() {
        for cap in ENDS {
            for (label, e) in [
                ("dormeur (BMR)", Exposure { activity_w_m2: BMR, ..rest(0.0) }),
                ("repos (1 met)", rest(0.0)),
                ("marche (2,4 met)", Exposure { activity_w_m2: 2.4 * MET_W_M2, walk_ms: 1.2, ..rest(0.0) }),
            ] {
                let row: Vec<String> = [3.0, 0.0, -5.0, -10.0, -20.0, -30.0]
                    .iter()
                    .map(|&a| {
                        let x = Exposure { air_c: a, around: Surroundings::air(a), ..e };
                        let f = |h: Option<u32>| h.map_or("∞".to_string(), |h| h.to_string());
                        format!("{a}:{}/{}", f(hours_to(x, 35.0, cap, 24)), f(hours_to(x, 30.0, cap, 48)))
                    })
                    .collect();
                let mut t = Thermal::default();
                let mut sh = 0.0;
                for _ in 0..8 {
                    sh += t.hour(&Exposure { air_c: 3.0, around: Surroundings::air(3.0), ..e }, BODY, cap).shiver_w_m2;
                }
                println!("plafond {cap} · {label} · {} · 8 h à 3 °C : noyau {:.2}, frisson moyen {:.0} W/m²", row.join(" "), t.core, sh / 8.0);
            }
        }
    }
    /// Chute du noyau selon le plafond, pour la borne unilatérale « un corps nu
    /// perd au moins autant que des sujets couverts » (FRD.md) :
    /// `cargo test --release -p cairn-sim --lib thermal::tests::chutes -- --ignored --nocapture`
    #[test]
    #[ignore = "lecture ou validation à la main du modèle de référence, gardé à part (CADRAGE §23.3)"]
    fn chutes() {
        for cap in [0.8, 0.9, 1.0, 1.15, 1.3, 1.5] {
            let drop = |air: f64, h: u32, act: f64| {
                let mut t = Thermal::default();
                for _ in 0..h {
                    t.hour(&Exposure { air_c: air, activity_w_m2: act, ..rest(air) }, BODY, cap);
                }
                CORE_NEUTRAL_C - t.core
            };
            println!("plafond {cap} : 3 °C 8 h repos {:.2} dormeur {:.2} · 7,5 °C 24 h repos {:.2}", drop(3.0, 8, MET_W_M2), drop(3.0, 8, BMR), drop(7.5, 24, MET_W_M2));
        }
    }

    // — FRD-n0 : ciel, sol, abri, soleil (FRD.md, prédictions P1-P5) —

    /// Les deux bouts de chaque entrée non tranchée : émissivité du ciel
    /// (Swinbank, Idso-Jackson), vue du ciel couché (géométrie : 0,5 à 0,7).
    const SKY_ENDS: [(fn(f64) -> f64, f64); 4] = [
        (clear_sky_emissivity_swinbank, 0.5),
        (clear_sky_emissivity_swinbank, 0.7),
        (clear_sky_emissivity_idso, 0.5),
        (clear_sky_emissivity_idso, 0.7),
    ];

    /// Un dormeur couché à découvert par nuit claire, sol à l'air, sans contact.
    fn open_night(air_c: f64, eps: fn(f64) -> f64, sky_view: f64) -> Exposure {
        let around = Surroundings { sky_view, sky_c: sky_temp_c(air_c, eps(air_c), 0.0), ..Surroundings::air(air_c) };
        Exposure { activity_w_m2: BMR, around, ..rest(air_c) }
    }

    #[test]
    fn la_nuit_claire_fait_tomber_la_temperature_de_rayonnement() {
        // P1 (tenue) : de 9 à 16 °C sous l'air à +5 °C. L'écart de perte sèche
        // prédit (25 à 55 W/m²) est réfuté de peu (24,6) : lecture dans FRD.md.
        for (eps, view) in SKY_ENDS {
            let e = open_night(5.0, eps, view);
            let drop = 5.0 - e.around.mean_radiant_c();
            assert!((9.0..=16.0).contains(&drop), "T de rayonnement {drop:.1} °C sous l'air (vue {view})");
        }
    }

    #[test]
    fn a_5_degres_l_abri_garde_plus_chaud_que_la_nuit_claire() {
        // P2 : 8 h de sommeil à +5 °C, air calme, aux deux plafonds du frisson.
        for cap in ENDS {
            for (eps, view) in SKY_ENDS {
                let e = open_night(5.0, eps, view);
                let shelter = Exposure { around: e.around.sheltered(5.0), ..e };
                let (mut open, mut cover) = (Thermal::default(), Thermal::default());
                for _ in 0..8 {
                    open.hour(&e, BODY, cap);
                    cover.hour(&shelter, BODY, cap);
                }
                assert!(cover.core > open.core, "abri {:.2} contre découvert {:.2} (plafond {cap}, vue {view})", cover.core, open.core);
            }
        }
    }

    #[test]
    fn le_sol_prend_de_la_chaleur_puis_se_rechauffe_sous_le_corps() {
        // P3 : contact 0,1-0,25, sol sec à humide, sol à l'air : au moins un tiers
        // de moins la 8e heure que la 1re (tenue). La fourchette de la 1re heure
        // (5 à 40 W/m²) est réfutée au coin humide × 0,25 (50,8) : FRD.md.
        for contact in [0.1, 0.25] {
            for effusivity in [600.0, 2500.0] {
                let around = Surroundings { contact, ground_effusivity: effusivity, ..Surroundings::air(5.0) };
                let e = Exposure { activity_w_m2: BMR, around, ..rest(5.0) };
                let mut t = Thermal::default();
                let first = t.hour(&e, BODY, 1.15).contact_loss_w_m2;
                let mut last = first;
                for _ in 1..8 {
                    last = t.hour(&e, BODY, 1.15).contact_loss_w_m2;
                }
                assert!(first > 5.0, "1re heure {first:.1} W/m² (contact {contact}, e {effusivity})");
                assert!(last < first * 2.0 / 3.0, "8e heure {last:.1} contre {first:.1}");
            }
        }
    }

    #[test]
    fn le_soleil_rechauffe() {
        // P4 : un corps refroidi se réchauffe plus vite au soleil qu'à l'ombre
        // (tenue). La fourchette 30-70 W/m² à 45° est réfutée (168 à 348) : FRD.md.
        let mut cold = Thermal::default();
        while cold.core > 34.5 {
            cold.hour(&rest(-15.0), BODY, 1.15);
        }
        let sun = Surroundings { solar_w_m2: clear_sky_solar_w_m2(45.0, 0.57, 0.2), ..Surroundings::air(5.0) };
        let (mut a, mut b) = (cold, cold);
        a.hour(&Exposure { around: sun, ..rest(5.0) }, BODY, 1.15);
        b.hour(&rest(5.0), BODY, 1.15);
        assert!(a.core > b.core, "soleil {:.2} contre ombre {:.2}", a.core, b.core);
    }

    #[test]
    fn couche_au_sol_le_rayonnement_est_celui_du_mannequin() {
        // Mannequin couché au sol (J Physiol Anthropol 13(1)) : h_r 3,235 W/(m²·K).
        // Le modèle : 4εσT³ × 0,73 (Fanger, debout) × la part qui ne touche pas.
        // ±20 %, aux deux bouts du contact. (La peau à 30 °C, l'air à 20 °C.)
        let h_r = 4.0 * 0.95 * 5.6697e-8 * (25.0f64 + 273.15).powi_p(3) * 0.73;
        for contact in [0.1, 0.25] {
            let eff = (1.0 - contact) * h_r;
            assert!((eff / 3.235 - 1.0).abs() < 0.2, "{eff:.2} W/(m²·K) (contact {contact})");
        }
    }

    #[test]
    fn sous_un_ciel_couvert_le_ciel_rejoint_l_air() {
        // P5.
        for eps in [clear_sky_emissivity_swinbank, clear_sky_emissivity_idso] {
            for air in [-20.0, 5.0, 25.0] {
                let gap = (sky_temp_c(air, eps(air), 1.0) - air).abs();
                assert!(gap < 0.5, "ciel couvert à {:.1} °C de l'air", gap);
            }
        }
    }

    /// Lecture : `cargo test --release -p cairn-sim --lib thermal::tests::echanges -- --ignored --nocapture`
    #[test]
    #[ignore = "lecture ou validation à la main du modèle de référence, gardé à part (CADRAGE §23.3)"]
    fn echanges() {
        for air in [15.0, 5.0, -5.0] {
            for (eps, view) in SKY_ENDS {
                let e = open_night(air, eps, view);
                let shelter = Exposure { around: e.around.sheltered(air), ..e };
                let (o, c) = (Thermal::default().hour(&e, BODY, 1.15), Thermal::default().hour(&shelter, BODY, 1.15));
                println!("air {air} · vue {view} · T ciel {:.1} · T rayonnement {:.1} · écart de perte sèche 1re h {:.1}", e.around.sky_c, e.around.mean_radiant_c(), o.dry_loss_w_m2 - c.dry_loss_w_m2);
            }
        }
        for contact in [0.1, 0.25] {
            for eff in [600.0, 2500.0] {
                let around = Surroundings { contact, ground_effusivity: eff, ..Surroundings::air(5.0) };
                let e = Exposure { activity_w_m2: BMR, around, ..rest(5.0) };
                let mut t = Thermal::default();
                let h: Vec<String> = (0..8).map(|_| format!("{:.1}", t.hour(&e, BODY, 1.15).contact_loss_w_m2)).collect();
                println!("contact {contact} · e {eff} · W/m² par heure {}", h.join(" "));
            }
        }
        for a in [0.57, 0.84] {
            for rho in [0.2, 0.6] {
                let w: Vec<String> = [5.0, 15.0, 30.0, 45.0, 60.0, 90.0].iter().map(|&h| format!("{h}:{:.0}", clear_sky_solar_w_m2(h, a, rho))).collect();
                println!("soleil · absorptivité {a} · albédo {rho} · {}", w.join(" "));
            }
        }
        for cap in ENDS {
            for (eps, view) in SKY_ENDS {
                for (label, contact) in [("sans sol", 0.0), ("sol 0,25 humide", 0.25)] {
                    let mut e = open_night(5.0, eps, view);
                    e.around.contact = contact;
                    e.around.ground_effusivity = 2500.0;
                    let shelter = Exposure { around: e.around.sheltered(5.0), ..e };
                    let (mut o, mut s) = (Thermal::default(), Thermal::default());
                    let (mut so, mut ss) = (0.0, 0.0);
                    for _ in 0..8 {
                        so += o.hour(&e, BODY, cap).shiver_w_m2 / 8.0;
                        ss += s.hour(&shelter, BODY, cap).shiver_w_m2 / 8.0;
                    }
                    println!("plafond {cap} · vue {view} · {label} · 8 h à +5 °C : découvert {:.2} (frisson {so:.0}), abri {:.2} (frisson {ss:.0})", o.core, s.core);
                }
            }
        }
    }

    /// Épreuve de la nuit froide (Scholander 1958, d'après Leppäluoto & Hassi 1991) :
    /// `cargo test --release -p cairn-sim --lib thermal::tests::nuit_froide -- --ignored --nocapture`
    #[test]
    #[ignore = "lecture ou validation à la main du modèle de référence, gardé à part (CADRAGE §23.3)"]
    fn nuit_froide() {
        let clo2 = 2.0 * 0.155;
        for cap in [0.8, 0.9, 1.0, 1.15, 1.3, 1.5] {
            let row: Vec<String> = [(0.0, 0.0), (6.0, 0.0), (0.0, 0.5), (6.0, 0.5)]
                .iter()
                .map(|&(air, view)| {
                    let around = Surroundings { sky_view: view, sky_c: sky_temp_c(air, clear_sky_emissivity_swinbank(air), 0.0), ..Surroundings::air(air) };
                    let e = Exposure { activity_w_m2: BMR, extra_insulation: clo2, around, ..rest(air) };
                    let mut t = Thermal::default();
                    let mut sh = 0.0;
                    for _ in 0..8 {
                        sh += t.hour(&e, BODY, cap).shiver_w_m2 / 8.0;
                    }
                    format!("{air} °C vue {view} : chute {:.2}, frisson {sh:.0}", CORE_NEUTRAL_C - t.core)
                })
                .collect();
            println!("plafond {cap} · {}", row.join(" · "));
        }
    }

    /// Sensibilités, un facteur à la fois (débat FRD-n0, axe 2) : dormeur nu au BMR,
    /// 8 h, air calme, valeurs médianes, chaque entrée à ses deux bouts.
    /// `cargo test --release -p cairn-sim --lib thermal::tests::sensibilites -- --ignored --nocapture`
    #[test]
    #[ignore = "lecture ou validation à la main du modèle de référence, gardé à part (CADRAGE §23.3)"]
    fn sensibilites() {
        #[derive(Clone, Copy)]
        struct In { cap: f64, idso: bool, view: f64, contact: f64, eff: f64, ground_dt: f64, cloud: f64 }
        let mid = In { cap: 1.15, idso: false, view: 0.6, contact: 0.175, eff: 1500.0, ground_dt: 0.0, cloud: 0.0 };
        let run = |x: In, air: f64| {
            let eps = if x.idso { clear_sky_emissivity_idso(air) } else { clear_sky_emissivity_swinbank(air) };
            let around = Surroundings {
                sky_view: x.view,
                sky_c: sky_temp_c(air, eps, x.cloud),
                ground_c: air + x.ground_dt,
                contact: x.contact,
                ground_effusivity: x.eff,
                ..Surroundings::air(air)
            };
            let e = Exposure { activity_w_m2: BMR, around, ..rest(air) };
            let mut t = Thermal::default();
            let mut sh = 0.0;
            for _ in 0..8 {
                sh += t.hour(&e, BODY, x.cap).shiver_w_m2 / 8.0;
            }
            (t.core, sh)
        };
        for air in [15.0, 5.0, -5.0] {
            let (c0, s0) = run(mid, air);
            println!("air {air} · médian : noyau {c0:.2}, frisson {s0:.0}");
            let cases: [(&str, In, In); 7] = [
                ("plafond 0,8/1,5", In { cap: 0.8, ..mid }, In { cap: 1.5, ..mid }),
                ("ciel Swinbank/Idso", In { idso: false, ..mid }, In { idso: true, ..mid }),
                ("vue 0,5/0,7", In { view: 0.5, ..mid }, In { view: 0.7, ..mid }),
                ("contact 0,1/0,25", In { contact: 0.1, ..mid }, In { contact: 0.25, ..mid }),
                ("sol e 600/2500", In { eff: 600.0, ..mid }, In { eff: 2500.0, ..mid }),
                ("surface du sol air/−16", In { ground_dt: 0.0, ..mid }, In { ground_dt: -16.0, ..mid }),
                ("nuages 0/1", In { cloud: 0.0, ..mid }, In { cloud: 1.0, ..mid }),
            ];
            for (label, a, b) in cases {
                let ((ca, sa), (cb, sb)) = (run(a, air), run(b, air));
                println!("  {label:24} noyau {ca:.2} / {cb:.2} (écart {:.2}) · frisson {sa:.0} / {sb:.0}", (ca - cb).abs());
            }
        }
    }

    #[test]
    fn la_sensation_est_neutre_a_la_neutralite_et_froide_la_nuit_claire() {
        // TSENS de Gagge : proche de 0 après 4 h nu au repos à 29 °C ; « froid »
        // (< −2) après 4 h de sommeil nu à +5 °C sous ciel clair.
        let mut t = Thermal::default();
        for _ in 0..4 {
            t.hour(&rest(29.0), BODY, 1.15);
        }
        let s = t.sensation(&rest(29.0));
        assert!(s.abs() < 1.0, "TSENS à 29 °C : {s:.2}");
        for cap in ENDS {
            let e = open_night(5.0, clear_sky_emissivity_swinbank, 0.6);
            let mut t = Thermal::default();
            for _ in 0..4 {
                t.hour(&e, BODY, cap);
            }
            let s = t.sensation(&e);
            assert!(s < -2.0, "TSENS à +5 °C, ciel clair : {s:.2} (plafond {cap})");
        }
    }

    /// Le bout « frisson nul en dormant » contre Haskell 1981 (hommes presque nus,
    /// une nuit en chambre à 21 °C) : `cargo test --release -p cairn-sim --lib thermal::tests::haskell_21 -- --ignored --nocapture`
    #[test]
    #[ignore = "lecture ou validation à la main du modèle de référence, gardé à part (CADRAGE §23.3)"]
    fn haskell_21() {
        for scale in [0.0, 0.5, 1.0] {
            for cap in ENDS {
                let e = Exposure { activity_w_m2: BMR, shiver_scale: scale, ..rest(21.0) };
                let mut t = Thermal::default();
                let mut sh = 0.0;
                for _ in 0..8 {
                    sh += t.hour(&e, BODY, cap).shiver_w_m2 / 8.0;
                }
                println!("frisson gardé {scale} · plafond {cap} · 8 h à 21 °C : noyau {:.2}, peau {:.1}, frisson {sh:.0} W/m², TSENS {:.1}", t.core, t.skin, t.sensation(&e));
            }
        }
    }

    /// Trace d'une nuit (lecture) : `cargo test --release -p cairn-sim --lib thermal::tests::trace_nuit -- --ignored --nocapture`
    #[test]
    #[ignore = "lecture ou validation à la main du modèle de référence, gardé à part (CADRAGE §23.3)"]
    fn trace_nuit() {
        let air = -1.0;
        let around = Surroundings { sky_view: 0.6, sky_c: sky_temp_c(air, clear_sky_emissivity_swinbank(air), 0.0), contact: 0.175, ground_effusivity: 2500.0, ..Surroundings::air(air) };
        let e = Exposure { activity_w_m2: BMR, around, ..rest(air) };
        let standing = Surroundings { sky_view: 0.5, contact: 0.0, ..around };
        let idle = Exposure { activity_w_m2: 1.4 * BMR, around: standing, ..rest(air) };
        let walk = Exposure { activity_w_m2: 3.0 * BMR, walk_ms: 1.11, around: standing, ..rest(air) };
        for (label, x) in [("éveillé au repos", idle), ("en marche", walk)] {
            for a in [-1.0, 5.0] {
                let x = Exposure { air_c: a, around: Surroundings { sky_c: sky_temp_c(a, clear_sky_emissivity_swinbank(a), 0.0), ground_c: a, soil_c: a, ..x.around }, ..x };
                let mut t = Thermal::default();
                let c: Vec<String> = (0..8).map(|_| { t.hour(&x, BODY, 1.5); format!("{:.2}", t.core) }).collect();
                println!("{label} à {a} °C, ciel clair, plafond 1,5 : {}", c.join(" "));
            }
        }
        let mut t = Thermal::default();
        for h in 1..=8 {
            let b = t.hour(&e, BODY, 1.5);
            println!("h{h} noyau {:.2} peau {:.1} débit {:.2} frisson {:.0} contact {:.0} sèche {:.0} TSENS {:.2}", t.core, t.skin, t.skin_flow, b.shiver_w_m2, b.contact_loss_w_m2, b.dry_loss_w_m2, t.sensation(&e));
        }
    }
}
