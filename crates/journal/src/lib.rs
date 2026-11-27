//! Le journal typé du suivi (`docs/ARCHITECTURE.md` §8) : chaque enregistrement est **un objet JSON
//! plat sur une ligne** (JSON Lines), écrit en ajout seul. Les bancs de J0, les runs de J1 et leurs
//! verdicts y passent ; la page `/suivi/` et les analyses les relisent.
//!
//! Deux champs sont obligatoires et viennent en tête : `genre` (la sorte d'enregistrement) et
//! `machine` (un verdict n'a de sens que rapporté à la machine qui l'a produit). Un fichier par
//! machine : pas deux écrivains sur un même fichier.
//!
//! Plat veut dire : des clés et des valeurs simples (texte, entier, nombre, booléen), dans l'ordre
//! où on les a écrites. Un nombre non fini n'est pas du JSON : il est refusé à l'écriture.

use std::fmt;
use std::io::Write as _;
use std::path::Path;

/// Une valeur d'un champ.
#[derive(Debug, Clone, PartialEq)]
pub enum Valeur {
    Texte(String),
    Entier(i64),
    /// Toujours écrit avec un point ou un exposant, pour qu'il se relise en nombre et non en entier.
    Nombre(f64),
    Booleen(bool),
}

/// Un enregistrement : son genre, sa machine, puis ses champs dans l'ordre.
#[derive(Debug, Clone, PartialEq)]
pub struct Enregistrement {
    pub genre: String,
    pub machine: String,
    pub champs: Vec<(String, Valeur)>,
}

#[derive(Debug, PartialEq)]
pub enum Erreur {
    /// Un nombre infini ou `NaN`, à l'écriture.
    NonFini(String),
    /// Une clé réservée (`genre`, `machine`) donnée comme champ, ou une clé en double.
    Cle(String),
    /// Une ligne qui n'est pas un objet plat lisible, avec la position fautive.
    Syntaxe(usize),
    /// `genre` ou `machine` manque, ou n'est pas un texte.
    Manque(&'static str),
}

impl fmt::Display for Erreur {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Erreur::NonFini(k) => write!(f, "nombre non fini dans le champ {k}"),
            Erreur::Cle(k) => write!(f, "clé réservée ou en double : {k}"),
            Erreur::Syntaxe(i) => write!(f, "ligne illisible à l'octet {i}"),
            Erreur::Manque(k) => write!(f, "champ obligatoire absent : {k}"),
        }
    }
}

impl Enregistrement {
    pub fn new(genre: &str, machine: &str) -> Self {
        Enregistrement { genre: genre.into(), machine: machine.into(), champs: Vec::new() }
    }

    /// Ajoute un champ (en fin d'enregistrement).
    pub fn avec(mut self, cle: &str, valeur: Valeur) -> Self {
        self.champs.push((cle.into(), valeur));
        self
    }

    /// La ligne JSON, sans saut de ligne final.
    pub fn ligne(&self) -> Result<String, Erreur> {
        let mut out = String::from("{\"genre\":");
        texte(&mut out, &self.genre);
        out.push_str(",\"machine\":");
        texte(&mut out, &self.machine);
        for (i, (k, v)) in self.champs.iter().enumerate() {
            if k == "genre" || k == "machine" || self.champs[..i].iter().any(|(k2, _)| k2 == k) {
                return Err(Erreur::Cle(k.clone()));
            }
            out.push(',');
            texte(&mut out, k);
            out.push(':');
            match v {
                Valeur::Texte(t) => texte(&mut out, t),
                Valeur::Entier(n) => out.push_str(&n.to_string()),
                // `{:?}` donne l'écriture la plus courte qui se relit aux mêmes bits, toujours avec
                // un point ou un exposant (« 3.0 », « 1e-300 »).
                Valeur::Nombre(x) if x.is_finite() => out.push_str(&format!("{x:?}")),
                Valeur::Nombre(_) => return Err(Erreur::NonFini(k.clone())),
                Valeur::Booleen(b) => out.push_str(if *b { "true" } else { "false" }),
            }
        }
        out.push('}');
        Ok(out)
    }

    /// Relit une ligne écrite par [`Enregistrement::ligne`].
    pub fn lire(ligne: &str) -> Result<Self, Erreur> {
        let mut l = Lecteur { b: ligne.as_bytes(), i: 0 };
        let mut champs: Vec<(String, Valeur)> = Vec::new();
        l.blancs();
        l.attend(b'{')?;
        l.blancs();
        if l.voit(b'}') {
            l.i += 1;
        } else {
            loop {
                l.blancs();
                let k = l.texte()?;
                l.blancs();
                l.attend(b':')?;
                l.blancs();
                let v = l.valeur()?;
                champs.push((k, v));
                l.blancs();
                if l.voit(b',') {
                    l.i += 1;
                } else {
                    l.attend(b'}')?;
                    break;
                }
            }
        }
        l.blancs();
        if l.i != l.b.len() {
            return Err(Erreur::Syntaxe(l.i));
        }
        let mut prends = |nom: &'static str| -> Result<String, Erreur> {
            match champs.iter().position(|(k, _)| k == nom) {
                Some(i) => match champs.remove(i).1 {
                    Valeur::Texte(t) => Ok(t),
                    _ => Err(Erreur::Manque(nom)),
                },
                None => Err(Erreur::Manque(nom)),
            }
        };
        let genre = prends("genre")?;
        let machine = prends("machine")?;
        Ok(Enregistrement { genre, machine, champs })
    }
}

fn texte(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Un lecteur d'objet JSON plat : chaînes, entiers, nombres, booléens ; rien d'imbriqué.
struct Lecteur<'a> {
    b: &'a [u8],
    i: usize,
}

impl Lecteur<'_> {
    fn blancs(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\t' | b'\r' | b'\n') {
            self.i += 1;
        }
    }
    fn voit(&self, c: u8) -> bool {
        self.b.get(self.i) == Some(&c)
    }
    fn attend(&mut self, c: u8) -> Result<(), Erreur> {
        if self.voit(c) {
            self.i += 1;
            Ok(())
        } else {
            Err(Erreur::Syntaxe(self.i))
        }
    }
    fn texte(&mut self) -> Result<String, Erreur> {
        self.attend(b'"')?;
        let mut out = String::new();
        loop {
            let debut = self.i;
            while self.i < self.b.len() && self.b[self.i] != b'"' && self.b[self.i] != b'\\' {
                self.i += 1;
            }
            out.push_str(std::str::from_utf8(&self.b[debut..self.i]).map_err(|_| Erreur::Syntaxe(debut))?);
            match self.b.get(self.i) {
                Some(b'"') => {
                    self.i += 1;
                    return Ok(out);
                }
                Some(b'\\') => {
                    let e = *self.b.get(self.i + 1).ok_or(Erreur::Syntaxe(self.i))?;
                    self.i += 2;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'u' => {
                            let mut c = self.hex4()?;
                            // Une paire de substitution (caractère hors du plan de base).
                            if (0xd800..0xdc00).contains(&c) {
                                if self.b.get(self.i) != Some(&b'\\') || self.b.get(self.i + 1) != Some(&b'u') {
                                    return Err(Erreur::Syntaxe(self.i));
                                }
                                self.i += 2;
                                let bas = self.hex4()?;
                                if !(0xdc00..0xe000).contains(&bas) {
                                    return Err(Erreur::Syntaxe(self.i));
                                }
                                c = 0x10000 + ((c - 0xd800) << 10) + (bas - 0xdc00);
                            }
                            out.push(char::from_u32(c).ok_or(Erreur::Syntaxe(self.i))?);
                        }
                        _ => return Err(Erreur::Syntaxe(self.i - 1)),
                    }
                }
                _ => return Err(Erreur::Syntaxe(self.i)),
            }
        }
    }
    fn hex4(&mut self) -> Result<u32, Erreur> {
        let h = self.b.get(self.i..self.i + 4).ok_or(Erreur::Syntaxe(self.i))?;
        let h = std::str::from_utf8(h).map_err(|_| Erreur::Syntaxe(self.i))?;
        let v = u32::from_str_radix(h, 16).map_err(|_| Erreur::Syntaxe(self.i))?;
        self.i += 4;
        Ok(v)
    }
    fn valeur(&mut self) -> Result<Valeur, Erreur> {
        match self.b.get(self.i) {
            Some(b'"') => Ok(Valeur::Texte(self.texte()?)),
            Some(b't') if self.b[self.i..].starts_with(b"true") => {
                self.i += 4;
                Ok(Valeur::Booleen(true))
            }
            Some(b'f') if self.b[self.i..].starts_with(b"false") => {
                self.i += 5;
                Ok(Valeur::Booleen(false))
            }
            Some(c) if *c == b'-' || c.is_ascii_digit() => {
                let debut = self.i;
                while self.i < self.b.len() && matches!(self.b[self.i], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E') {
                    self.i += 1;
                }
                let t = std::str::from_utf8(&self.b[debut..self.i]).map_err(|_| Erreur::Syntaxe(debut))?;
                if t.contains(['.', 'e', 'E']) {
                    t.parse::<f64>().ok().filter(|x| x.is_finite()).map(Valeur::Nombre).ok_or(Erreur::Syntaxe(debut))
                } else {
                    t.parse::<i64>().map(Valeur::Entier).map_err(|_| Erreur::Syntaxe(debut))
                }
            }
            _ => Err(Erreur::Syntaxe(self.i)),
        }
    }
}

/// Ajoute un enregistrement en fin de fichier (créé s'il manque).
pub fn ajouter(fichier: &Path, e: &Enregistrement) -> std::io::Result<()> {
    let ligne = e.ligne().map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidInput, err.to_string()))?;
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(fichier)?;
    // Une seule écriture par ligne : un lecteur ne voit jamais une demi-ligne d'un même écrivain.
    f.write_all(format!("{ligne}\n").as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exemple() -> Enregistrement {
        Enregistrement::new("run_j1", "vm")
            .avec("graine", Valeur::Entier(42))
            .avec("milieu", Valeur::Texte("forêt \"tempérée\"\n\\ é".into()))
            .avec("aire", Valeur::Nombre(3.0))
            .avec("rapport", Valeur::Nombre(0.1 + 0.2))
            .avec("petit", Valeur::Nombre(1e-300))
            .avec("negatif", Valeur::Entier(-7))
            .avec("tenu", Valeur::Booleen(true))
    }

    #[test]
    fn un_enregistrement_se_relit_au_bit_pres() {
        let e = exemple();
        let l = e.ligne().unwrap();
        assert!(!l.contains('\n'), "une seule ligne : {l}");
        assert!(l.starts_with("{\"genre\":\"run_j1\",\"machine\":\"vm\","), "{l}");
        let r = Enregistrement::lire(&l).unwrap();
        assert_eq!(r, e);
        // Le nombre relu a les mêmes bits.
        let Valeur::Nombre(x) = r.champs[3].1 else { panic!() };
        assert_eq!(x.to_bits(), (0.1f64 + 0.2).to_bits());
        // Un nombre entier en valeur reste un nombre, pas un entier.
        assert_eq!(r.champs[2].1, Valeur::Nombre(3.0));
    }

    #[test]
    fn les_refus() {
        assert_eq!(Enregistrement::new("x", "vm").avec("v", Valeur::Nombre(f64::NAN)).ligne(), Err(Erreur::NonFini("v".into())));
        assert_eq!(Enregistrement::new("x", "vm").avec("machine", Valeur::Entier(1)).ligne(), Err(Erreur::Cle("machine".into())));
        assert_eq!(Enregistrement::new("x", "vm").avec("a", Valeur::Entier(1)).avec("a", Valeur::Entier(2)).ligne(), Err(Erreur::Cle("a".into())));
        assert_eq!(Enregistrement::lire("{\"genre\":\"x\",\"a\":1}"), Err(Erreur::Manque("machine")));
        assert!(matches!(Enregistrement::lire("{\"genre\":\"x\",\"machine\":\"vm\",\"a\":[1]}"), Err(Erreur::Syntaxe(_))));
        assert!(matches!(Enregistrement::lire("{\"genre\":\"x\",\"machine\":\"vm\"} reste"), Err(Erreur::Syntaxe(_))));
    }

    #[test]
    fn les_echappements_unicode_d_un_autre_ecrivain() {
        let r = Enregistrement::lire(r#"{"genre":"x","machine":"pi","t":"\u00e9\ud83d\ude00\/"}"#).unwrap();
        assert_eq!(r.champs, vec![("t".to_string(), Valeur::Texte("é😀/".into()))]);
    }

    #[test]
    fn le_fichier_garde_les_lignes_dans_l_ordre() {
        let dir = std::env::temp_dir().join(format!("cairn-journal-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("vm.jsonl");
        let _ = std::fs::remove_file(&f);
        let a = exemple();
        let b = Enregistrement::new("verdict", "vm").avec("critere", Valeur::Texte("C1b".into()));
        ajouter(&f, &a).unwrap();
        ajouter(&f, &b).unwrap();
        let lu: Vec<Enregistrement> = std::fs::read_to_string(&f).unwrap().lines().map(|l| Enregistrement::lire(l).unwrap()).collect();
        assert_eq!(lu, vec![a, b]);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
