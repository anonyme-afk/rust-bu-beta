# Inventaire des lacunes et priorisation (Phase 2)

> Données crates.io du 23 décembre 2026. Chaque ligne de la matrice renvoie à
> une fiche détaillée ci-dessous. Les niveaux sont notés de 1 (faible) à 5
> (élevé) ; la priorité combine utilité, difficulté et risque.

## 1. Matrice de synthèse

| # | Fonctionnalité | Solutions Rust existantes | Lacunes constatées | Difficulté | Utilité | Risque technique / juridique | Priorité |
|---|---|---|---|---|---|---|---|
| 1 | Jours fériés multi-pays + jours ouvrés | `holidays` (Japon, 2023), `public_holidays` 0.0.0, `spatie-holidays` (68 dl), `business-calendar` 0.3.0 (242 dl), `fasti` 0.3.1 (875 dl) | Pas d'équivalent de `holidays` (Python) : règles de report, calcul de Pâques, jours ouvrés, extensibilité | 3 | 5 | Faible — règles issues de textes publics ; exactitude à tester par pays | **P0** |
| 2 | Moteur de formules de tableur (Excel) | `xlformula_engine` (2023, inactif), `ganit-core` 0.4.4 (880 dl), `sheet-engine` 0.1.2 (700 dl), `recalc-engine` 0.1.0 (28 dl) | Aucun moteur mature : parseur complet, fonctions, erreurs Excel, graphe de dépendances, recalcul | 4 | 5 | Faible — sémantique documentée par Microsoft ; pas de code propriétaire | **P0** |
| 3 | Arithmétique multi-calendriers | `heca` (hébreu, 2020), `parsidate`, crates hijri < 500 dl, `libcalendars` 0.1.0 (30 dl) | Aucune bibliothèque unifiée et testée ; conversions croisées, jours de semaine, années bissextiles | 2 | 4 | Faible — algorithmes mathématiques publics | **P0** |
| 4 | Analyse d'adresses postales internationales | `postal` (bindings libpostal), `address-parser` (US, 73 dl) | Rust pur inexistant ; dépendance à des données coûteuses | 5 | 4 | **Élevé** — licences de données (GeoNames/OSM), couverture linguistique | P2 |
| 5 | Étiquetage morphosyntaxique (POS) | `spacy-rs` 0.1.0, `moult` 0.8.0 | Pas de tagger statistique mature | 5 | 4 | Moyen — corpus d'entraînement sous licence | P2 |
| 6 | OCR en Rust pur | `ocr` 0.1.6, `leptess` (bindings, 2023) | Pas d'OCR pur Rust crédible | 5 | 4 | Moyen — modèles entraînés, poids | P3 |
| 7 | Météo (client d'API) | crates jouets (`weather_forecast` 2024, 3,9 k dl) | Pas de client typé maintenu (Open-Meteo par ex.) | 2 | 3 | Faible — API publiques, quotas | P2 |
| 8 | Taux de change BCE | `numbat-exchange-rates` 0.6.0 (29,8 k dl) | Couvert — pas de lacune | 1 | 3 | — | Écarté |
| 9 | Moteur de règles / workflow | `zen-engine` 2.1.8 (393 k dl), `datalogic-rs` 5.9.0, `apalis-workflow` 1.5.0 | Couvert | 4 | 4 | — | Écarté |
| 10 | Validation d'identifiants (IBAN, TVA, ISBN…) | `iban`, `vat_id_validator`, `isbn`, `phonelib`, `postal-code` | Couvert | 2 | 4 | — | Écarté |
| 11 | Statistiques / séries temporelles | `statrs`, `anofox-statistics`, `augurs`, `scirs2-stats` | Couvert | 4 | 5 | — | Écarté |
| 12 | Facturation EN 16931 / SEPA | `en16931`, `sepa`, `factur-x`, `zugferd-rs` | Couvert | 4 | 4 | — | Écarté |
| 13 | Documents (DOCX, XLSX, PPTX, RTF, PDF, EPUB) | `docx-rs`, `calamine`, `rust_xlsxwriter`, `ppt-rs`, `rtf-parser`, `lopdf`, `typst`, `epub` | Couvert | 5 | 5 | — | Écarté |
| 14 | Géomatique (S2, MGRS, H3, projections) | `geo`, `s2rst`, `mgrs-convert`, `h3o`, `proj4rs` | Couvert | 4 | 4 | — | Écarté |
| 15 | NLP courant (segmentation, lisibilité, mots-clés, sentiment) | `sentencex`, `readsight`, `keyphrases`, `vader_sentimental`, `harper-core` | Couvert | 3 | 4 | — | Écarté |

## 2. Fiches détaillées des priorités P0

### 2.1. `feria` — jours fériés, jours ouvrés, calendriers d'entreprise

- **Fonctionnalité recherchée** : pour un pays (et éventuellement une région),
  lister les jours fériés d'une année, tester si une date est fériée ou ouvrée,
  compter/décaler des jours ouvrés, gérer les règles de report (week-end →
  lundi/vendredi), Pâques et fêtes mobiles, et permettre des règles
  personnalisées (calendrier d'entreprise, fermetures, ponts).
- **Solutions Rust existantes** : `holidays` 0.1.0 (Japon, 2023, 24 k dl) ;
  `public_holidays` 0.0.0 (2024) ; `spatie-holidays` 1.0.5 (68 dl) ;
  `business-calendar` 0.3.0 (242 dl) ; `fasti` 0.3.1 (875 dl).
- **Lacunes** : aucun crate multi-pays mature ; pas de moteur de règles
  déclaratif combinant fêtes fixes, fêtes relatives à Pâques, nièmes jours de
  semaine, reports et calendriers personnalisés ; pas d'équivalent de
  `holidays` (Python) ni de `workalendar`.
- **Difficulté** : 3/5 — le moteur de dates est simple ; l'exactitude des
  règles par pays demande des tests de non-régression datés.
- **Utilité** : 5/5 — paie, banque, logistique, planification, RH, tests
  déterministes liés aux dates.
- **Risques techniques** : règles régionales (Alsace-Moselle, Länder
  allemands) ; reports variables selon les pays. **Risques juridiques** :
  faibles ; les dates légales sont des faits publics, la licence du crate
  reste MIT/Apache-2.0.
- **Priorité** : **P0**.

### 2.2. `formula-engine` — moteur de formules de tableur

- **Fonctionnalité recherchée** : parser, représenter (AST), afficher de façon
  canonique et évaluer des formules Excel (`=SUM(A1:A10)*2`, `=IF(...)`,
  références absolues/relatives, chaînes, erreurs Excel), avec une bibliothèque
  de fonctions, l'extraction des dépendances et un moteur de recalcul sur
  feuille (détection des cycles, ordre topologique).
- **Solutions Rust existantes** : `xlformula_engine` 0.1.18 (2023-05, inactif,
  41 k dl) ; `ganit-core` 0.4.4 (880 dl) ; `sheet-engine` 0.1.2 (700 dl) ;
  `recalc-engine` 0.1.0 (28 dl) ; `teburu-formula` 0.5.0 (122 dl, parseur seul).
- **Lacunes** : aucun moteur complet, documenté et testé ; les parseurs seuls
  ne couvrent ni l'évaluation, ni les erreurs, ni le recalcul.
- **Difficulté** : 4/5 — grammaire étendue, précédence, coercitions de types,
  sémantique des erreurs, fonctions nombreuses, cycles.
- **Utilité** : 5/5 — générateurs de rapports, ERP, outils financiers,
  tableurs embarqués, moteurs de règles.
- **Risques techniques** : divergence avec Excel sur les cas limites
  (arrondis, comparaisons texte, plages vides). **Risques juridiques** :
  faibles — la sémantique des fonctions est documentée publiquement, aucune
  marque ni code propriétaire n'est utilisé.
- **Priorité** : **P0**.

### 2.3. `calendrica` — arithmétique multi-calendriers

- **Fonctionnalité recherchée** : conversions exactes entre calendriers
  (grégorien, julien, ISO 8601 semaine, hébreu, hégirien tabulaire, persan
  algorithmique, copte, éthiopien, indien national, républicain français),
  jour julien, jour de semaine, bissextilité, nom et longueur des mois, avec
  arithmétique de dates (ajout de jours, différence).
- **Solutions Rust existantes** : `heca` 1.5.0 (2020, hébreu) ;
  `parsidate` 1.7.1 (persan) ; crates hijri dispersés ; `lunar-lite` (chinois,
  couvert) ; `libcalendars` 0.1.0 (30 dl).
- **Lacunes** : pas de bibliothèque unifiée, sans dépendance, testée contre des
  vecteurs de référence, couvrant les calendriers classiques.
- **Difficulté** : 2/5 — algorithmes déterministes bien connus.
- **Utilité** : 4/5 — applications culturelles, historiques, religieuses,
  conversion de dates, tests.
- **Risques techniques** : bornes de validité (l'hégirien tabulaire et le
  persan algorithmique sont des conventions) ; à documenter explicitement.
  **Risques juridiques** : nuls — algorithmes mathématiques.
- **Priorité** : **P0**.

## 3. Priorités différées (P1–P3)

| Priorité | Sujet | Raison du report |
|---|---|---|
| P1 | Extension de `feria` à d'autres pays (IT, ES, BE, NL, CH, AT, PL, PT, SE, NO, DK, FI, JP, CA, AU) | Nécessite des tests de non-régression annuels par pays ; à faire par lots vérifiés |
| P1 | Extension de `formula-engine` (fonctions financières, dates, matrices, références 3D, tableaux) | Le socle doit d'abord être stable et publié |
| P1 | `calendrica` : calendriers chinois, balinais, mayas (compte long) | Complexité algorithmique supérieure ; à traiter séparément |
| P2 | Client météo typé (Open-Meteo) | Utilité réelle mais faible valeur ajoutée technique |
| P2 | Analyse d'adresses postales | Données sous licence et charge de maintenance élevée |
| P3 | POS tagging, OCR pur Rust | Coût prohibitif pour un mainteneur unique |

## 4. Inventaire actualisé des bibliothèques réalisées

| Crate | Version | Rôle | Tests | État |
|---|---|---|---:|---|
| `calendrica` | 0.1.0 | Arithmétique multi-calendriers (10 calendriers + JDN) | 49 | Vérifié, durci, `cargo package` + `publish --dry-run` OK |
| `feria` | 0.1.0 | Jours fériés & jours ouvrés multi-pays (7 pays + Alsace-Moselle) | 59 | Vérifié, durci, `cargo package` + `publish --dry-run` OK |
| `formula-engine` | 0.1.0 | Moteur de formules de tableur (105 fonctions, recalcul) | 86 | Vérifié, durci, `cargo package` + `publish --dry-run` OK |
| `feria-capi` | 0.1.0 | Interface C (FFI) de `feria` | 5 + smoke C | Vérifié (clang, CI), `publish = false` |
| `formula-engine-capi` | 0.1.0 | Interface C (FFI) de `formula-engine` | 5 + smoke C | Vérifié (clang, CI), `publish = false` |
| `pyhumanize` | 0.1.0 | Portage Rust de `humanize` (Python 4.17.0) : nombres, tailles, durées lisibles | 45 (15 + 18 groupes + 12 doctests) | Vérifié, 211 vecteurs Python, `cargo package` + `publish --dry-run` OK |

**Total : 249 tests réussis, clippy et rustfmt propres, doc `-D warnings`
propre, `cargo audit` : 0 vulnérabilité, 2 exemples C compilés et exécutés,
CI GitHub Actions verte.**

Détails, correctifs issus de l'audit indépendant et résultats de packaging :
`docs/VERIFICATION.md`. Audit étendu (14 domaines supplémentaires) :
`docs/AUDIT_EXTENDED.md`.

### Lacunes restantes (voir `docs/ROADMAP.md`)

| Priorité | Lacune | État |
|---|---|---|
| P1 | `feria` : 12 pays supplémentaires + subdivisions régionales | À faire |
| P1 | `formula-engine` : dates sérielles, fonctions financières, `XLOOKUP`, tableaux constants | À faire |
| P1 | `calendrica` : calendriers chinois, maya, formatage localisé | À faire |
| ~~P1~~ | ~~Couches FFI C (`feria-capi`, `formula-engine-capi`)~~ | **Fait (v0.1.0)** |
| P2 | Client météo typé (Open-Meteo) | À faire |
| P2 | Analyse d'adresses postales internationales | Nécessite décision sur les données sous licence |
| P3 | POS tagging statistique, OCR pur Rust | Recherche |

Cet inventaire est mis à jour à chaque itération (voir `docs/ROADMAP.md`).
