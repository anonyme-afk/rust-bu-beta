# pyhumanize

Portage Rust du paquet Python **`humanize`** (4.17.0) : transformer des nombres,
des tailles de fichiers et des durées en textes lisibles par un humain.

## Validation croisée Python

Toutes les fonctions sont validées par **211 vecteurs de référence générés
avec le paquet Python `humanize` 4.17.0** (`tests/reference_vectors.rs`).
Chaque cas attendu a été produit par le paquet Python original — toute
divergence fait échouer les tests.

## Installation

```toml
[dependencies]
pyhumanize = "0.1"
```

## Exemples

```rust
use pyhumanize::*;

// Nombres
assert_eq!(intcomma(1234567), "1,234,567");
assert_eq!(intword(1_500_000.0).unwrap(), "1.5 million");
assert_eq!(apnumber(7), "seven");
assert_eq!(ordinal(113.0), "113th");
assert_eq!(fractional(1.5), "1 1/2");
assert_eq!(scientific(6.02e23).unwrap(), "6.02 x 10²³");
assert_eq!(metric(0.0001), "100 μ");

// Tailles de fichiers
assert_eq!(naturalsize(3000.0, SizeStyle::Decimal, "%.1f"), "3.0 kB");
assert_eq!(naturalsize(3000.0, SizeStyle::Binary, "%.1f"), "2.9 KiB");
assert_eq!(naturalsize(3000.0, SizeStyle::Gnu, "%.1f"), "2.9K");

// Temps relatif
let now = DateTime::new(2026, 12, 25, 12, 0, 0);
let past = now - Duration::from_seconds(45.0);
assert_eq!(naturaltime(past, Some(now), false, MinimumUnit::Seconds), "45 seconds ago");

// Durée détaillée
assert_eq!(
    precisedelta(Duration::new(2, 3, 30, 0, 0), MinimumUnit::Seconds, &[], "%0.2f"),
    "2 days, 3 hours and 30 minutes"
);
```

## API portée

| Module Python | Fonctions Rust |
|---|---|
| `humanize.number` | `intcomma`, `intword`, `apnumber`, `ordinal`, `fractional`, `scientific`, `clamp`, `metric`, `metric_precision` |
| `humanize.filesize` | `naturalsize` (styles `Decimal`, `Binary`, `Gnu`, format personnalisé, négatifs) |
| `humanize.time` | `naturaltime`, `naturalday`, `naturalday_with`, `naturaldate`, `naturaldate_with`, `precisedelta` (`suppress`, `format`), `Duration`, `DateTime`, `CivilDate` |

## Limites connues (v0.1.0)

- `naturaltime` attend un `DateTime` explicite au lieu de lire l'horloge.
- `naturaltime` ne prend pas en charge le paramètre `future` de Python pour
  les `DateTime` (la direction est déduite de la comparaison).
- `intcomma` accepte les types numériques Rust (pas les chaînes).
- Les paramètres de localisation (`humanize.i18n`) ne sont pas portés : le
  texte est en anglais, comme la locale par défaut de Python.

## Licence

MIT OR Apache-2.0.
