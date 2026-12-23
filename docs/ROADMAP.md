# Feuille de route et lacunes restantes

> Mise à jour : 23 décembre 2026. Ce document liste ce qui reste à faire après
> la première itération (trois crates P0).

## 1. Bibliothèques livrées (v0.1.0)

| Crate | Périmètre v0.1.0 | Limites connues |
|---|---|---|
| `feria` | Moteur de règles, Pâques grégorienne, reports, France, Allemagne (national), États-Unis (fédéral), Royaume-Uni (Angleterre & Pays de Galles), Canada (fédéral), Espagne, Italie, Belgique, Japon, jours ouvrés, règles personnalisées | Couverture régionale partielle ; pas encore d'export iCalendar ; pas de cache par année |
| `formula-engine` | Lexer, parseur, AST, affichage canonique, évaluateur, 105 fonctions, erreurs Excel, plages, références de feuille, dépendances, recalcul topologique, détection de cycles, profondeur limitée à 64 | Pas de tableaux dynamiques, pas de références 3D, pas de macros, pas de fonctions financières avancées ni de dates sérielles complètes |
| `feria-capi` | Interface C : création par pays, fériés, jours ouvrés, ajout/comptage, noms de fériés, codes de statut | `publish = false` jusqu'à publication de `feria` |
| `formula-engine-capi` | Interface C : feuille, valeurs, formules, recalcul, lecture typée (nombre, texte, booléen, erreur) | `publish = false` jusqu'à publication de `formula-engine` |
| `calendrica` | Grégorien, julien, ISO 8601 (semaine), hébreu, hégirien tabulaire, persan algorithmique, copte, éthiopien, indien national, républicain français, jour julien, arithmétique de dates | Bornes de validité documentées ; pas de calendriers chinois, mayas, balinais |

## 2. Prochaines étapes priorisées

### P1 — Consolidation

1. **`feria`**
   - Ajouter les pays à fort usage : Portugal, Pays-Bas, Suisse (cantons
     principaux), Autriche, Pologne, Suède, Norvège, Danemark, Finlande,
     Irlande, Australie, Nouvelle-Zélande, Brésil, Mexique.
   - Ajouter les subdivisions : Länder allemands, États américains fériés,
     provinces canadiennes, communautés autonomes espagnoles.
   - Export iCalendar (RFC 5545) et format JSON des règles.
   - Cache interne par `(pays, région, année)` et API `no_std` + `alloc`.
2. **`formula-engine`**
   - Fonctions de date sérielle Excel (`DATE`, `YEAR`, `MONTH`, `DAY`,
     `WEEKDAY`, `EDATE`, `NETWORKDAYS`).
   - Fonctions financières (`PMT`, `PV`, `FV`, `NPV`, `IRR`, `RATE`).
   - Fonctions de recherche avancées (`XLOOKUP`, `XMATCH`, `FILTER`, `SORT`).
   - Opérateurs de référence (`:` d'intersection, `,` d'union), références
     3D, tableaux en dur `{1,2;3,4}`.
   - Benchmark comparatif avec `xlformula_engine` et un tableur de référence.
3. **`calendrica`**
   - Calendrier chinois (nécessite des tables astronomiques ; ou réutiliser
     `lunar-lite` derrière une feature optionnelle).
   - Calendrier maya (compte long, tzolk'in, haab).
   - Formatage localisé des dates (noms de mois et de jours).

### P2 — Nouvelles lacunes identifiées

5. **Client météo typé** — Open-Meteo (pas de clé requise) : prévisions,
   historique, qualité de l'air ; sérialisation `serde` ; taux de rafraîchissement.
6. **Analyse d'adresses postales** — nécessite des données sous licence
   (libpostal, GeoNames, OSM) ; à n'entreprendre qu'avec une stratégie claire
   de licences et de taille de paquet.
7. **Moteur de recalcul de classeur complet** — au-dessus de
   `formula-engine` : lecture XLSX (`calamine`), recalcul, écriture
   (`rust_xlsxwriter`).

### P3 — Recherche

8. **POS tagging statistique** — nécessite des corpus libres (Universal
   Dependencies, licence CC BY-SA) et un format de modèle documenté.
9. **OCR pur Rust** — coût élevé, modèles lourds ; `leptess` reste la
   référence.

## 3. Processus de contribution

Toute nouvelle bibliothèque doit :

1. être justifiée par une fiche d'audit (solutions existantes, lacunes
   mesurées, difficulté, utilité, risques) ;
2. passer la revue « pas de doublon » (ADR-001) ;
3. fournir : code idiomatique, `#![forbid(unsafe_code)]`, docs, tests
   unitaires + intégration, benchmark, README, CI ;
4. être vérifiée : `fmt`, `clippy -D warnings`, `test --all-features`,
   `doc -D warnings`, `cargo audit`, benchmark reproductible ;
5. être validée par une revue humaine avant publication sur crates.io.
