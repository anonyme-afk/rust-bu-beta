# ftfy (Rust)

Portage Rust du paquet Python **[`ftfy`](https://pypi.org/project/ftfy/)**
(6.3.1) : répare les textes dont l'encodage a été abîmé — le classique
*mojibake* UTF-8 relu en latin-1 ou Windows-1252, les entités HTML, les
caractères de compatibilité Unicode et les marques invisibles.

## Validation croisée Python

`tests/reference_vectors.rs` contient **52 vecteurs de référence générés avec
`ftfy` 6.3.1** (installé localement) : chaque cas attendu est la sortie
exacte de `ftfy.fix_text` du paquet Python original. Sont couverts :

- mojibake latin-1 (`cafÃ©` → `café`, `Ã‰tÃ©` → `Été`, `Ã§a va ?` → `ça va ?`) ;
- mojibake Windows-1252 typographique (`â€™` → `'`, `â€œquoteâ€\x9d` → `"quote"`) ;
- double encodage (`Ã\u{83}Â©` → `é`) ;
- entités HTML nommées, décimales et hexadécimales (`&amp;`, `&#233;`, `&#x233;`) ;
- normalisation NFD → NFC (`e\u{301}` → `é`) ;
- compatibilité NFKC (`ＡＢＣ` → `ABC`, `Ω` → `Ω`) ;
- marques invisibles (`\u{feff}` supprimé, `\u{200b}` conservé) ;
- textes sains **inchangés** ;
- idempotence de `fix_text` et stabilité de `fix_encoding`.

## Installation

```toml
[dependencies]
ftfy = "0.1"
```

## Exemples

```rust
use ftfy::{fix_text, fix_encoding, fix_encoding_and_explain};

assert_eq!(fix_text("cafÃ©"), "café");
assert_eq!(fix_text("â€™"), "'");
assert_eq!(fix_text("The Mona Lisa isnâ€™t famous"), "The Mona Lisa isn't famous");
assert_eq!(fix_text("&#233;t&#233;"), "été");
assert_eq!(fix_text("&amp;"), "&");
assert_eq!(fix_text("e\u{301}"), "é");
assert_eq!(fix_text("Hello world"), "Hello world");

let (fixed, plan) = fix_encoding_and_explain("cafÃ©");
assert_eq!(fixed, "café");
assert_eq!(plan.len(), 1);
```

## API

| Fonction | Rôle |
|---|---|
| `fix_text` | Réparation complète : encodage, entités HTML, compatibilité, NFC, typographie ASCII |
| `fix_encoding` | Réparation d'encodage (mojibake) uniquement |
| `fix_encoding_and_explain` | Idem + plan d'explication |
| `fix_text_and_explain` | `fix_text` + plan |
| `decode_html_entities` | Décodage des entités HTML (nommées, décimales, hexadécimales) |
| `uncurl_quotes` | Guillemets/apostrophes typographiques → ASCII |
| `nfc` / `nfd` | Normalisation Unicode (lettres latines) |

## Limites connues (v0.1.0)

- La table de « badness » complète de ftfy (~200 classes de caractères) est
  réduite aux cas les plus fréquents (latin-1/Windows-1252 → UTF-8, double
  encodage).
- Pas de réparation des encodages CJK/européens exotiques (cp1250, koi8…).
- `fix_file` (E/S fichiers) n'est pas porté.
- `nfc`/`nfd` couvrent les lettres accentuées latines courantes, pas tout
  Unicode (utiliser `unicode-normalization` pour une couverture complète).

## Tests et benchmarks

```bash
cargo test -p ftfy --all-features
cargo bench -p ftfy
```

## Licence

MIT OR Apache-2.0.
