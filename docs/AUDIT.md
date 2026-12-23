# Audit de l'écosystème Rust — Décembre 2026

> Méthodologie, données sources et conclusions de la phase 1.
> Toutes les métriques citées proviennent de l'API publique de crates.io,
> interrogée le 23 décembre 2026 (champ `updated_at`, `downloads`,
> `recent_downloads`). Elles sont donc vérifiables et reproductibles.

## 1. Méthodologie

L'audit s'est déroulé en trois passes complémentaires :

1. **Inventaire par mots-clés** — 130+ requêtes sur l'API de recherche crates.io
   (`/api/v1/crates?q=…&sort=relevance`) couvrant : statistiques, séries
   temporelles, documents bureautiques (ODF, OOXML, RTF, PDF, EPUB), formats
   d'échange (EDIFACT, HL7/FHIR, UBL/CII/EN 16931, SEPA/ISO 20022), protocoles
   réseau (CalDAV/CardDAV, IMAP, SOAP, XML-RPC, SMPP, SOME/IP, AIS), sciences
   (quadrature, fonctions spéciales, interpolation, astronomie, chimie),
   géomatique (S2, MGRS, géocodage hors ligne), NLP (segmentation de phrases,
   extraction de mots-clés, lisibilité, lemmatisation, étiquetage
   morphosyntaxique), validation (IBAN, BIC, TVA, codes postaux, téléphone,
   ISBN, cartes bancaires), calendriers (jours fériés, jours ouvrés, calendriers
   non grégoriens), sécurité (zxcvbn, homoglyphes Unicode) et outils de
   développement (cron, RRULE, JSON Patch, moteurs de règles, workflows).
2. **Vérification ciblée** — pour chaque crate candidate, récupération de la
   fiche complète (`/api/v1/crates/{nom}`) : dernière version non *yanked*,
   date de dernière publication, téléchargements totaux et récents, dépôt.
3. **Évaluation qualitative** — confrontation aux équivalents des autres
   écosystèmes (bibliothèque standard Rust, Python/PyPI, C/C++, Go, Java, npm)
   et aux critères : maturité, maintenance, couverture, qualité de l'API.

### Limites de l'audit

- Les téléchargements ne mesurent pas la qualité : un crate peut être
  téléchargé massivement par transitivité (dépendance d'un outil populaire).
- Un crate récent à faible volume peut être excellent ; un crate ancien à fort
  volume peut être abandonné. Le croisement **date + volume + description +
  dépôt** atténue ce biais sans l'éliminer.
- L'audit ne prétend pas avoir lu le code source de chaque crate cité. Les
  verdicts « mûr » / « partiel » / « lacune » portent sur l'état observable
  (métadonnées, couverture annoncée, existence d'alternatives).

## 2. Constat macro

L'écosystème Rust de fin 2026 est **remarquablement complet** sur les couches
historiquement faibles :

| Domaine | État | Exemples représentatifs (crates.io) |
|---|---|---|
| Statistiques & probabilités | Mûr | `statrs` 0.19.1 (54,8 M dl, 2026-08), `anofox-statistics` 0.10.1, `scirs2-stats` 0.6.6 |
| Calcul scientifique | Mûr | `scirs2-*`, `xsf` 0.8.0 (788 k dl), `gauss-quad` 0.3.2, `splines` 5.0.0, `argmin` 0.11 |
| Séries temporelles | Mûr | `augurs` 0.11.1 (Grafana), `anofox-forecast` 0.23.0 |
| Algèbre linéaire | Mûr | `nalgebra`, `ndarray`, `faer` |
| Documents bureautiques | Mûr | `docx-rs` 0.4.22 (4,3 M dl), `calamine`, `rust_xlsxwriter`, `ppt-rs` 0.2.39, `rtf-parser` 0.5.0, `subtitler` 2.15.0 |
| PDF / typographie | Mûr | `lopdf`, `pdf-writer`, `krilla`, `typst`, `tectonic` |
| Facturation électronique | Mûr | `en16931` 0.14.0 (19,9 k dl), `en16931-formats`, `factur-x` 0.3.1, `sepa` 0.12.0 |
| Réseau & protocoles | Mûr | `tonic`, `rumqttc`, `lapin`, `rdkafka`, `async-nats`, `hickory-dns`, `russh`, `fast-dav-rs` 0.19.0, `smpp34` 1.5.3 |
| Parsing & sérialisation | Mûr | `serde`, `quick-xml`, `saphyr`, `hcl-rs` 0.20.2 (5,1 M dl), `json-patch` 6.0.0 (158 M dl), `jsonpath-rfc9535` |
| Géomatique | Mûr | `geo`, `proj4rs`, `s2rst` 0.5.2, `mgrs-convert` 0.1.0, `h3o`, `rstar`, `gpx`, `kml`, `shapefile`, `las` |
| NLP | Mûr | `sentencex` (1,5 M dl), `readsight` 1.0.2 (lisibilité, 86 langues), `keyphrases`, `yake-next`, `vader_sentimental`, `harper-core`, `rust-stemmers`, `whatlang` |
| Santé / bio | Mûr | `noodles`, `rust-bio`, `dicom`, `hl7` 0.6.0 |
| Validation d'identifiants | Mûr | `iban` 0.2.0 (1,7 M dl), `phonelib` 2.2.0, `postal-code` 0.3.0, `isbn` 0.8.20261223, `vat_id_validator`, `isin` |
| Embarqué / systèmes | Mûr | `embedded-hal`, `embassy`, `defmt`, `nusb`, `btleplug`, `serialport` |

**Conséquence directe :** recréer un crate dans un domaine déjà couvert par une
bibliothèque mûre, active et bien téléchargée serait un gaspillage d'effort et
un doublon nuisible. La consigne « ne recrée pas inutilement des bibliothèques
déjà performantes » a donc été appliquée strictement.

## 3. Où se situent les vraies lacunes

L'audit met en évidence trois familles de lacunes résiduelles.

### 3.1. Couverture partielle avec des implémentations immatures ou abandonnées

| Domaine | Solutions existantes | Observation |
|---|---|---|
| **Jours fériés multi-pays & jours ouvrés** | `holidays` 0.1.0 (2023-02, 24 k dl, Japon uniquement) ; `public_holidays` 0.0.0 (2024-09) ; `spatie-holidays` 1.0.5 (68 dl) ; `business-calendar` 0.3.0 (242 dl) ; `fasti` 0.3.1 (875 dl) | Aucun équivalent du paquet Python `holidays` (200+ pays, règles de report, calcul de Pâques, jours ouvrés). Les crates existants sont soit mono-pays et abandonnés, soit très récents et sans volume. |
| **Moteur de formules type tableur** | `xlformula_engine` 0.1.18 (2023-05, 41 k dl, inactif) ; `ganit-core` 0.4.4 (880 dl) ; `sheet-engine` 0.1.2 (700 dl) ; `recalc-engine` 0.1.0 (28 dl) | Aucun moteur Excel-compatible mature : parseur + évaluateur + bibliothèque de fonctions + graphe de dépendances + recalcul. |
| **Arithmétique multi-calendriers** | `heca` 1.5.0 (2020-01, 27 k dl, hébreu seul) ; `parsidate` (persan seul) ; crates hijri dispersés (< 500 dl) ; `libcalendars` 0.1.0 (30 dl) | Pas de bibliothèque unifiée, testée et sans dépendance pour convertir et calculer entre calendriers grégorien, julien, hébreu, hégirien tabulaire, persan, copte, éthiopien, indien national, républicain français, semaine ISO et jour julien. |
| **Étiquetage morphosyntaxique (POS)** | `spacy-rs` 0.1.0 (266 dl) ; `moult` 0.8.0 (morphologie anglaise) | Pas de tagger statistique mature en Rust pur ; dépend de corpus d'entraînement sous licence. |
| **OCR en Rust pur** | `ocr` 0.1.6 (327 dl) ; `leptess` 0.14.0 (2023-02, bindings Tesseract) | Les bindings C restent la seule option crédible ; un OCR pur Rust de qualité est un projet de plusieurs années. |
| **Analyse d'adresses postales internationales** | `postal` 0.2.6 (bindings libpostal) ; `address-parser` 0.1.10 (États-Unis uniquement, 73 dl) | Nécessite des données/libpostal ou des modèles par pays ; risque juridique sur les données. |

### 3.2. Lacunes de qualité et de cohérence (non traitées dans cette itération)

- **Fragmentation extrême** : de nombreux domaines comptent 10 à 30 crates
  concurrents à faible volume (< 1 000 téléchargements), souvent publiés en
  2026, sans documentation ni tests visibles. Le coût de sélection pour les
  développeurs devient supérieur au coût d'écriture.
- **Crates « 0.0.x » sans successeur clair** : `public_holidays`, `ods`,
  `libcalendars`, `sheet-engine`, etc.
- **Maintenance incertaine** : certains crates à fort volume n'ont pas eu de
  publication depuis 2023 (`imap` en alpha, `leptess`, `xlformula_engine`).

### 3.3. Pistes écartées volontairement

- **Statistiques, séries temporelles, calcul scientifique** : couverts par
  `statrs`, `anofox-*`, `scirs2-*`, `augurs`, `xsf`. Doublon interdit.
- **Documents (DOCX/XLSX/PPTX/RTF/PDF/EPUB/ODF partiel)** : couverts.
- **Facturation EN 16931 / SEPA** : couverts par `en16931`, `sepa`, `factur-x`.
- **Géomatique** : couverte (`geo`, `s2rst`, `mgrs-convert`, `h3o`, `proj4rs`).
- **NLP courant** : segmentation (`sentencex`), lisibilité (`readsight`),
  mots-clés (`keyphrases`), sentiment (`vader_sentimental`), correction
  (`harper-core`) sont couverts.
- **Sécurité des mots de passe et homoglyphes** : `zxcvbn-tsrs`, `decancer`,
  `confusables` couverts.

## 4. Conclusion de l'audit

Le meilleur retour sur investissement pour un ingénieur seul n'est pas
d'ajouter un énième crate dans un domaine saturé, mais de **consolider les
trois lacunes résiduelles à fort usage et à sémantique vérifiable** :

1. **`feria`** — jours fériés, jours ouvrés et calendriers d'entreprise
   multi-pays, piloté par des règles déclaratives.
2. **`formula-engine`** — moteur de formules de tableur compatible Excel :
   lexer, parseur, AST, évaluation, fonctions, graphe de dépendances, recalcul.
3. **`calendrica`** — conversions et arithmétique entre calendriers
   (grégorien, julien, hébreu, hégirien tabulaire, persan, copte, éthiopien,
   indien national, républicain français, ISO 8601, jour julien).

Ces trois bibliothèques sont :
- **vérifiables** : leurs résultats se comparent à des références externes
  (dates de Pâques, jours fériés officiels, sémantique Excel documentée,
  conversions de calendriers connues) ;
- **sans risque juridique majeur** : algorithmes publics, pas de données
  propriétaires ; les tables de règles sont dérivées de textes de loi publics ;
- **autonomes** : peu ou pas de dépendances (aucune dépendance obligatoire
  hors `std` pour `calendrica`, dépendances optionnelles `serde`/`chrono`).

Le détail de la priorisation figure dans [`INVENTORY.md`](INVENTORY.md).
