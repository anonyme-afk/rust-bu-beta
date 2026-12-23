//! Analyse lexicale des formules de tableur.

use crate::error::{ExcelError, LexError};

/// Ponctuation et opérateurs reconnus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Punct {
    /// `+`
    Plus,
    /// `-`
    Minus,
    /// `*`
    Star,
    /// `/`
    Slash,
    /// `^`
    Caret,
    /// `&`
    Ampersand,
    /// `%`
    Percent,
    /// `(`
    LParen,
    /// `)`
    RParen,
    /// `,`
    Comma,
    /// `;`
    Semicolon,
    /// `:`
    Colon,
    /// `!`
    Bang,
    /// `=`
    Eq,
    /// `<>`
    Ne,
    /// `<`
    Lt,
    /// `<=`
    Le,
    /// `>`
    Gt,
    /// `>=`
    Ge,
    /// `{`
    LBrace,
    /// `}`
    RBrace,
}

/// Type de jeton.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TokenKind {
    /// Nombre littéral.
    Number(f64),
    /// Chaîne littérale (guillemets déjà décodés).
    String(String),
    /// Booléen `TRUE` / `FALSE`.
    Bool(bool),
    /// Erreur Excel littérale (`#DIV/0!`, …).
    Error(ExcelError),
    /// Identifiant : référence, nom défini ou fonction.
    Ident(String),
    /// Identifiant entre apostrophes (nom de feuille).
    QuotedIdent(String),
    /// Ponctuation ou opérateur.
    Punct(Punct),
}

/// Jeton avec sa position dans la source.
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    /// Type du jeton.
    pub kind: TokenKind,
    /// Position (octets) du début du jeton.
    pub start: usize,
    /// Position (octets) de fin (exclue).
    pub end: usize,
}

/// Découpe une formule en jetons.
///
/// Le `=` initial est ignoré s'il est présent.
///
/// # Erreurs
///
/// Retourne une [`LexError`] pour un caractère inconnu, une chaîne non
/// fermée ou un nombre mal formé.
pub fn tokenize(input: &str) -> Result<Vec<Token>, LexError> {
    let mut tokens = Vec::new();
    let bytes = input.as_bytes();
    let mut i = 0;
    // Un '=' en tête de formule est facultatif.
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    if i < bytes.len() && bytes[i] == b'=' {
        i += 1;
    }
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        let start = i;
        match b {
            b'+' => push_punct(&mut tokens, Punct::Plus, start, i + 1, &mut i),
            b'-' => push_punct(&mut tokens, Punct::Minus, start, i + 1, &mut i),
            b'*' => push_punct(&mut tokens, Punct::Star, start, i + 1, &mut i),
            b'/' => push_punct(&mut tokens, Punct::Slash, start, i + 1, &mut i),
            b'^' => push_punct(&mut tokens, Punct::Caret, start, i + 1, &mut i),
            b'&' => push_punct(&mut tokens, Punct::Ampersand, start, i + 1, &mut i),
            b'%' => push_punct(&mut tokens, Punct::Percent, start, i + 1, &mut i),
            b'(' => push_punct(&mut tokens, Punct::LParen, start, i + 1, &mut i),
            b')' => push_punct(&mut tokens, Punct::RParen, start, i + 1, &mut i),
            b',' => push_punct(&mut tokens, Punct::Comma, start, i + 1, &mut i),
            b';' => push_punct(&mut tokens, Punct::Semicolon, start, i + 1, &mut i),
            b':' => push_punct(&mut tokens, Punct::Colon, start, i + 1, &mut i),
            b'!' => push_punct(&mut tokens, Punct::Bang, start, i + 1, &mut i),
            b'{' => push_punct(&mut tokens, Punct::LBrace, start, i + 1, &mut i),
            b'}' => push_punct(&mut tokens, Punct::RBrace, start, i + 1, &mut i),
            b'=' => push_punct(&mut tokens, Punct::Eq, start, i + 1, &mut i),
            b'<' => {
                if i + 1 < bytes.len() && bytes[i + 1] == b'>' {
                    push_punct(&mut tokens, Punct::Ne, start, i + 2, &mut i);
                } else if i + 1 < bytes.len() && bytes[i + 1] == b'=' {
                    push_punct(&mut tokens, Punct::Le, start, i + 2, &mut i);
                } else {
                    push_punct(&mut tokens, Punct::Lt, start, i + 1, &mut i);
                }
            }
            b'>' => {
                if i + 1 < bytes.len() && bytes[i + 1] == b'=' {
                    push_punct(&mut tokens, Punct::Ge, start, i + 2, &mut i);
                } else {
                    push_punct(&mut tokens, Punct::Gt, start, i + 1, &mut i);
                }
            }
            b'"' => {
                let (s, end) = lex_string(input, i)?;
                tokens.push(Token {
                    kind: TokenKind::String(s),
                    start,
                    end,
                });
                i = end;
            }
            b'\'' => {
                let (s, end) = lex_quoted_ident(input, i)?;
                tokens.push(Token {
                    kind: TokenKind::QuotedIdent(s),
                    start,
                    end,
                });
                i = end;
            }
            b'#' => {
                let (err, end) = lex_error(input, i)?;
                tokens.push(Token {
                    kind: TokenKind::Error(err),
                    start,
                    end,
                });
                i = end;
            }
            b'0'..=b'9' | b'.' => {
                let (n, end) = lex_number(input, i)?;
                tokens.push(Token {
                    kind: TokenKind::Number(n),
                    start,
                    end,
                });
                i = end;
            }
            _ => {
                let ch = input[i..].chars().next().ok_or_else(|| LexError {
                    position: i,
                    message: "caractère inattendu".into(),
                })?;
                if ch.is_alphabetic() || ch == '_' || ch == '$' {
                    let mut end = i + ch.len_utf8();
                    while end < input.len() {
                        let c = input[end..].chars().next().unwrap_or('\0');
                        if c.is_alphanumeric() || matches!(c, '_' | '.' | '$') {
                            end += c.len_utf8();
                        } else {
                            break;
                        }
                    }
                    let word = &input[i..end];
                    let upper = word.to_ascii_uppercase();
                    let kind = match upper.as_str() {
                        "TRUE" => TokenKind::Bool(true),
                        "FALSE" => TokenKind::Bool(false),
                        _ => TokenKind::Ident(word.to_string()),
                    };
                    tokens.push(Token {
                        kind,
                        start,
                        end,
                    });
                    i = end;
                } else {
                    return Err(LexError {
                        position: i,
                        message: format!("caractère inattendu {ch:?}"),
                    });
                }
            }
        }
    }
    Ok(tokens)
}

fn push_punct(tokens: &mut Vec<Token>, p: Punct, start: usize, end: usize, i: &mut usize) {
    tokens.push(Token {
        kind: TokenKind::Punct(p),
        start,
        end,
    });
    *i = end;
}

fn lex_string(input: &str, start: usize) -> Result<(String, usize), LexError> {
    let mut out = String::new();
    let mut chars = input[start + 1..].char_indices();
    while let Some((offset, ch)) = chars.next() {
        match ch {
            '"' => {
                // Guillemet doublé → guillemet littéral.
                if let Some((_, '"')) = chars.clone().next() {
                    chars.next();
                    out.push('"');
                } else {
                    return Ok((out, start + 1 + offset + 1));
                }
            }
            other => out.push(other),
        }
    }
    Err(LexError {
        position: start,
        message: "chaîne non fermée".into(),
    })
}

fn lex_quoted_ident(input: &str, start: usize) -> Result<(String, usize), LexError> {
    let mut out = String::new();
    let mut chars = input[start + 1..].char_indices();
    while let Some((offset, ch)) = chars.next() {
        match ch {
            '\'' => {
                if let Some((_, '\'')) = chars.clone().next() {
                    chars.next();
                    out.push('\'');
                } else {
                    return Ok((out, start + 1 + offset + 1));
                }
            }
            other => out.push(other),
        }
    }
    Err(LexError {
        position: start,
        message: "identifiant entre apostrophes non fermé".into(),
    })
}

fn lex_error(input: &str, start: usize) -> Result<(ExcelError, usize), LexError> {
    let rest = &input[start..];
    // Les littéraux d'erreur sont ASCII ; on compare sans tenir compte de la casse.
    let upper = rest.to_ascii_uppercase();
    for candidate in [
        "#NULL!", "#DIV/0!", "#VALUE!", "#REF!", "#NAME?", "#NUM!", "#N/A",
    ] {
        if upper.starts_with(candidate) {
            let err = ExcelError::parse(candidate).ok_or_else(|| LexError {
                position: start,
                message: "erreur Excel inconnue".into(),
            })?;
            return Ok((err, start + candidate.len()));
        }
    }
    Err(LexError {
        position: start,
        message: "littéral d'erreur Excel inconnu".into(),
    })
}

fn lex_number(input: &str, start: usize) -> Result<(f64, usize), LexError> {
    let bytes = input.as_bytes();
    let mut i = start;
    let mut digits = false;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
        digits = true;
    }
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
            digits = true;
        }
    }
    if !digits {
        return Err(LexError {
            position: start,
            message: "nombre mal formé".into(),
        });
    }
    if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        let mut j = i + 1;
        if j < bytes.len() && (bytes[j] == b'+' || bytes[j] == b'-') {
            j += 1;
        }
        let exp_start = j;
        while j < bytes.len() && bytes[j].is_ascii_digit() {
            j += 1;
        }
        if j > exp_start {
            i = j;
        } else {
            return Err(LexError {
                position: start,
                message: "exposant mal formé".into(),
            });
        }
    }
    let text = &input[start..i];
    let n: f64 = text.parse().map_err(|_| LexError {
        position: start,
        message: format!("nombre invalide : {text}"),
    })?;
    Ok((n, i))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(input: &str) -> Vec<TokenKind> {
        tokenize(input).unwrap().into_iter().map(|t| t.kind).collect()
    }

    #[test]
    fn simple_formula() {
        assert_eq!(
            kinds("=SUM(A1:B2)*2"),
            vec![
                TokenKind::Ident("SUM".into()),
                TokenKind::Punct(Punct::LParen),
                TokenKind::Ident("A1".into()),
                TokenKind::Punct(Punct::Colon),
                TokenKind::Ident("B2".into()),
                TokenKind::Punct(Punct::RParen),
                TokenKind::Punct(Punct::Star),
                TokenKind::Number(2.0),
            ]
        );
    }

    #[test]
    fn numbers_and_strings() {
        assert_eq!(
            kinds("1.5 + .25 + 1e3 + 2.5E-2"),
            vec![
                TokenKind::Number(1.5),
                TokenKind::Punct(Punct::Plus),
                TokenKind::Number(0.25),
                TokenKind::Punct(Punct::Plus),
                TokenKind::Number(1000.0),
                TokenKind::Punct(Punct::Plus),
                TokenKind::Number(0.025),
            ]
        );
        assert_eq!(
            kinds("\"a\"\"b\""),
            vec![TokenKind::String("a\"b".into())]
        );
    }

    #[test]
    fn errors_booleans_and_quoted() {
        assert_eq!(
            kinds("#div/0! + #N/A + TRUE + false"),
            vec![
                TokenKind::Error(ExcelError::Div0),
                TokenKind::Punct(Punct::Plus),
                TokenKind::Error(ExcelError::Na),
                TokenKind::Punct(Punct::Plus),
                TokenKind::Bool(true),
                TokenKind::Punct(Punct::Plus),
                TokenKind::Bool(false),
            ]
        );
        assert_eq!(
            kinds("'Mon ''onglet'''!A1"),
            vec![
                TokenKind::QuotedIdent("Mon 'onglet'".into()),
                TokenKind::Punct(Punct::Bang),
                TokenKind::Ident("A1".into()),
            ]
        );
    }

    #[test]
    fn operators() {
        assert_eq!(
            kinds("<= >= <> < > = & %"),
            vec![
                TokenKind::Punct(Punct::Le),
                TokenKind::Punct(Punct::Ge),
                TokenKind::Punct(Punct::Ne),
                TokenKind::Punct(Punct::Lt),
                TokenKind::Punct(Punct::Gt),
                TokenKind::Punct(Punct::Eq),
                TokenKind::Punct(Punct::Ampersand),
                TokenKind::Punct(Punct::Percent),
            ]
        );
    }

    #[test]
    fn lex_errors() {
        assert!(matches!(tokenize("\"abc"), Err(LexError { .. })));
        assert!(matches!(tokenize("'abc"), Err(LexError { .. })));
        assert!(matches!(tokenize("#FOO!"), Err(LexError { .. })));
        assert!(matches!(tokenize("1e"), Err(LexError { .. })));
        assert!(matches!(tokenize("~"), Err(LexError { .. })));
        let err = tokenize("\"abc").unwrap_err();
        assert!(err.to_string().contains("position"));
    }
}
