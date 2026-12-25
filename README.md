# rust-bu-beta — Crate collection for a more complete Rust ecosystem

Ce dépôt regroupe un **audit documenté** de l'écosystème Rust (décembre 2026)
et les **bibliothèques Rust** développées pour combler les lacunes résiduelles
identifiées, avec un niveau d'exigence professionnel : code idiomatique,
documentation, tests unitaires et d'intégration, benchmarks reproductibles,
CI multi-plateforme, licences MIT/Apache-2.0.

## Sommaire

- [Pourquoi ce dépôt](#pourquoi-ce-dépôt)
- [Bibliothèques](#bibliothèques)
- [Démarche d'audit](#démarche-daudit)
- [Structure du dépôt](#structure-du-dépôt)
- [Construire et tester](#construire-et-tester)
- [Licence](#licence)

## Pourquoi ce dépôt

L'audit de crates.io (130+ requêtes, métriques datées) montre que l'écosystème
Rust de fin 2026 est déjà mûr dans la plupart des domaines : statistiques,
calcul scientifique, documents bureautiques, protocoles réseau, géomatique,
NLP courant. Recréer ces bibliothèques serait un doublon.

Trois lacunes résiduelles à fort usage et à sémantique vérifiable ont donc été
retenues et traitées en priorité :

1. **jours fériés et jours ouvrés multi-pays** (`feria`) ;
2. **moteur de formules de tableur compatible Excel** (`formula-engine`) ;
3. **arithmétique multi-calendriers** (`calendrica`).

Le rapport complet est dans [`docs/AUDIT.md`](docs/AUDIT.md) et la
priorisation dans [`docs/INVENTORY.md`](docs/INVENTORY.md).

## Bibliothèques

| Crate | Description | Points clés |
|---|---|---|
| [`feria`](crates/feria) | Jours fériés, jours ouvrés, calendriers d'entreprise | Moteur de règles déclaratif, calcul de Pâques, reports, plusieurs pays, règles personnalisées |
| [`formula-engine`](crates/formula-engine) | Moteur de formules de tableur | Lexer, parseur, AST, affichage canonique, évaluateur, 80+ fonctions, erreurs Excel, graphe de dépendances et recalcul |
| [`calendrica`](crates/calendrica) | Arithmétique multi-calendriers | Grégorien, julien, ISO semaine, hébreu, hégirien tabulaire, persan, copte, éthiopien, indien national, républicain français, jour julien |
| [`feria-capi`](crates/feria-capi) | Interface C (FFI) de `feria` | En-tête `feria.h`, type opaque, codes de statut, `catch_unwind` |
| [`formula-engine-capi`](crates/formula-engine-capi) | Interface C (FFI) de `formula-engine` | En-tête `formula_engine.h`, feuille, formules, erreurs Excel, `catch_unwind` |
| [`pyhumanize`](crates/pyhumanize) | Portage du paquet Python `humanize` | 8 fonctions de nombres, tailles de fichiers (3 styles), temps relatif et durées ; 211 vecteurs de référence Python 4.17.0 |

Chaque crate possède son propre README (installation, exemples, couverture,
limites documentées), sa documentation API (`cargo doc`), ses tests et ses
benchmarks.

## État de vérification (23 décembre 2026)

| Vérification | Résultat |
|---|---|
| `cargo fmt --all -- --check` | OK |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | 0 avertissement |
| `cargo test --workspace --all-features` | **204 tests réussis, 0 échec** |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps` | OK |
| `cargo build -p calendrica --no-default-features` | OK (`no_std`) |
| `cargo audit` (RustSec, 1 689 avis) | 0 vulnérabilité |
| Benchmarks Criterion | exécutés pour les 3 crates (voir `docs/VERIFICATION.md`) |
| CI GitHub Actions (`bcc5f56`) | **6/6 jobs verts** : Ubuntu, Windows, macOS, no_std, FFI, RustSec |
| `cargo package` + `cargo publish --dry-run` | OK pour les 3 bibliothèques (licences incluses) |
| Exemples C (clang 21) | compilés et exécutés : `feria-capi smoke: OK`, `formula-engine-capi smoke: OK` |

Détail complet, y compris les limites et ce qui n'a pas encore été vérifié :
[`docs/VERIFICATION.md`](docs/VERIFICATION.md).

## Démarche d'audit

- Source : API publique crates.io (`updated_at`, `downloads`,
  `recent_downloads`, dépôt), interrogée le 23 décembre 2026.
- Critères : maturité, maintenance, couverture, qualité de l'API, existence
  d'équivalents dans les écosystèmes Python/C/C++/Go/Java/JS.
- Règle : ne jamais recréer une bibliothèque déjà performante et maintenue.
- Toutes les décisions sont tracées dans [`docs/DECISIONS.md`](docs/DECISIONS.md).

## Structure du dépôt

```text
.
├── Cargo.toml              # workspace
├── crates/
│   ├── feria/              # jours fériés & jours ouvrés
│   ├── formula-engine/     # moteur de formules de tableur
│   ├── calendrica/         # arithmétique multi-calendriers
│   ├── feria-capi/         # interface C de feria
│   └── formula-engine-capi/# interface C de formula-engine
├── docs/
│   ├── AUDIT.md            # phase 1 — audit de l'écosystème
│   ├── AUDIT_EXTENDED.md   # audit complémentaire (14 domaines)
│   ├── INVENTORY.md        # phase 2 — inventaire & priorisation
│   ├── DECISIONS.md        # journal des décisions d'architecture
│   ├── VERIFICATION.md     # rapport de vérification (phase 4)
│   └── ROADMAP.md          # lacunes restantes et priorités différées
├── .github/workflows/ci.yml
├── LICENSE-MIT
└── LICENSE-APACHE
```

## Construire et tester

Prérequis : Rust stable (testé avec 1.100.1).

```bash
cargo build --workspace --all-features
cargo test --workspace --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo doc --workspace --all-features --no-deps
cargo bench --workspace
```

## Licence

Sous licence au choix MIT ou Apache-2.0 (voir `LICENSE-MIT` et
`LICENSE-APACHE`), conformément aux usages de l'écosystème Rust.
