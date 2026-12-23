# Audit étendu (étape 4) — domaines complémentaires

> Deuxième passe de l'audit, 23 décembre 2026, API crates.io
> (`/api/v1/crates?q=…&sort=relevance`, 4 résultats par requête, métriques
> `updated_at` / `downloads`). Objectif : vérifier qu'aucune lacune majeure
> n'a été manquée dans l'audit initial (`AUDIT.md`) et ne pas inventer de
> besoins.

## 1. Domaines vérifiés dans cette passe

| Domaine | Crates représentatifs (crates.io, 23/12/2026) | Verdict |
|---|---|---|
| Anonymisation / PII | `pii` 0.1.0 (6,9 k dl, 2026-01), `pii-vault` 0.2.0, `datafog-core` 2.1.0 | Couvert (jeune mais actif) |
| Validation JSON Schema | `serde_valid` 3.2.0 (5,7 M dl), `valico` 4.0.0 (23,6 M dl), `jsonschema` | Couvert |
| GeoJSON / géospatial | `geojson` 1.0.0 (13,9 M dl), `supercluster` 4.0.0-beta.1, `geo` | Couvert |
| Flux RSS / Atom | `feed-rs`, `feed-parser` 2.0.1, `feedparser-rs` 0.8.0 | Couvert |
| Nombres en lettres | `n2words` 0.1.3 (50 langues), `num2words` 1.2.0 | Couvert |
| Markdown | `pulldown-cmark`, `comrak`, `oxc-markdown-parser` 0.0.7 | Couvert |
| Moteurs de gabarits | `minijinja`, `tera`, `upon` 0.11.0 (626 k dl) | Couvert |
| Algorithmes de graphes | `petgraph`, `graph` 0.3.2 (137 k dl) | Couvert |
| Programmation linéaire | `good_lp` 1.16.0 (4,8 M dl), `microlp` 0.9.0 (2,2 M dl) | Couvert |
| Solveurs SAT | `varisat`, `cadical-sys` 0.8.0, `sat-solver` 0.2.1 | Couvert |
| Traitement d'image | `image`, `ril` 0.10.3 (88 k dl) | Couvert |
| Décodage audio | `symphonia`, `hound`, `oxiaudio-decode` | Couvert |
| Cryptographie | RustCrypto (`sha2`, `aes`, `ed25519-dalek`…), `ring`, `aws-lc-rs` | Couvert |
| Embarqué | `embedded-hal`, `embedded-hal-compat` 0.13.0, `gpiocdev-embedded-hal` | Couvert |

## 2. Conclusion

Aucune nouvelle lacune de priorité P0/P1 n'est apparue dans ces domaines :
chacun dispose d'au moins une bibliothèque active et largement utilisée.
Les seules lacunes encore ouvertes sont celles déjà documentées dans
`ROADMAP.md` :

- extensions de périmètre de nos trois crates (pays supplémentaires,
  fonctions de date/finance pour `formula-engine`, calendriers chinois/maya
  pour `calendrica`) ;
- sujets à coût ou risque élevé (analyse d'adresses postales, POS tagging,
  OCR pur Rust, client météo).

Conformément à la règle « ne pas créer de doublons inutiles », aucun crate
supplémentaire n'est créé dans ces domaines couverts.

## 3. Disponibilité des noms sur crates.io

Vérifiée le 23 décembre 2026 (`GET /api/v1/crates/{nom}`) :

| Nom | Statut |
|---|---|
| `calendrica` | HTTP 404 — disponible |
| `feria` | HTTP 404 — disponible |
| `formula-engine` | HTTP 404 — disponible |
| `feria-capi` | HTTP 404 — disponible |
| `formula-engine-capi` | HTTP 404 — disponible |

Aucune publication n'a été effectuée (autorisation humaine requise).
