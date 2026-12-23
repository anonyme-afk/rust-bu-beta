//! Feuille de calcul en mémoire : cellules, dépendances, recalcul.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::fmt;

use crate::ast::{CellRef, Dependency, Expr};
use crate::error::{ExcelError, FormulaError};
use crate::eval::evaluate_in;
use crate::parser::parse_formula;
use crate::resolver::Resolver;
use crate::value::Value;

/// Position d'une cellule (colonne et ligne 1-based).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CellPos {
    /// Colonne (1 = A).
    pub col: u32,
    /// Ligne (1 = première ligne).
    pub row: u32,
}

impl CellPos {
    /// Construit une position.
    #[must_use]
    pub const fn new(col: u32, row: u32) -> Self {
        Self { col, row }
    }

    /// Représentation A1 (`A1`, `B7`…).
    #[must_use]
    pub fn to_a1(self) -> String {
        CellRef::new(self.col, self.row).to_a1()
    }
}

impl fmt::Display for CellPos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_a1())
    }
}

/// Contenu saisi dans une cellule.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CellInput {
    /// Cellule vide.
    Empty,
    /// Valeur constante.
    Value(Value),
    /// Formule.
    Formula {
        /// Texte source de la formule.
        source: String,
        /// Arbre syntaxique compilé.
        expr: Expr,
    },
}

/// Cellule : saisie et valeur calculée.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Cell {
    /// Saisie d'origine.
    pub input: CellInput,
    /// Dernière valeur calculée (ou valeur constante).
    pub value: Value,
}

/// Erreur de saisie d'une formule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SheetError {
    /// La formule n'a pas pu être compilée.
    Formula {
        /// Colonne de la cellule.
        col: u32,
        /// Ligne de la cellule.
        row: u32,
        /// Erreur de lexage ou de syntaxe.
        source: FormulaError,
    },
}

impl fmt::Display for SheetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Formula {
                col,
                row,
                source,
            } => write!(
                f,
                "formule invalide en {} : {source}",
                CellPos::new(*col, *row)
            ),
        }
    }
}

impl std::error::Error for SheetError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Formula { source, .. } => Some(source),
        }
    }
}

/// Erreur détectée pendant le recalcul.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecalcError {
    /// Cycle de dépendances entre cellules (référence circulaire).
    CircularReference {
        /// Cellules impliquées dans le cycle.
        cycle: Vec<CellPos>,
    },
}

impl fmt::Display for RecalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CircularReference { cycle } => {
                write!(f, "référence circulaire entre cellules : ")?;
                for (i, pos) in cycle.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{pos}")?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for RecalcError {}

/// Feuille de calcul en mémoire.
///
/// Les formules peuvent référencer d'autres cellules de la même feuille
/// (éventuellement avec le préfixe `NomFeuille!`), des plages et des noms
/// définis (non résolus : `#NAME?`). [`Sheet::recalculate`] calcule l'ordre
/// d'évaluation par tri topologique, détecte les cycles et met à jour les
/// valeurs.
///
/// # Exemple
///
/// ```
/// use formula_engine::{Sheet, Value};
///
/// let mut sheet = Sheet::new("Feuil1");
/// sheet.set_value(1, 1, 10.0); // A1
/// sheet.set_value(1, 2, 20.0); // A2
/// sheet.set_formula(1, 3, "=SUM(A1:A2)").unwrap(); // A3
/// sheet.set_formula(2, 3, "=A3*2").unwrap(); // B3
/// sheet.recalculate().unwrap();
/// assert_eq!(sheet.get_value(1, 3), Value::Number(30.0));
/// assert_eq!(sheet.get_value(2, 3), Value::Number(60.0));
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Sheet {
    name: String,
    cells: BTreeMap<CellPos, Cell>,
}

impl Sheet {
    /// Crée une feuille vide.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            cells: BTreeMap::new(),
        }
    }

    /// Nom de la feuille.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Nombre de cellules renseignées.
    #[must_use]
    pub fn len(&self) -> usize {
        self.cells.len()
    }

    /// Vrai si la feuille ne contient aucune cellule.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    /// Définit une valeur constante (`col` et `row` 1-based).
    ///
    /// # Panics
    ///
    /// Panique si `col` ou `row` vaut 0 ou dépasse les limites d'Excel.
    pub fn set_value(&mut self, col: u32, row: u32, value: impl Into<Value>) {
        let pos = Self::checked_pos(col, row);
        let value = value.into();
        self.cells.insert(
            pos,
            Cell {
                input: CellInput::Value(value.clone()),
                value,
            },
        );
    }

    /// Compile et installe une formule dans une cellule.
    ///
    /// La valeur de la cellule n'est pas calculée immédiatement : appeler
    /// [`Sheet::recalculate`] ensuite.
    ///
    /// # Erreurs
    ///
    /// Retourne [`SheetError::Formula`] si la formule est syntaxiquement
    /// invalide (la cellule n'est pas modifiée).
    pub fn set_formula(&mut self, col: u32, row: u32, formula: &str) -> Result<(), SheetError> {
        let pos = Self::checked_pos(col, row);
        let expr = parse_formula(formula).map_err(|source| SheetError::Formula {
            col,
            row,
            source,
        })?;
        self.cells.insert(
            pos,
            Cell {
                input: CellInput::Formula {
                    source: formula.to_string(),
                    expr,
                },
                value: Value::Empty,
            },
        );
        Ok(())
    }

    /// Installe une formule déjà compilée.
    ///
    /// # Panics
    ///
    /// Panique si `col` ou `row` vaut 0 ou dépasse les limites d'Excel.
    pub fn set_formula_expr(&mut self, col: u32, row: u32, expr: Expr) {
        let pos = Self::checked_pos(col, row);
        let source = expr.to_string();
        self.cells.insert(
            pos,
            Cell {
                input: CellInput::Formula { source, expr },
                value: Value::Empty,
            },
        );
    }

    /// Supprime une cellule.
    pub fn remove(&mut self, col: u32, row: u32) -> Option<Cell> {
        self.cells.remove(&CellPos::new(col, row))
    }

    /// Cellule à cette position, si elle existe.
    #[must_use]
    pub fn cell(&self, col: u32, row: u32) -> Option<&Cell> {
        self.cells.get(&CellPos::new(col, row))
    }

    /// Valeur calculée d'une cellule (`Value::Empty` si absente).
    #[must_use]
    pub fn get_value(&self, col: u32, row: u32) -> Value {
        self.cells
            .get(&CellPos::new(col, row))
            .map(|c| c.value.clone())
            .unwrap_or(Value::Empty)
    }

    /// Positions de toutes les cellules contenant une formule, dans l'ordre
    /// des lignes puis des colonnes.
    #[must_use]
    pub fn formula_cells(&self) -> Vec<CellPos> {
        self.cells
            .iter()
            .filter(|(_, c)| matches!(c.input, CellInput::Formula { .. }))
            .map(|(p, _)| *p)
            .collect()
    }

    /// Recalcule toutes les formules de la feuille.
    ///
    /// Les cellules sont évaluées dans l'ordre de leurs dépendances. Les
    /// formules sans dépendance de formule sont évaluées en premier.
    ///
    /// # Erreurs
    ///
    /// Retourne [`RecalcError::CircularReference`] si les dépendances
    /// forment un cycle (y compris une auto-référence). Dans ce cas, aucune
    /// valeur n'est mise à jour.
    pub fn recalculate(&mut self) -> Result<(), RecalcError> {
        let formula_positions = self.formula_cells();
        let formula_set: HashSet<CellPos> = formula_positions.iter().copied().collect();

        // Dépendances cellule par cellule, limitées à cette feuille.
        let mut deps_map: HashMap<CellPos, Vec<CellPos>> = HashMap::new();
        for &pos in &formula_positions {
            let Some(cell) = self.cells.get(&pos) else {
                continue;
            };
            let CellInput::Formula { expr, .. } = &cell.input else {
                continue;
            };
            let mut deps = Vec::new();
            for dep in expr.dependencies(Some(&self.name)) {
                match dep {
                    Dependency::Cell { sheet, col, row } => {
                        if sheet.as_deref() == Some(self.name.as_str()) {
                            deps.push(CellPos::new(col, row));
                        }
                    }
                    Dependency::Range {
                        sheet,
                        start_col,
                        start_row,
                        end_col,
                        end_row,
                    } => {
                        if sheet.as_deref() == Some(self.name.as_str()) {
                            for row in start_row..=end_row {
                                for col in start_col..=end_col {
                                    deps.push(CellPos::new(col, row));
                                }
                            }
                        }
                    }
                    Dependency::Name(_) => {}
                }
            }
            deps.sort_unstable();
            deps.dedup();
            deps_map.insert(pos, deps);
        }

        // Graphe : dépendance (formule) -> dépendants.
        let mut indegree: HashMap<CellPos, usize> = HashMap::new();
        let mut dependents: HashMap<CellPos, Vec<CellPos>> = HashMap::new();
        for &pos in &formula_positions {
            let mut indeg = 0_usize;
            if let Some(deps) = deps_map.get(&pos) {
                for &dep in deps {
                    if formula_set.contains(&dep) {
                        indeg += 1;
                        dependents.entry(dep).or_default().push(pos);
                    }
                }
            }
            indegree.insert(pos, indeg);
        }

        // Tri topologique de Kahn, déterministe (file initialisée dans
        // l'ordre des positions).
        let mut queue: VecDeque<CellPos> = formula_positions
            .iter()
            .copied()
            .filter(|p| indegree.get(p).copied().unwrap_or(0) == 0)
            .collect();
        let mut order: Vec<CellPos> = Vec::with_capacity(formula_positions.len());
        while let Some(pos) = queue.pop_front() {
            order.push(pos);
            if let Some(children) = dependents.get(&pos) {
                for &child in children {
                    if let Some(entry) = indegree.get_mut(&child) {
                        *entry = entry.saturating_sub(1);
                        if *entry == 0 {
                            queue.push_back(child);
                        }
                    }
                }
            }
        }

        if order.len() != formula_positions.len() {
            let cycle = formula_positions
                .iter()
                .copied()
                .filter(|p| indegree.get(p).copied().unwrap_or(0) > 0)
                .collect();
            return Err(RecalcError::CircularReference { cycle });
        }

        // Évaluation dans l'ordre topologique.
        for pos in order {
            let value = {
                let Some(cell) = self.cells.get(&pos) else {
                    continue;
                };
                let CellInput::Formula { expr, .. } = &cell.input else {
                    continue;
                };
                let resolver = SheetResolver { sheet: self };
                evaluate_in(expr, &resolver, Some(&self.name))
            };
            if let Some(cell) = self.cells.get_mut(&pos) {
                cell.value = value;
            }
        }
        Ok(())
    }

    fn checked_pos(col: u32, row: u32) -> CellPos {
        assert!(
            (1..=CellRef::MAX_COL).contains(&col),
            "colonne hors limites Excel : {col}"
        );
        assert!(
            (1..=CellRef::MAX_ROW).contains(&row),
            "ligne hors limites Excel : {row}"
        );
        CellPos::new(col, row)
    }
}

struct SheetResolver<'a> {
    sheet: &'a Sheet,
}

impl Resolver for SheetResolver<'_> {
    fn cell(&self, sheet: Option<&str>, col: u32, row: u32) -> Value {
        match sheet {
            Some(name) if name != self.sheet.name => Value::Error(ExcelError::Ref),
            _ => self.sheet.get_value(col, row),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_and_formulas() {
        let mut s = Sheet::new("Feuil1");
        assert!(s.is_empty());
        s.set_value(1, 1, 10.0);
        s.set_value(1, 2, 20.0);
        s.set_formula(1, 3, "=SUM(A1:A2)").unwrap();
        s.set_formula(2, 3, "=A3*2").unwrap();
        assert_eq!(s.len(), 4);
        assert_eq!(s.get_value(1, 3), Value::Empty);
        s.recalculate().unwrap();
        assert_eq!(s.get_value(1, 3), Value::Number(30.0));
        assert_eq!(s.get_value(2, 3), Value::Number(60.0));
        assert_eq!(s.cell(1, 3).unwrap().input, CellInput::Formula {
            source: "=SUM(A1:A2)".into(),
            expr: parse_formula("=SUM(A1:A2)").unwrap()
        });
        assert_eq!(s.formula_cells(), vec![CellPos::new(1, 3), CellPos::new(2, 3)]);
        assert_eq!(CellPos::new(2, 3).to_string(), "B3");
    }

    #[test]
    fn update_and_remove() {
        let mut s = Sheet::new("F");
        s.set_value(1, 1, 5.0);
        s.set_formula(1, 2, "=A1*2").unwrap();
        s.recalculate().unwrap();
        assert_eq!(s.get_value(1, 2), Value::Number(10.0));
        s.set_value(1, 1, 7.0);
        s.recalculate().unwrap();
        assert_eq!(s.get_value(1, 2), Value::Number(14.0));
        // Remplacer une formule par une valeur.
        s.set_value(1, 2, "texte");
        assert_eq!(s.get_value(1, 2), Value::Text("texte".into()));
        assert!(s.remove(1, 2).is_some());
        assert_eq!(s.get_value(1, 2), Value::Empty);
    }

    #[test]
    fn circular_reference() {
        let mut s = Sheet::new("F");
        s.set_formula(1, 1, "=B1").unwrap();
        s.set_formula(2, 1, "=A1").unwrap();
        let err = s.recalculate().unwrap_err();
        match &err {
            RecalcError::CircularReference { cycle } => {
                assert_eq!(cycle, &vec![CellPos::new(1, 1), CellPos::new(2, 1)]);
            }
        }
        assert!(err.to_string().contains("A1"));
    }

    #[test]
    fn self_reference_and_indirect_cycle() {
        let mut s = Sheet::new("F");
        s.set_formula(1, 1, "=A1+1").unwrap();
        assert!(matches!(
            s.recalculate(),
            Err(RecalcError::CircularReference { .. })
        ));

        let mut s = Sheet::new("F");
        s.set_formula(1, 1, "=SUM(A2:A3)").unwrap();
        s.set_formula(1, 2, "=B1").unwrap();
        s.set_formula(2, 1, "=C1").unwrap();
        // A1 -> A2 -> B1 -> C1? Non : C1 est vide ; B1 n'existe pas comme
        // formule. On construit un vrai cycle : A1 dépend de A2, A2 de B1,
        // B1 de A1.
        s.set_formula(2, 1, "=A1").unwrap();
        assert!(matches!(
            s.recalculate(),
            Err(RecalcError::CircularReference { .. })
        ));
    }

    #[test]
    fn parse_error_does_not_modify_cell() {
        let mut s = Sheet::new("F");
        s.set_value(1, 1, 1.0);
        let err = s.set_formula(1, 1, "=SUM(").unwrap_err();
        assert!(err.to_string().contains("A1"));
        assert_eq!(s.get_value(1, 1), Value::Number(1.0));
    }

    #[test]
    fn sheet_qualified_same_sheet() {
        let mut s = Sheet::new("Data");
        s.set_value(1, 1, 4.0);
        s.set_formula(2, 1, "=Data!A1*2").unwrap();
        s.set_formula(3, 1, "=Autre!A1").unwrap();
        s.recalculate().unwrap();
        assert_eq!(s.get_value(2, 1), Value::Number(8.0));
        assert_eq!(s.get_value(3, 1), Value::Error(ExcelError::Ref));
    }

    #[test]
    #[should_panic]
    fn zero_column_panics() {
        let mut s = Sheet::new("F");
        s.set_value(0, 1, 1.0);
    }
}
