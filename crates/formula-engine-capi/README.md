# formula-engine-capi

Interface C stable (FFI) pour [`formula-engine`](../formula-engine) : feuille
de calcul en mémoire, formules Excel, recalcul.

## Caractéristiques

- API C pure (`extern "C"`, type opaque `FormulaSheet`, codes de statut).
- En-tête fourni : [`include/formula_engine.h`](include/formula_engine.h).
- Aucune panique Rust ne traverse la frontière C (`catch_unwind`).
- Tous les pointeurs sont vérifiés (`FORMULA_NULL_POINTER`).
- Indices de cellule 1-based, limites Excel contrôlées
  (`FORMULA_INVALID_CELL`).
- Chaînes UTF-8 ; `formula_sheet_get_text` suit la convention `snprintf`.
- Codes d'erreur Excel exposés (`FORMULA_ERR_DIV0`, `FORMULA_ERR_NA`, …).

## Compilation

```bash
cargo build -p formula-engine-capi --release
cc crates/formula-engine-capi/examples/smoke.c \
   -Icrates/formula-engine-capi/include \
   target/release/libformula_engine_capi.a -lm -ldl -lpthread \
   -o formula_smoke
./formula_smoke
```

## Exemple C

```c
#include "formula_engine.h"

FormulaSheet *s = formula_sheet_new("Budget", &status);
formula_sheet_set_number(s, 1, 1, 3.0);      /* A1 = 3 */
formula_sheet_set_number(s, 2, 1, 12.5);     /* B1 = 12.5 */
formula_sheet_set_formula(s, 3, 1, "=ROUND(A1*B1,2)", NULL);
formula_sheet_recalculate(s);

double v;
formula_sheet_get_number(s, 3, 1, &v);       /* v == 37.5 */
formula_sheet_free(s);
```

## Tests

- `cargo test -p formula-engine-capi` : appels directs aux fonctions
  `extern "C"` (valeurs, textes, booléens, erreurs, cycles, pointeurs nuls,
  UTF-8 invalide, limites de cellules).
- `examples/smoke.c` : programme C compilé et exécuté dans la CI (job
  `Interfaces C (FFI)`).

## Statut de publication

`publish = false` : ce crate dépend du chemin local de `formula-engine` et
devra être publié après `formula-engine` 0.1.0 sur crates.io.

## Licence

MIT OR Apache-2.0.
