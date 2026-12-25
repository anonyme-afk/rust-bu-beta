# Changelog

Toutes les modifications notables de ce dépôt sont documentées ici.
Le format suit [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/) et le
[versionnement sémantique](https://semver.org/lang/fr/).

## [0.1.0] — 2026-12-23

### Ajouté

- `docs/AUDIT.md` : audit de l'écosystème Rust (crates.io, 130+ requêtes,
  métriques datées du 23 décembre 2026).
- `docs/INVENTORY.md` : inventaire structuré et priorisation des lacunes.
- `docs/DECISIONS.md` : journal des décisions d'architecture (ADR-001 à
  ADR-009).
- `docs/VERIFICATION.md` : rapport de vérification réel (tests, clippy, doc,
  audit, benchmarks).
- `docs/ROADMAP.md` : lacunes restantes et priorités différées.
- Crate `calendrica` 0.1.0 : arithmétique multi-calendriers (grégorien,
  julien, ISO 8601, hébreu, hégirien tabulaire, persan, copte, éthiopien,
  indien national, républicain français, jour julien).
- Crate `feria` 0.1.0 : jours fériés et jours ouvrés multi-pays, moteur de
  règles déclaratif, 7 pays + Alsace-Moselle.
- Crate `formula-engine` 0.1.0 : lexer, parseur, AST, évaluateur, 95
  fonctions, feuille avec recalcul et détection de cycles.
- CI GitHub Actions multi-plateforme (Linux, Windows, macOS), job `no_std`,
  job `cargo audit`, job `Interfaces C (FFI)`.
- Licences MIT et Apache-2.0 (copiées dans chaque crate publié).

### Corrigé (audit indépendant)

- `calendrica` : débordements sur JDN extrêmes (arithmétique `i128`, garde de
  plage, bornes de boucles), semaine 53 ISO selon l'année.
- `feria` : débordements de dates extrêmes, `business_days_between` réécrit
  en O(années) (~275× plus rapide), bornage des intervalles.
- `formula-engine` : `0^0` → `#NUM!`, `POWER(0,-1)` → `#DIV/0!`,
  `COMBIN`/`PERMUT`/`LCM`/`REPLACE` protégés des débordements, validation
  stricte des séparateurs de milliers, profondeur de parseur limitée à 64,
  catalogue public `FUNCTIONS` de 105 fonctions (le décompte de 95 était faux).

### Ajouté — portage d'écosystèmes (2026-12-25)

- `pyhumanize` 0.1.0 : portage Rust de `humanize` (Python 4.17.0) —
  `intcomma`, `intword`, `apnumber`, `ordinal`, `fractional`, `scientific`,
  `clamp`, `metric`, `naturalsize` (décimal/binaire/GNU), `naturaltime`,
  `naturalday`, `naturaldate`, `precisedelta`. 211 vecteurs de référence
  générés avec le paquet Python original, 45 tests, benchmarks.

### Ajouté (durcissement et FFI)

- 43 tests supplémentaires (204 au total) : propriétés, différentiels,
  cas limites, aller-retour AST/texte sur 3 000 expressions générées.
- `feria-capi` et `formula-engine-capi` : interfaces C (en-têtes, exemples
  C, tests Rust, job CI dédié).
- `docs/AUDIT_EXTENDED.md`, `docs/VERIFICATION.md` actualisé.
