//! Analyse syntaxique (parseur) des formules de tableur.
//!
//! Grammaire (précédence croissante) :
//!
//! ```text
//! formule     := comparaison
//! comparaison := concat (('=' | '<>' | '<' | '<=' | '>' | '>=') concat)*
//! concat      := additive ('&' additive)*
//! additive    := multiplicative (('+' | '-') multiplicative)*
//! multiplicative := puissance (('*' | '/') puissance)*
//! puissance   := unaire ('^' unaire)*          (associatif à gauche)
//! unaire      := ('+' | '-') unaire | postfixe
//! postfixe    := primaire ('%')*
//! primaire    := nombre | chaîne | booléen | erreur | '(' formule ')'
//!              | appel | référence | plage | nom
//! appel       := IDENT '(' (formule (',' formule)*)? ')'
//! référence   := [feuille '!'] CELLULE
//! plage       := [feuille '!'] CELLULE ':' CELLULE
//! ```

use crate::ast::{BinaryOp, CellRef, Expr, Reference, UnaryOp};
use crate::error::{FormulaError, ParseError};
use crate::lexer::{tokenize, Punct, Token, TokenKind};

/// Analyse une formule et retourne son arbre syntaxique.
///
/// Le `=` initial est facultatif.
///
/// # Erreurs
///
/// Retourne [`FormulaError::Lex`] ou [`FormulaError::Parse`].
///
/// ```
/// use formula_engine::parse_formula;
///
/// let expr = parse_formula("=SUM(A1:A10)*2").unwrap();
/// assert_eq!(expr.to_string(), "SUM(A1:A10)*2");
/// assert!(parse_formula("SUM(").is_err());
/// ```
pub fn parse_formula(input: &str) -> Result<Expr, FormulaError> {
    let tokens = tokenize(input)?;
    let mut parser = Parser {
        tokens,
        pos: 0,
        input_len: input.len(),
        depth: 0,
    };
    if parser.at_end() {
        return Err(parser.error("formule vide"));
    }
    let expr = parser.parse_comparison()?;
    if !parser.at_end() {
        return Err(parser.error("jeton inattendu en fin de formule"));
    }
    Ok(expr)
}

/// Profondeur maximale d'imbrication (parenthèses, appels, opérateurs
/// unaires chaînés). Au-delà, la formule est rejetée proprement au lieu de
/// provoquer un débordement de pile. La valeur de 64 correspond à la limite
/// documentée par Excel pour l'imbrication des fonctions.
const MAX_DEPTH: u32 = 64;

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    input_len: usize,
    depth: u32,
}

impl Parser {
    fn at_end(&self) -> bool {
        self.pos >= self.tokens.len()
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn peek_punct(&self) -> Option<Punct> {
        match self.peek().map(|t| &t.kind) {
            Some(TokenKind::Punct(p)) => Some(*p),
            _ => None,
        }
    }

    fn position(&self) -> usize {
        self.peek().map_or(self.input_len, |t| t.start)
    }

    fn error(&self, message: impl Into<String>) -> FormulaError {
        FormulaError::Parse(ParseError {
            position: self.position(),
            message: message.into(),
        })
    }

    fn next(&mut self) -> Option<Token> {
        let tok = self.tokens.get(self.pos).cloned();
        if tok.is_some() {
            self.pos += 1;
        }
        tok
    }

    fn expect_punct(&mut self, punct: Punct, what: &str) -> Result<(), FormulaError> {
        match self.peek_punct() {
            Some(p) if p == punct => {
                self.pos += 1;
                Ok(())
            }
            _ => Err(self.error(format!("{what} attendu"))),
        }
    }

    fn parse_comparison(&mut self) -> Result<Expr, FormulaError> {
        let mut left = self.parse_concat()?;
        while let Some(op) = self.peek_punct().and_then(|p| match p {
            Punct::Eq => Some(BinaryOp::Eq),
            Punct::Ne => Some(BinaryOp::Ne),
            Punct::Lt => Some(BinaryOp::Lt),
            Punct::Le => Some(BinaryOp::Le),
            Punct::Gt => Some(BinaryOp::Gt),
            Punct::Ge => Some(BinaryOp::Ge),
            _ => None,
        }) {
            self.pos += 1;
            let right = self.parse_concat()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_concat(&mut self) -> Result<Expr, FormulaError> {
        let mut left = self.parse_additive()?;
        while self.peek_punct() == Some(Punct::Ampersand) {
            self.pos += 1;
            let right = self.parse_additive()?;
            left = Expr::Binary {
                op: BinaryOp::Concat,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_additive(&mut self) -> Result<Expr, FormulaError> {
        let mut left = self.parse_multiplicative()?;
        while let Some(op) = match self.peek_punct() {
            Some(Punct::Plus) => Some(BinaryOp::Add),
            Some(Punct::Minus) => Some(BinaryOp::Sub),
            _ => None,
        } {
            self.pos += 1;
            let right = self.parse_multiplicative()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_multiplicative(&mut self) -> Result<Expr, FormulaError> {
        let mut left = self.parse_power()?;
        while let Some(op) = match self.peek_punct() {
            Some(Punct::Star) => Some(BinaryOp::Mul),
            Some(Punct::Slash) => Some(BinaryOp::Div),
            _ => None,
        } {
            self.pos += 1;
            let right = self.parse_power()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_power(&mut self) -> Result<Expr, FormulaError> {
        let mut left = self.parse_unary()?;
        while self.peek_punct() == Some(Punct::Caret) {
            self.pos += 1;
            let right = self.parse_unary()?;
            left = Expr::Binary {
                op: BinaryOp::Pow,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, FormulaError> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(self.error("expression trop imbriquée"));
        }
        let result = self.parse_unary_inner();
        self.depth -= 1;
        result
    }

    fn parse_unary_inner(&mut self) -> Result<Expr, FormulaError> {
        match self.peek_punct() {
            Some(Punct::Plus) => {
                self.pos += 1;
                let operand = self.parse_unary()?;
                Ok(Expr::Unary {
                    op: UnaryOp::Plus,
                    operand: Box::new(operand),
                })
            }
            Some(Punct::Minus) => {
                self.pos += 1;
                let operand = self.parse_unary()?;
                Ok(Expr::Unary {
                    op: UnaryOp::Neg,
                    operand: Box::new(operand),
                })
            }
            _ => self.parse_postfix(),
        }
    }

    fn parse_postfix(&mut self) -> Result<Expr, FormulaError> {
        let mut expr = self.parse_primary()?;
        while self.peek_punct() == Some(Punct::Percent) {
            self.pos += 1;
            expr = Expr::Percent(Box::new(expr));
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expr, FormulaError> {
        let token = self
            .next()
            .ok_or_else(|| self.error("expression attendue"))?;
        match token.kind {
            TokenKind::Number(n) => Ok(Expr::Number(n)),
            TokenKind::String(s) => Ok(Expr::String(s)),
            TokenKind::Bool(b) => {
                if self.peek_punct() == Some(Punct::LParen) {
                    // `TRUE()` / `FALSE()` : appel de fonction sans argument.
                    let name = if b { "TRUE" } else { "FALSE" };
                    let args = self.parse_call_arguments()?;
                    Ok(Expr::Call {
                        name: name.to_string(),
                        args,
                    })
                } else {
                    Ok(Expr::Bool(b))
                }
            }
            TokenKind::Error(e) => Ok(Expr::Error(e)),
            TokenKind::Punct(Punct::LParen) => {
                let expr = self.parse_comparison()?;
                self.expect_punct(Punct::RParen, "')'")?;
                Ok(expr)
            }
            TokenKind::Ident(name) => self.parse_ident_primary(name),
            TokenKind::QuotedIdent(sheet) => {
                self.expect_punct(Punct::Bang, "'!' après le nom de feuille")?;
                self.parse_reference_tail(Some(sheet))
            }
            TokenKind::Punct(p) => Err(self.error(format!("jeton inattendu : {p:?}"))),
        }
    }

    fn parse_ident_primary(&mut self, name: String) -> Result<Expr, FormulaError> {
        // Appel de fonction.
        if self.peek_punct() == Some(Punct::LParen) {
            let args = self.parse_call_arguments()?;
            return Ok(Expr::Call { name, args });
        }
        // Feuille non citée : `Feuil1!A1`.
        if self.peek_punct() == Some(Punct::Bang) {
            self.pos += 1;
            return self.parse_reference_tail(Some(name));
        }
        // Référence de cellule ou plage.
        if let Some(cell) = CellRef::parse(&name) {
            if self.peek_punct() == Some(Punct::Colon) {
                self.pos += 1;
                let end = self.expect_cell_ref()?;
                return Ok(Expr::Range {
                    sheet: None,
                    start: cell,
                    end,
                });
            }
            return Ok(Expr::Reference(Reference { sheet: None, cell }));
        }
        // Nom défini.
        Ok(Expr::Name(name))
    }

    fn parse_call_arguments(&mut self) -> Result<Vec<Expr>, FormulaError> {
        self.expect_punct(Punct::LParen, "'('")?;
        let mut args = Vec::new();
        if self.peek_punct() != Some(Punct::RParen) {
            loop {
                args.push(self.parse_comparison()?);
                if self.peek_punct() == Some(Punct::Comma) {
                    self.pos += 1;
                    continue;
                }
                break;
            }
        }
        self.expect_punct(Punct::RParen, "')'")?;
        Ok(args)
    }

    fn parse_reference_tail(&mut self, sheet: Option<String>) -> Result<Expr, FormulaError> {
        let start = self.expect_cell_ref()?;
        if self.peek_punct() == Some(Punct::Colon) {
            self.pos += 1;
            let end = self.expect_cell_ref()?;
            return Ok(Expr::Range { sheet, start, end });
        }
        Ok(Expr::Reference(Reference { sheet, cell: start }))
    }

    fn expect_cell_ref(&mut self) -> Result<CellRef, FormulaError> {
        match self.next() {
            Some(Token {
                kind: TokenKind::Ident(name),
                ..
            }) => CellRef::parse(&name)
                .ok_or_else(|| self.error(format!("référence de cellule invalide : {name}"))),
            _ => Err(self.error("référence de cellule attendue")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::Dependency;

    #[test]
    fn arithmetic_precedence() {
        let expr = parse_formula("1+2*3").unwrap();
        assert_eq!(
            expr,
            Expr::Binary {
                op: BinaryOp::Add,
                left: Box::new(Expr::Number(1.0)),
                right: Box::new(Expr::Binary {
                    op: BinaryOp::Mul,
                    left: Box::new(Expr::Number(2.0)),
                    right: Box::new(Expr::Number(3.0)),
                }),
            }
        );
        assert_eq!(parse_formula("(1+2)*3").unwrap().to_string(), "(1+2)*3");
    }

    #[test]
    fn excel_unary_and_power() {
        // En Excel, l'opposé s'applique avant la puissance : -2^2 = 4.
        let expr = parse_formula("-2^2").unwrap();
        assert_eq!(
            expr,
            Expr::Binary {
                op: BinaryOp::Pow,
                left: Box::new(Expr::Unary {
                    op: UnaryOp::Neg,
                    operand: Box::new(Expr::Number(2.0)),
                }),
                right: Box::new(Expr::Number(2.0)),
            }
        );
        assert_eq!(parse_formula("2^-1").unwrap().to_string(), "2^-1");
        assert_eq!(parse_formula("50%").unwrap().to_string(), "50%");
        assert_eq!(parse_formula("1+2%").unwrap().to_string(), "1+2%");
    }

    #[test]
    fn power_is_left_associative() {
        let expr = parse_formula("2^3^2").unwrap();
        assert_eq!(
            expr,
            Expr::Binary {
                op: BinaryOp::Pow,
                left: Box::new(Expr::Binary {
                    op: BinaryOp::Pow,
                    left: Box::new(Expr::Number(2.0)),
                    right: Box::new(Expr::Number(3.0)),
                }),
                right: Box::new(Expr::Number(2.0)),
            }
        );
        assert_eq!(expr.to_string(), "2^3^2");
    }

    #[test]
    fn calls_ranges_sheets_names() {
        let expr = parse_formula("SUM(A1:B2, $C$3, Data!D4)").unwrap();
        let deps = expr.dependencies(Some("Main"));
        assert_eq!(
            deps,
            vec![
                Dependency::Range {
                    sheet: Some("Main".into()),
                    start_col: 1,
                    start_row: 1,
                    end_col: 2,
                    end_row: 2,
                },
                Dependency::Cell {
                    sheet: Some("Main".into()),
                    col: 3,
                    row: 3,
                },
                Dependency::Cell {
                    sheet: Some("Data".into()),
                    col: 4,
                    row: 4,
                },
            ]
        );
        let quoted = parse_formula("'Mon onglet'!A1:B2").unwrap();
        assert_eq!(quoted.to_string(), "'Mon onglet'!A1:B2");
        let name = parse_formula("TaxRate*100").unwrap();
        assert!(matches!(&name, Expr::Binary { left, .. } if matches!(**left, Expr::Name(_))));
    }

    #[test]
    fn booleans_errors_strings() {
        assert_eq!(parse_formula("TRUE").unwrap(), Expr::Bool(true));
        assert_eq!(parse_formula("false").unwrap(), Expr::Bool(false));
        assert_eq!(
            parse_formula("#DIV/0!").unwrap(),
            Expr::Error(crate::ExcelError::Div0)
        );
        assert_eq!(
            parse_formula("\"a\"\"b\"").unwrap(),
            Expr::String("a\"b".into())
        );
        assert_eq!(
            parse_formula("=IF(A1>0,\"oui\",\"non\")")
                .unwrap()
                .to_string(),
            "IF(A1>0,\"oui\",\"non\")"
        );
    }

    #[test]
    fn syntax_errors() {
        for bad in [
            "",
            "1+",
            "(1+2",
            "SUM(A1,",
            "SUM A1",
            "1 2",
            "A1:",
            "A1:B2:C3",
            "'feuille'A1",
            "SUM(1))",
            "1+*2",
        ] {
            assert!(parse_formula(bad).is_err(), "devrait échouer : {bad:?}");
        }
        let err = parse_formula("1+").unwrap_err();
        assert!(err.to_string().contains("syntaxe"));
    }
}
