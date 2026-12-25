//! Étapes d'explication d'une réparation (équivalent léger de
//! `ftfy.explain_unicode`).

/// Une étape du plan de réparation.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ExplanationStep {
    /// Mojibake réparé : le texte a été relu depuis l'encodage indiqué.
    Mojibake {
        /// Encodage d'origine détecté (`latin-1`, `windows-1252`).
        mode: String,
    },
}

impl core::fmt::Display for ExplanationStep {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Mojibake { mode } => write!(f, "mojibake ({mode})"),
        }
    }
}

/// Texte expliqué : le résultat et ses étapes.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ExplainedText {
    /// Texte réparé.
    pub text: String,
    /// Étapes appliquées.
    pub plan: Vec<ExplanationStep>,
}

impl ExplainedText {
    /// Construit un texte expliqué.
    #[must_use]
    pub fn new(text: impl Into<String>, plan: Vec<ExplanationStep>) -> Self {
        Self {
            text: text.into(),
            plan,
        }
    }
}

impl core::fmt::Display for ExplainedText {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_display() {
        let step = ExplanationStep::Mojibake {
            mode: "latin-1".to_string(),
        };
        assert_eq!(step.to_string(), "mojibake (latin-1)");
        let e = ExplainedText::new("café", vec![step]);
        assert_eq!(e.to_string(), "café");
    }
}
