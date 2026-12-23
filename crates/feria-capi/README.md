# feria-capi

Interface C stable (FFI) pour [`feria`](../feria) : jours fériés, jours ouvrés
et calendriers d'entreprise multi-pays.

## Caractéristiques

- API C pure (`extern "C"`, types opaques, codes de statut entiers).
- En-tête fourni : [`include/feria.h`](include/feria.h).
- Aucune panique Rust ne traverse la frontière C (`catch_unwind`).
- Tous les pointeurs sont vérifiés (`FERIA_NULL_POINTER`).
- Chaînes UTF-8 ; `feria_holiday_name` suit la convention `snprintf`
  (troncature sûre, longueur totale retournée).
- Bibliothèques produites : `libferia_capi.a` (staticlib) et
  `libferia_capi.so`/`.dylib`/`.dll` (cdylib).

## Compilation

```bash
cargo build -p feria-capi --release
# Linux : lier l'exemple C
cc crates/feria-capi/examples/smoke.c -Icrates/feria-capi/include \
   target/release/libferia_capi.a -lm -ldl -lpthread -o feria_smoke
./feria_smoke
```

## Exemple C

```c
#include "feria.h"

FeriaCalendar *fr = feria_calendar_new(FERIA_COUNTRY_FRANCE, &status);
int32_t holiday = 0;
feria_is_holiday(fr, 2024, 7, 14, &holiday);   /* holiday == 1 */

int32_t y; uint8_t m, d;
feria_add_business_days(fr, 2024, 7, 1, 10, &y, &m, &d);
/* y == 2024, m == 7, d == 15 */

feria_calendar_free(fr);
```

## Tests

- `cargo test -p feria-capi` : appels aux fonctions `extern "C"` depuis Rust
  (mêmes conventions d'appel que le C).
- `examples/smoke.c` : programme C compilé et exécuté dans la CI (job
  `Interfaces C (FFI)`).

## Statut de publication

`publish = false` : ce crate dépend du chemin local de `feria` et devra être
publié après `feria` 0.1.0 sur crates.io.

## Licence

MIT OR Apache-2.0.
