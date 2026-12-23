//! Accès aux cellules et aux plages lors de l'évaluation.

use std::collections::HashMap;

use crate::ast::CellRef;
use crate::value::Value;

/// Source de données pour l'évaluateur : cellules, plages et noms définis.
///
/// Implémentez ce trait pour brancher le moteur sur votre propre modèle de
/// données (base de données, API, `HashMap`, etc.).
///
/// Une implémentation simple en mémoire est fournie : [`MapResolver`].
pub trait Resolver {
    /// Valeur d'une cellule. `sheet` vaut `None` pour la feuille courante.
    ///
    /// Retourner [`Value::Empty`] pour une cellule non renseignée et
    /// [`Value::Error(ExcelError::Ref)`](crate::ExcelError::Ref) pour une
    /// feuille inconnue.
    fn cell(&self, sheet: Option<&str>, col: u32, row: u32) -> Value;

    /// Valeur d'un nom défini (constante nommée, plage nommée…).
    ///
    /// Par défaut, aucun nom n'est défini (`#NAME?`).
    fn defined_name(&self, _name: &str) -> Option<Value> {
        None
    }

    /// Valeurs d'une plage rectangulaire, ligne par ligne (ordre : ligne 1
    /// de gauche à droite, puis ligne 2, …).
    ///
    /// L'implémentation par défaut interroge [`Resolver::cell`] pour chaque
    /// cellule de la plage.
    fn range(&self, sheet: Option<&str>, start: CellRef, end: CellRef) -> Vec<Value> {
        let (c0, c1) = (start.col.min(end.col), start.col.max(end.col));
        let (r0, r1) = (start.row.min(end.row), start.row.max(end.row));
        let mut values = Vec::with_capacity(((c1 - c0 + 1) * (r1 - r0 + 1)) as usize);
        for row in r0..=r1 {
            for col in c0..=c1 {
                values.push(self.cell(sheet, col, row));
            }
        }
        values
    }
}

/// Implémentation en mémoire : une table `(colonne, ligne) -> valeur` pour la
/// feuille courante.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MapResolver {
    /// Cellules de la feuille courante (colonnes et lignes 1-based).
    pub cells: HashMap<(u32, u32), Value>,
    /// Noms définis.
    pub names: HashMap<String, Value>,
}

impl MapResolver {
    /// Crée un résolveur vide.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Définit une cellule (`col` et `row` 1-based).
    pub fn set(&mut self, col: u32, row: u32, value: impl Into<Value>) -> &mut Self {
        self.cells.insert((col, row), value.into());
        self
    }

    /// Définit une cellule à partir d'une référence A1 (`"B2"`).
    ///
    /// # Panics
    ///
    /// Panique si `a1` n'est pas une référence valide.
    pub fn set_a1(&mut self, a1: &str, value: impl Into<Value>) -> &mut Self {
        let cell = CellRef::parse(a1).expect("référence A1 valide");
        self.cells.insert((cell.col, cell.row), value.into());
        self
    }

    /// Définit un nom.
    pub fn set_name(&mut self, name: &str, value: impl Into<Value>) -> &mut Self {
        self.names.insert(name.to_ascii_uppercase(), value.into());
        self
    }
}

impl Resolver for MapResolver {
    fn cell(&self, _sheet: Option<&str>, col: u32, row: u32) -> Value {
        self.cells.get(&(col, row)).cloned().unwrap_or(Value::Empty)
    }

    fn defined_name(&self, name: &str) -> Option<Value> {
        self.names.get(&name.to_ascii_uppercase()).cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_resolver_cells_and_ranges() {
        let mut r = MapResolver::new();
        r.set_a1("A1", 1.0).set_a1("B1", 2.0).set_a1("A2", 3.0);
        assert_eq!(r.cell(None, 1, 1), Value::Number(1.0));
        assert_eq!(r.cell(None, 2, 2), Value::Empty);
        let range = r.range(None, CellRef::new(1, 1), CellRef::new(2, 2));
        assert_eq!(
            range,
            vec![
                Value::Number(1.0),
                Value::Number(2.0),
                Value::Number(3.0),
                Value::Empty
            ]
        );
        // Plage inversée : normalisée.
        let rev = r.range(None, CellRef::new(2, 2), CellRef::new(1, 1));
        assert_eq!(rev, range);
    }

    #[test]
    fn defined_names() {
        let mut r = MapResolver::new();
        r.set_name("TaxRate", 0.2);
        assert_eq!(r.defined_name("taxrate"), Some(Value::Number(0.2)));
        assert_eq!(r.defined_name("unknown"), None);
    }
}
