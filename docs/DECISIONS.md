# Journal des décisions d'architecture (ADR)

Format court : contexte → décision → conséquences.

## ADR-001 — Ne pas dupliquer les bibliothèques mûres

- **Contexte** : l'audit crates.io du 23/12/2026 montre une couverture mûre
  dans la majorité des domaines (statistiques, sciences, documents, réseau,
  géomatique, NLP courant).
- **Décision** : aucun crate n'est créé dans un domaine où il existe une
  bibliothèque active, documentée et largement utilisée. Seules les lacunes
  résiduelles démontrées sont traitées.
- **Conséquences** : périmètre restreint à trois crates ; le reste est
  documenté comme pistes différées dans `ROADMAP.md`.

## ADR-002 — Workspace Cargo unique, crates indépendants

- **Contexte** : trois bibliothèques distinctes, sans dépendances communes.
- **Décision** : un workspace Cargo à la racine ; chaque crate vit dans
  `crates/<nom>` avec son propre `Cargo.toml`, son README, ses tests et ses
  benchmarks. Versions et métadonnées de publication sont définies par crate.
- **Conséquences** : builds et tests unifiés (`cargo test --workspace`),
  publication indépendante possible, pas de couplage artificiel.

## ADR-003 — Zéro dépendance obligatoire pour `calendrica`, dépendances minimales ailleurs

- **Contexte** : la chaîne d'approvisionnement logicielle est un vecteur
  d'attaque ; les petits crates n'ont pas besoin de dépendances.
- **Décision** :
  - `calendrica` : aucune dépendance obligatoire (pur `std`, `#![forbid(unsafe_code)]`).
  - `feria` : aucune dépendance obligatoire ; `serde` optionnel ; `chrono`
    uniquement en démo/feature optionnelle.
  - `formula-engine` : aucune dépendance obligatoire ; `serde` optionnel.
- **Conséquences** : surface d'audit minuscule, compilation rapide, `cargo
  audit` trivial, compatibilité `no_std` envisageable plus tard.

## ADR-004 — Sécurité mémoire et sûreté

- **Décision** : `#![forbid(unsafe_code)]` dans les trois crates ;
  `#![warn(missing_docs)]` ; aucune indexation non vérifiée dans le code
  public ; erreurs typées (`thiserror` non utilisé — types d'erreur manuels
  pour rester sans dépendance).
- **Conséquences** : pas de dépendance proc-macro, messages d'erreur
  maîtrisés, API stable.

## ADR-005 — `feria` : moteur de règles déclaratif plutôt que tables annuelles

- **Contexte** : les jours fériés mélangent dates fixes, fêtes mobiles
  (Pâques), nièmes jours de semaine, reports et règles régionales. Des tables
  annuelles deviennent fausses dès qu'on change d'année.
- **Décision** : représenter chaque jour férié par une `HolidayRule`
  (date fixe, offset de Pâques, nième jour de semaine, dernier jour de
  semaine, etc.), évaluée à la demande pour une année donnée, avec une règle
  de report (`ObservedRule`) configurable par férié et par pays.
- **Conséquences** : fonctionne pour toute année, extensible sans code par
  des règles personnalisées, testable avec des dates de référence.

## ADR-006 — `formula-engine` : séparer syntaxe, sémantique et classeur

- **Contexte** : un moteur de formules sert aussi bien à analyser une formule
  isolée qu'à recalculer une feuille complète.
- **Décision** : trois couches indépendantes :
  1. `lexer` + `parser` + `ast` (pure syntaxe, `Display` canonique) ;
  2. `eval` (évaluateur avec trait `Resolver` pour les cellules et
     bibliothèque de fonctions) ;
  3. `sheet` (classeur en mémoire, extraction des dépendances, tri
     topologique, détection de cycles, recalcul).
- **Conséquences** : utilisable en parseur seul, en évaluateur branché sur
  une source de données quelconque, ou en moteur de recalcul clé en main.

## ADR-007 — Sémantique Excel explicite et testée

- **Décision** : reproduire les comportements Excel documentés qui surprennent
  souvent : `ROUND` en demi-valeurs hors de zéro, `MOD` de même signe que le
  diviseur, comparaisons de chaînes insensibles à la casse, propagation des
  erreurs, coercition texte/nombre/booléen, plages vides ignorées par `SUM`.
- **Conséquences** : chaque règle fait l'objet d'un test dédié ; les
  divergences connues sont listées dans le README du crate.

## ADR-008 — `calendrica` : conventions explicites

- **Contexte** : certains calendriers sont astronomiques (observation) et
  d'autres arithmétiques (convention).
- **Décision** : implémenter les variantes **arithmétiques** bien définies :
  hégirien tabulaire (calendrier civil), persan algorithmique (Borkowski /
  Birashk), hébreu standard, etc., et documenter les bornes de validité.
  Exclure le calendrier chinois (déjà couvert par `lunar-lite`) et les
  calendriers mayas/balinais (hors périmètre v0.1).
- **Conséquences** : résultats déterministes et reproductibles, testés par
  vecteurs de référence.

## ADR-009 — CI multi-plateforme et vérifications

- **Décision** : workflow GitHub Actions sur `ubuntu-latest`, `windows-latest`
  et `macos-latest` : `fmt --check`, `clippy -D warnings`, `test --all-features`,
  `doc -D warnings`, `cargo audit` (étape informative non bloquante si le
  registre est indisponible).
- **Conséquences** : compatibilité multiplateforme vérifiée à chaque push.
