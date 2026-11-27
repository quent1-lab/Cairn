//! **L5 — la force de la main.** Une borne, pas une équation : la force qu'un humain peut appliquer
//! en poussant un outil ne dépasse pas sa force de préhension. Pic à 30-39 ans : 49,7 kg (hommes) et
//! 29,7 kg (femmes), soit ≈ 487 N et 291 N (Tomkinson et al. 2025, méta-analyse, extrait ;
//! `SOURCES.md`, passe 2). Chez les Hadza, 35,0 kg (σ 5,6) chez 49 hommes (PMC3234546). La bande lit
//! la force **selon le sexe** de chaque humain : ce sont souvent les femmes qui travaillent les peaux
//! (relecture de la session sim). Gardée comme entrée du registre, puisque C3 compte ses lois.

/// Force de préhension au pic de l'âge adulte, N.
pub const FORCE_MAIN_FEMME_N: f64 = 291.0;
pub const FORCE_MAIN_HOMME_N: f64 = 487.0;
