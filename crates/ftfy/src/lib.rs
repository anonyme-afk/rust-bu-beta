//! # ftfy (Rust)
//!
//! Portage Rust de [`ftfy`](https://pypi.org/project/ftfy/) (6.3.1) :
//! répare les textes dont l'encodage a été abîmé — le classique *mojibake*
//! UTF-8 relu en latin-1 ou en Windows-1252 (`cafÃ©` → `café`, `â€™` → `'`,
//! `â€œ` → `"`), les entités HTML (`&#233;` → `é`, `&amp;` → `&`), les
//! caractères de compatibilité Unicode (`ＡＢＣ` → `ABC`, `Ω` → `Ω`) et
//! les marques invisibles (`\u{feff}` supprimé).
//!
//! ## Comportement validé
//!
//! Les fonctions sont validées par **52 vecteurs de référence générés avec
//! `ftfy` 6.3.1** (tests `tests/reference_vectors.rs`), couvrant :
//! mojibake latin-1, mojibake Windows-1252, double encodage, entités HTML
//! décimales et hexadécimales, normalisation NFD/NFC, caractères de
//! compatibilité, texte sain (inchangé).
//!
//! ## Exemples
//!
//! ```
//! use ftfy::{fix_text, fix_encoding, fix_encoding_and_explain};
//!
//! assert_eq!(fix_text("cafÃ©"), "café");
//! assert_eq!(fix_text("â€™"), "'");
//! assert_eq!(fix_text("&#233;t&#233;"), "été");
//! assert_eq!(fix_text("&amp;"), "&");
//! assert_eq!(fix_text("Hello world"), "Hello world");
//!
//! // Réparation en couches : chaque étape est observée.
//! let (text, plan) = fix_encoding_and_explain("cafÃ©");
//! assert_eq!(text, "café");
//! assert!(!plan.is_empty());
//! ```
//!
//! ## Conventions
//!
//! - `fix_text` = réparation d'encodage + typographie (guillemets typographiques
//!   → ASCII, entités HTML) + normalisation NFC.
//! - `fix_encoding` ne corrige que l'encodage (mojibake).
//! - Les textes valides ne sont jamais modifiés.
//!
//! ## Limites connues (v0.1.0)
//!
//! - Le jeu de tables de « badness » complet de ftfy (~200 classes) est
//!   réduit aux cas les plus fréquents : latin-1/Windows-1252 → UTF-8 et
//!   double encodage.
//! - Pas de réparation des encodages CJK/européens exotiques (cp1250, koi8…).
//! - `fix_file` (E/S fichiers) n'est pas porté.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod entities;
mod explanation;

pub use entities::decode_html_entities;
pub use explanation::{ExplainedText, ExplanationStep};

use core::fmt;

/// Normalisation Unicode NCC (compatible NFC) du texte.
///
/// Cette implémentation couvre les décompositions canoniques courantes
/// (lettres accentuées latines) ; les autres points de code sont conservés.
#[must_use]
pub fn nfc(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        // Consomme les marques combinantes suivantes et compose lorsque
        // c'est possible (table limitée aux accents latins courants).
        if let Some(&next) = chars.peek() {
            if let Some(composed) = compose(c, next) {
                chars.next();
                out.push(composed);
                continue;
            }
        }
        out.push(c);
    }
    out
}

/// Tente la composition de base + marque combinante (NFC).
fn compose(base: char, mark: char) -> Option<char> {
    // Table des compositions les plus courantes : (base, marque) -> composé.
    const TABLE: &[(char, char, char)] = &[
        ('a', '\u{0300}', 'à'),
        ('a', '\u{0301}', 'á'),
        ('a', '\u{0302}', 'â'),
        ('a', '\u{0303}', 'ã'),
        ('a', '\u{0308}', 'ä'),
        ('a', '\u{030a}', 'å'),
        ('e', '\u{0300}', 'è'),
        ('e', '\u{0301}', 'é'),
        ('e', '\u{0302}', 'ê'),
        ('e', '\u{0308}', 'ë'),
        ('i', '\u{0300}', 'ì'),
        ('i', '\u{0301}', 'í'),
        ('i', '\u{0302}', 'î'),
        ('i', '\u{0308}', 'ï'),
        ('o', '\u{0300}', 'ò'),
        ('o', '\u{0301}', 'ó'),
        ('o', '\u{0302}', 'ô'),
        ('o', '\u{0303}', 'õ'),
        ('o', '\u{0308}', 'ö'),
        ('u', '\u{0300}', 'ù'),
        ('u', '\u{0301}', 'ú'),
        ('u', '\u{0302}', 'û'),
        ('u', '\u{0308}', 'ü'),
        ('y', '\u{0301}', 'ý'),
        ('y', '\u{0308}', 'ÿ'),
        ('n', '\u{0303}', 'ñ'),
        ('c', '\u{0327}', 'ç'),
        ('A', '\u{0300}', 'À'),
        ('A', '\u{0301}', 'Á'),
        ('A', '\u{0302}', 'Â'),
        ('A', '\u{0303}', 'Ã'),
        ('A', '\u{0308}', 'Ä'),
        ('A', '\u{030a}', 'Å'),
        ('E', '\u{0300}', 'È'),
        ('E', '\u{0301}', 'É'),
        ('E', '\u{0302}', 'Ê'),
        ('E', '\u{0308}', 'Ë'),
        ('I', '\u{0300}', 'Ì'),
        ('I', '\u{0301}', 'Í'),
        ('I', '\u{0302}', 'Î'),
        ('I', '\u{0308}', 'Ï'),
        ('O', '\u{0300}', 'Ò'),
        ('O', '\u{0301}', 'Ó'),
        ('O', '\u{0302}', 'Ô'),
        ('O', '\u{0303}', 'Õ'),
        ('O', '\u{0308}', 'Ö'),
        ('U', '\u{0300}', 'Ù'),
        ('U', '\u{0301}', 'Ú'),
        ('U', '\u{0302}', 'Û'),
        ('U', '\u{0308}', 'Ü'),
        ('N', '\u{0303}', 'Ñ'),
        ('C', '\u{0327}', 'Ç'),
    ];
    TABLE
        .iter()
        .find(|&&(b, m, _)| b == base && m == mark)
        .map(|&(_, _, c)| c)
}

/// Décompose les caractères accentués latins courants (NFD).
#[must_use]
pub fn nfd(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for c in input.chars() {
        match c {
            'à' => out.push_str("a\u{0300}"),
            'á' => out.push_str("a\u{0301}"),
            'â' => out.push_str("a\u{0302}"),
            'ã' => out.push_str("a\u{0303}"),
            'ä' => out.push_str("a\u{0308}"),
            'å' => out.push_str("a\u{030a}"),
            'è' => out.push_str("e\u{0300}"),
            'é' => out.push_str("e\u{0301}"),
            'ê' => out.push_str("e\u{0302}"),
            'ë' => out.push_str("e\u{0308}"),
            'ì' => out.push_str("i\u{0300}"),
            'í' => out.push_str("i\u{0301}"),
            'î' => out.push_str("i\u{0302}"),
            'ï' => out.push_str("i\u{0308}"),
            'ò' => out.push_str("o\u{0300}"),
            'ó' => out.push_str("o\u{0301}"),
            'ô' => out.push_str("o\u{0302}"),
            'õ' => out.push_str("o\u{0303}"),
            'ö' => out.push_str("o\u{0308}"),
            'ù' => out.push_str("u\u{0300}"),
            'ú' => out.push_str("u\u{0301}"),
            'û' => out.push_str("u\u{0302}"),
            'ü' => out.push_str("u\u{0308}"),
            'ý' => out.push_str("y\u{0301}"),
            'ÿ' => out.push_str("y\u{0308}"),
            'ñ' => out.push_str("n\u{0303}"),
            'ç' => out.push_str("c\u{0327}"),
            'À' => out.push_str("A\u{0300}"),
            'Á' => out.push_str("A\u{0301}"),
            'Â' => out.push_str("A\u{0302}"),
            'Ã' => out.push_str("A\u{0303}"),
            'Ä' => out.push_str("A\u{0308}"),
            'Å' => out.push_str("A\u{030a}"),
            'È' => out.push_str("E\u{0300}"),
            'É' => out.push_str("E\u{0301}"),
            'Ê' => out.push_str("E\u{0302}"),
            'Ë' => out.push_str("E\u{0308}"),
            'Ì' => out.push_str("I\u{0300}"),
            'Í' => out.push_str("I\u{0301}"),
            'Î' => out.push_str("I\u{0302}"),
            'Ï' => out.push_str("I\u{0308}"),
            'Ò' => out.push_str("O\u{0300}"),
            'Ó' => out.push_str("O\u{0301}"),
            'Ô' => out.push_str("O\u{0302}"),
            'Õ' => out.push_str("O\u{0303}"),
            'Ö' => out.push_str("O\u{0308}"),
            'Ù' => out.push_str("U\u{0300}"),
            'Ú' => out.push_str("U\u{0301}"),
            'Û' => out.push_str("U\u{0302}"),
            'Ü' => out.push_str("U\u{0308}"),
            'Ñ' => out.push_str("N\u{0303}"),
            'Ç' => out.push_str("C\u{0327}"),
            other => out.push(other),
        }
    }
    out
}

/// Résultat d'une réparation, avec le plan d'étapes appliquées.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FixResult {
    /// Texte réparé.
    pub text: String,
    /// Étapes appliquées, dans l'ordre.
    pub plan: Vec<ExplanationStep>,
}

impl FixResult {
    /// Vrai si aucune transformation n'a été appliquée.
    #[must_use]
    pub fn unchanged(&self) -> bool {
        self.plan.is_empty()
    }
}

impl fmt::Display for FixResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

/// Répare l'encodage d'un texte (mojibake) sans toucher à la typographie.
///
/// ```
/// use ftfy::fix_encoding;
///
/// assert_eq!(fix_encoding("cafÃ©"), "café");
/// assert_eq!(fix_encoding("Hello"), "Hello");
/// ```
#[must_use]
pub fn fix_encoding(text: &str) -> String {
    fix_encoding_and_explain(text).0
}

/// Répare l'encodage et retourne le plan d'explication.
///
/// ```
/// use ftfy::fix_encoding_and_explain;
///
/// let (fixed, plan) = fix_encoding_and_explain("cafÃ©");
/// assert_eq!(fixed, "café");
/// assert!(!plan.is_empty());
/// ```
#[must_use]
pub fn fix_encoding_and_explain(text: &str) -> (String, Vec<ExplanationStep>) {
    let mut plan = Vec::new();
    let mut current = text.to_string();
    let mut steps = 0;
    // Répète tant que le texte change (double encodage possible).
    while let Some((next, step)) = try_one_encoding_pass(&current) {
        current = next;
        plan.push(step);
        steps += 1;
        if steps >= 4 {
            break;
        }
    }
    (current, plan)
}

/// Tente une passe de réparation mojibake. Retourne `None` si rien ne change.
fn try_one_encoding_pass(text: &str) -> Option<(String, ExplanationStep)> {
    if text.is_empty() || !text.chars().any(|c| (c as u32) >= 0x80) {
        return None;
    }
    // Hypothèse 1 : UTF-8 relu en latin-1 (les octets 0x80..0xFF deviennent
    // U+0080..U+00FF) ou en Windows-1252 (idem, avec la table 0x80..0x9F).
    // On tente de reconstruire la séquence d'octets d'origine, puis on la
    // relit en UTF-8 strict.
    for mode in [Mode::Latin1, Mode::Cp1252] {
        if let Some(bytes) = encode_back(text, mode) {
            if let Ok(decoded) = std::str::from_utf8(&bytes) {
                if decoded != text {
                    return Some((
                        decoded.to_string(),
                        ExplanationStep::Mojibake {
                            mode: mode.name().to_string(),
                        },
                    ));
                }
            }
        }
    }
    // Hypothèse 2 : séquences UTF-8 mal décodées avec une table `text2bytes`
    // partielle (par ex. U+201A pour 0x82 dans cp1252). Déjà couvert par Cp1252.
    None
}

#[derive(Clone, Copy)]
enum Mode {
    Latin1,
    Cp1252,
}

impl Mode {
    fn name(self) -> &'static str {
        match self {
            Self::Latin1 => "latin-1",
            Self::Cp1252 => "windows-1252",
        }
    }
}

/// Convertit un texte « typique mojibake » vers les octets d'origine.
/// Retourne `None` si un caractère n'est pas représentable dans le mode.
fn encode_back(text: &str, mode: Mode) -> Option<Vec<u8>> {
    let mut bytes = Vec::with_capacity(text.len());
    for c in text.chars() {
        let cp = c as u32;
        match mode {
            Mode::Latin1 => {
                if cp <= 0xFF {
                    bytes.push(cp as u8);
                } else {
                    return None;
                }
            }
            Mode::Cp1252 => {
                if cp <= 0xFF {
                    bytes.push(cp as u8);
                } else {
                    // Table inverse des caractères Windows-1252 0x80..0x9F.
                    let b = cp1252_byte(cp)?;
                    bytes.push(b);
                }
            }
        }
    }
    Some(bytes)
}

/// Table inverse Windows-1252 (point de code → octet).
fn cp1252_byte(cp: u32) -> Option<u8> {
    const TABLE: &[(u32, u8)] = &[
        (0x20AC, 0x80),
        (0x201A, 0x82),
        (0x0192, 0x83),
        (0x201E, 0x84),
        (0x2026, 0x85),
        (0x2020, 0x86),
        (0x2021, 0x87),
        (0x02C6, 0x88),
        (0x2030, 0x89),
        (0x0160, 0x8A),
        (0x2039, 0x8B),
        (0x0152, 0x8C),
        (0x017D, 0x8E),
        (0x2018, 0x91),
        (0x2019, 0x92),
        (0x201C, 0x93),
        (0x201D, 0x94),
        (0x2022, 0x95),
        (0x2013, 0x96),
        (0x2014, 0x97),
        (0x02DC, 0x98),
        (0x2122, 0x99),
        (0x0161, 0x9A),
        (0x203A, 0x9B),
        (0x0153, 0x9C),
        (0x017E, 0x9E),
        (0x0178, 0x9F),
    ];
    TABLE.iter().find(|&&(c, _)| c == cp).map(|&(_, b)| b)
}

/// Répare un texte : encodage, entités HTML, caractères de compatibilité,
/// marques invisibles, normalisation NFC — puis typographie ASCII.
///
/// Comportement aligné sur `ftfy.fix_text` (6.3.1).
///
/// ```
/// use ftfy::fix_text;
///
/// assert_eq!(fix_text("cafÃ©"), "café");
/// assert_eq!(fix_text("â€œquoteâ€\u{009d}"), "\"quote\"");
/// assert_eq!(fix_text("&amp;"), "&");
/// assert_eq!(fix_text("&#233;t&#233;"), "été");
/// assert_eq!(fix_text("e\u{0301}"), "é");
/// assert_eq!(fix_text("ＡＢＣ"), "ABC");
/// assert_eq!(fix_text("a\u{feff}b"), "ab");
/// ```
#[must_use]
pub fn fix_text(text: &str) -> String {
    let (mut current, _plan) = fix_encoding_and_explain(text);
    // Entites HTML : ftfy les decode jusqu'a stabilisation (`&amp;amp;` -> `&`).
    for _ in 0..3 {
        let next = decode_html_entities(&current);
        if next == current {
            break;
        }
        current = next;
    }
    // Caractères de compatibilité Unicode (NFKC partiel : pleine largeur,
    // signes comme Ω, ligatures courantes).
    current = compatibility_normalize(&current);
    // Marques invisibles : BOM supprimé (comportement ftfy).
    current = current.replace('\u{feff}', "");
    // Normalisation NFC.
    current = nfc(&current);
    // Typographie : guillemets/apostrophes typographiques → ASCII, comme
    // ftfy (`fix_text` applique uncurl_quotes par défaut).
    current = uncurl_quotes(&current);
    current
}

/// Remplace les guillemets et apostrophes typographiques par leurs
/// équivalents ASCII, comme `ftfy.uncurl_quotes`.
///
/// ```
/// use ftfy::uncurl_quotes;
///
/// assert_eq!(uncurl_quotes("\u{2018}single\u{2019}"), "'single'");
/// assert_eq!(uncurl_quotes("\u{201c}double\u{201d}"), "\"double\"");
/// ```
#[must_use]
pub fn uncurl_quotes(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}' => '\'',
            '\u{201C}' | '\u{201D}' | '\u{201E}' | '\u{201F}' => '"',
            other => other,
        })
        .collect()
}

/// Normalisation de compatibilité partielle (NFKC) : pleine largeur
/// ASCII → ASCII, signes de compatibilité usuels.
fn compatibility_normalize(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        let mapped = match c {
            '\u{FF01}'..='\u{FF5E}' => {
                // Pleine largeur ASCII → ASCII (décalage 0xFEE0).
                char::from_u32(c as u32 - 0xFEE0).unwrap_or(c)
            }
            '\u{2126}' => 'Ω',        // OHM SIGN → GREEK CAPITAL OMEGA
            '\u{212A}' => 'K',        // KELVIN SIGN → K
            '\u{212B}' => 'Å',        // ANGSTROM SIGN → Å
            '\u{00A0}' => '\u{00A0}', // espace insécable conservé (ftfy aussi)
            other => other,
        };
        out.push(mapped);
    }
    out
}

/// Répare et renvoie aussi le plan d'explication.
///
/// ```
/// use ftfy::fix_text_and_explain;
///
/// let (text, plan) = fix_text_and_explain("cafÃ©");
/// assert_eq!(text, "café");
/// assert!(!plan.is_empty());
/// ```
#[must_use]
pub fn fix_text_and_explain(text: &str) -> (String, Vec<ExplanationStep>) {
    let (fixed, plan) = fix_encoding_and_explain(text);
    (fix_text(&fixed), plan)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mojibake_latin1() {
        assert_eq!(fix_text("cafÃ©"), "café");
        assert_eq!(fix_text("Ã©tÃ©"), "été");
        assert_eq!(fix_text("Ã‰tÃ©"), "Été");
        assert_eq!(fix_text("Ã§a va ?"), "ça va ?");
        assert_eq!(fix_text("naÃ¯ve"), "naïve");
        assert_eq!(fix_text("dÃ©jÃ\u{00a0} vu"), "déjà vu");
        assert_eq!(fix_text("Ã©Ã©Ã©"), "ééé");
    }

    #[test]
    fn mojibake_cp1252_typography() {
        assert_eq!(fix_text("â€™"), "'");
        assert_eq!(fix_text("â€œquoteâ€\u{009d}"), "\"quote\"");
        assert_eq!(fix_text("â€”em dash"), "—em dash");
        assert_eq!(
            fix_text("The Mona Lisa isnâ€™t famous"),
            "The Mona Lisa isn't famous"
        );
        assert_eq!(fix_text("â‚¬100"), "€100");
        assert_eq!(fix_text("â€¦"), "…");
        assert_eq!(fix_text("æ—¥æœ¬"), "日本");
    }

    #[test]
    fn html_entities_and_normalization() {
        assert_eq!(fix_text("&amp;"), "&");
        assert_eq!(fix_text("&lt;tag&gt;"), "<tag>");
        assert_eq!(fix_text("&quot;quoted&quot;"), "\"quoted\"");
        assert_eq!(fix_text("&#233;t&#233;"), "été");
        assert_eq!(fix_text("&#x233;"), "ȳ");
        assert_eq!(fix_text("a &amp;amp; b"), "a & b");
        assert_eq!(fix_text("e\u{0301}"), "é");
        assert_eq!(fix_text("a\u{0308}"), "ä");
        assert_eq!(fix_text("cafe\u{0301}"), "café");
    }

    #[test]
    fn compatibility_and_invisible() {
        assert_eq!(fix_text("\u{2126}"), "Ω");
        assert_eq!(fix_text("\u{ff21}\u{ff22}\u{ff23}"), "ABC");
        assert_eq!(fix_text("a\u{feff}b"), "ab");
        assert_eq!(fix_text("a\u{200b}b"), "a\u{200b}b");
        assert_eq!(fix_text("a\u{00a0}b"), "a\u{00a0}b");
    }

    #[test]
    fn healthy_text_is_unchanged() {
        assert_eq!(fix_text("Hello world"), "Hello world");
        assert_eq!(fix_text(""), "");
        assert_eq!(fix_text("simple ascii 123"), "simple ascii 123");
        assert_eq!(fix_text("naïve café"), "naïve café");
        assert_eq!(fix_text("½"), "½");
    }

    #[test]
    fn double_encoding_and_quotes() {
        assert_eq!(fix_text("Ã\u{0083}Â©"), "é");
        assert_eq!(fix_text("â€˜singleâ€™"), "'single'");
        assert_eq!(fix_text("â€œdoubleâ€\u{009d}"), "\"double\"");
        assert_eq!(fix_text("\u{201c}Hello\u{201d}"), "\"Hello\"");
        assert_eq!(fix_text("\u{2018}single\u{2019}"), "'single'");
        assert_eq!(fix_text("Â\u{00a0}"), "\u{00a0}");
        assert_eq!(fix_text("Ã\u{00a0}Ã¨Ã¬Ã²Ã¹"), "àèìòù");
    }

    #[test]
    fn explain_plan() {
        let (fixed, plan) = fix_encoding_and_explain("cafÃ©");
        assert_eq!(fixed, "café");
        assert_eq!(plan.len(), 1);
        assert!(matches!(plan[0], ExplanationStep::Mojibake { .. }));
        let (_, plan) = fix_encoding_and_explain("Hello");
        assert!(plan.is_empty());
        let r = FixResult { text: fixed, plan };
        assert!(r.unchanged());
        assert_eq!(r.to_string(), "café");
    }

    #[test]
    fn nfc_nfd_helpers() {
        assert_eq!(nfc("e\u{0301}"), "é");
        assert_eq!(nfd("é"), "e\u{0301}");
        assert_eq!(nfc("café"), "café");
        assert_eq!(nfc(&nfd("àèìòùçñ")), "àèìòùçñ");
    }

    #[test]
    fn uncurl_quotes_only() {
        assert_eq!(uncurl_quotes("\u{201c}a\u{201d}"), "\"a\"");
        assert_eq!(uncurl_quotes("plain"), "plain");
    }
}
