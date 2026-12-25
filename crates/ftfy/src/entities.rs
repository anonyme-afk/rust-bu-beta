//! Décodage des entités HTML (nommées, décimales et hexadécimales), comme
//! `ftfy.fix_text` / `html.entities.html5`.

/// Décode les entités HTML d'une chaîne.
///
/// Gère :
/// - les entités nommées courantes (`&amp;`, `&lt;`, `&gt;`, `&quot;`,
///   `&apos;`, `&nbsp;`, `&copy;`, `&eacute;`, …) avec point-virgule
///   facultatif comme HTML5 ;
/// - les entités numériques décimales (`&#233;`) et hexadécimales
///   (`&#xE9;`), y compris sans point-virgule.
///
/// Un `&` qui ne commence aucune entité reconnue est laissé tel quel.
///
/// ```
/// use ftfy::decode_html_entities;
///
/// assert_eq!(decode_html_entities("&amp;"), "&");
/// assert_eq!(decode_html_entities("&#233;t&#233;"), "été");
/// assert_eq!(decode_html_entities("&#xE9;"), "é");
/// assert_eq!(decode_html_entities("a & b"), "a & b");
/// ```
#[must_use]
pub fn decode_html_entities(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(pos) = rest.find('&') {
        out.push_str(&rest[..pos]);
        rest = &rest[pos..];
        if let Some((decoded, consumed)) = decode_one(rest) {
            out.push(decoded);
            rest = &rest[consumed..];
        } else {
            out.push('&');
            rest = &rest[1..];
        }
    }
    out.push_str(rest);
    out
}

/// Tente de décoder une entité commençant à `s[0] == '&'`.
/// Retourne le ou les caractères décodés et le nombre d'octets consommés.
fn decode_one(s: &str) -> Option<(char, usize)> {
    let bytes = s.as_bytes();
    if bytes.len() < 2 {
        return None;
    }
    if bytes[1] == b'#' {
        // Entité numérique.
        let (radix, start) = if bytes.len() > 2 && (bytes[2] == b'x' || bytes[2] == b'X') {
            (16, 3)
        } else {
            (10, 2)
        };
        let mut end = start;
        while end < bytes.len() && (bytes[end] as char).is_digit(radix) {
            end += 1;
        }
        if end == start {
            return None;
        }
        let digits = &s[start..end];
        let code = u32::from_str_radix(digits, radix).ok()?;
        let has_semi = end < bytes.len() && bytes[end] == b';';
        let consumed = end + usize::from(has_semi);
        if !has_semi && code > 0xFF {
            // HTML5 n'accepte sans ';' que les références non ambiguës ;
            // on reste conservateur au-delà de 0xFF.
            return None;
        }
        let ch = char::from_u32(remap_c1(code)).unwrap_or('\u{FFFD}');
        return Some((ch, consumed));
    }
    // Entité nommée : lettres/chiffres jusqu'à ';' ou au plus 32.
    let mut end = 1;
    while end < bytes.len() && end < 34 && (bytes[end].is_ascii_alphanumeric()) {
        end += 1;
    }
    if end == 1 {
        return None;
    }
    let name = &s[1..end];
    let has_semi = end < bytes.len() && bytes[end] == b';';
    // Cherche avec le ';' d'abord.
    if has_semi {
        if let Some(ch) = lookup_named(name) {
            return Some((ch, end + 1));
        }
    }
    // Sans ';' : seulement quelques noms historiques (nbsp, copy…).
    if is_legacy_entity(name) {
        if let Some(ch) = lookup_named(name) {
            return Some((ch, end));
        }
    }
    None
}

/// Remappe les points de code C1 (0x80–0x9F) vers la table Windows-1252,
/// comme le font les navigateurs et ftfy.
fn remap_c1(code: u32) -> u32 {
    match code {
        0x80 => 0x20AC,
        0x82 => 0x201A,
        0x83 => 0x0192,
        0x84 => 0x201E,
        0x85 => 0x2026,
        0x86 => 0x2020,
        0x87 => 0x2021,
        0x88 => 0x02C6,
        0x89 => 0x2030,
        0x8A => 0x0160,
        0x8B => 0x2039,
        0x8C => 0x0152,
        0x8E => 0x017D,
        0x91 => 0x2018,
        0x92 => 0x2019,
        0x93 => 0x201C,
        0x94 => 0x201D,
        0x95 => 0x2022,
        0x96 => 0x2013,
        0x97 => 0x2014,
        0x98 => 0x02DC,
        0x99 => 0x2122,
        0x9A => 0x0161,
        0x9B => 0x203A,
        0x9C => 0x0153,
        0x9E => 0x017E,
        0x9F => 0x0178,
        other => other,
    }
}

fn is_legacy_entity(name: &str) -> bool {
    matches!(
        name,
        "amp" | "lt" | "gt" | "quot" | "nbsp" | "copy" | "reg" | "apos"
    )
}

/// Table des entités HTML nommées (extrait de `html.entities.html5`).
fn lookup_named(name: &str) -> Option<char> {
    const TABLE: &[(&str, char)] = &[
        ("amp", '&'),
        ("lt", '<'),
        ("gt", '>'),
        ("quot", '"'),
        ("apos", '\''),
        ("nbsp", '\u{00a0}'),
        ("copy", '©'),
        ("reg", '®'),
        ("trade", '™'),
        ("hellip", '…'),
        ("mdash", '—'),
        ("ndash", '–'),
        ("lsquo", '‘'),
        ("rsquo", '’'),
        ("ldquo", '“'),
        ("rdquo", '”'),
        ("bull", '•'),
        ("deg", '°'),
        ("plusmn", '±'),
        ("times", '×'),
        ("divide", '÷'),
        ("frac12", '½'),
        ("frac14", '¼'),
        ("frac34", '¾'),
        ("sup2", '²'),
        ("sup3", '³'),
        ("micro", 'µ'),
        ("para", '¶'),
        ("sect", '§'),
        ("middot", '·'),
        ("laquo", '«'),
        ("raquo", '»'),
        ("euro", '€'),
        ("pound", '£'),
        ("yen", '¥'),
        ("cent", '¢'),
        ("eacute", 'é'),
        ("egrave", 'è'),
        ("ecirc", 'ê'),
        ("euml", 'ë'),
        ("aacute", 'á'),
        ("agrave", 'à'),
        ("acirc", 'â'),
        ("auml", 'ä'),
        ("atilde", 'ã'),
        ("aring", 'å'),
        ("ccedil", 'ç'),
        ("iacute", 'í'),
        ("igrave", 'ì'),
        ("icirc", 'î'),
        ("iuml", 'ï'),
        ("ntilde", 'ñ'),
        ("oacute", 'ó'),
        ("ograve", 'ò'),
        ("ocirc", 'ô'),
        ("otilde", 'õ'),
        ("ouml", 'ö'),
        ("uacute", 'ú'),
        ("ugrave", 'ù'),
        ("ucirc", 'û'),
        ("uuml", 'ü'),
        ("yacute", 'ý'),
        ("yuml", 'ÿ'),
        ("szlig", 'ß'),
        ("AElig", 'Æ'),
        ("aelig", 'æ'),
        ("OElig", 'Œ'),
        ("oelig", 'œ'),
        ("Ccedil", 'Ç'),
        ("Eacute", 'É'),
        ("Aacute", 'Á'),
        ("Agrave", 'À'),
        ("Acirc", 'Â'),
        ("Auml", 'Ä'),
        ("Iacute", 'Í'),
        ("Oacute", 'Ó'),
        ("Ouml", 'Ö'),
        ("Uacute", 'Ú'),
        ("Uuml", 'Ü'),
        ("Ntilde", 'Ñ'),
    ];
    TABLE.iter().find(|&&(n, _)| n == name).map(|&(_, c)| c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named_entities() {
        assert_eq!(decode_html_entities("&amp;"), "&");
        assert_eq!(decode_html_entities("&lt;tag&gt;"), "<tag>");
        assert_eq!(decode_html_entities("&quot;quoted&quot;"), "\"quoted\"");
        assert_eq!(decode_html_entities("&eacute;"), "é");
        assert_eq!(decode_html_entities("&nbsp;"), "\u{00a0}");
        // Sans point-virgule : entités héritées.
        assert_eq!(decode_html_entities("&amp"), "&");
        assert_eq!(decode_html_entities("&copy 2026"), "© 2026");
        // Une entité inconnue reste telle quelle.
        assert_eq!(decode_html_entities("&notanentity;"), "&notanentity;");
        assert_eq!(decode_html_entities("a & b"), "a & b");
        assert_eq!(decode_html_entities("&"), "&");
    }

    #[test]
    fn numeric_entities() {
        assert_eq!(decode_html_entities("&#233;t&#233;"), "été");
        assert_eq!(decode_html_entities("&#x233;"), "ȳ");
        assert_eq!(decode_html_entities("&#xE9;"), "é");
        assert_eq!(decode_html_entities("&#233"), "é");
        assert_eq!(decode_html_entities("&#x1F600;"), "😀");
        // C1 remappes Windows-1252 (le passage en apostrophe ASCII est fait
        // par `fix_text` via uncurl_quotes).
        assert_eq!(decode_html_entities("&#146;"), "\u{2019}");
        assert_eq!(decode_html_entities("&#x92;"), "\u{2019}");
        // Point de code invalide.
        assert_eq!(decode_html_entities("&#x110000;"), "\u{FFFD}");
    }

    #[test]
    fn double_and_mixed() {
        assert_eq!(decode_html_entities("a &amp;amp; b"), "a &amp; b");
        assert_eq!(decode_html_entities("&lt;b&gt;x&lt;/b&gt;"), "<b>x</b>");
    }
}
