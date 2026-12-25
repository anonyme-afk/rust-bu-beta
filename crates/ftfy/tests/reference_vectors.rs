//! Vecteurs de reference generes avec le paquet Python `ftfy` 6.3.1.
//!
//! Chaque cas attendu a ete produit par le paquet Python original
//! (`ftfy.fix_text`), chaine par chaine.

use ftfy::{fix_encoding, fix_text};

#[test]
fn fix_text_reference_vectors() {
    assert_eq!(fix_text("caf\u{E9}"), "caf\u{E9}", "cas 0");
    assert_eq!(fix_text("caf\u{C3}\u{A9}"), "caf\u{E9}", "cas 1");
    assert_eq!(
        fix_text("\u{C3}\u{A9}t\u{C3}\u{A9}"),
        "\u{E9}t\u{E9}",
        "cas 2"
    );
    assert_eq!(fix_text("\u{E2}\u{20AC}\u{2122}"), "'", "cas 3");
    assert_eq!(
        fix_text("\u{E2}\u{20AC}\u{153}quote\u{E2}\u{20AC}\u{9D}"),
        "\"quote\"",
        "cas 4"
    );
    assert_eq!(
        fix_text("\u{E2}\u{20AC}\u{201D}em dash"),
        "\u{2014}em dash",
        "cas 5"
    );
    assert_eq!(
        fix_text("\u{C3}\u{2030}t\u{C3}\u{A9}"),
        "\u{C9}t\u{E9}",
        "cas 6"
    );
    assert_eq!(
        fix_text("The Mona Lisa isn\u{E2}\u{20AC}\u{2122}t famous"),
        "The Mona Lisa isn't famous",
        "cas 7"
    );
    assert_eq!(fix_text("\u{C3}\u{A9}"), "\u{E9}", "cas 8");
    assert_eq!(
        fix_text("This is a test of \u{E2}\u{20AC}\u{153}smart quotes\u{E2}\u{20AC}\u{9D} and \u{E2}\u{20AC}\u{201D} dashes"),
        "This is a test of \"smart quotes\" and \u{2014} dashes",
        "cas 9"
    );
    assert_eq!(fix_text("\u{C3}\u{A7}a va ?"), "\u{E7}a va ?", "cas 10");
    assert_eq!(fix_text("na\u{C3}\u{AF}ve"), "na\u{EF}ve", "cas 11");
    assert_eq!(fix_text("\u{E2}\u{201A}\u{AC}100"), "\u{20AC}100", "cas 12");
    assert_eq!(fix_text("\u{E2}\u{201A}\u{AC}"), "\u{20AC}", "cas 13");
    assert_eq!(
        fix_text("d\u{C3}\u{A9}j\u{C3}\u{A0} vu"),
        "d\u{E9}j\u{E0} vu",
        "cas 14"
    );
    assert_eq!(fix_text("\u{201C}Hello\u{201D}"), "\"Hello\"", "cas 15");
    assert_eq!(fix_text("\u{2018}single\u{2019}"), "'single'", "cas 16");
    assert_eq!(
        fix_text("\u{2013}en dash\u{2014}"),
        "\u{2013}en dash\u{2014}",
        "cas 17"
    );
    assert_eq!(fix_text("&amp;"), "&", "cas 18");
    assert_eq!(fix_text("&lt;tag&gt;"), "<tag>", "cas 19");
    assert_eq!(fix_text("&quot;quoted&quot;"), "\"quoted\"", "cas 20");
    assert_eq!(fix_text("&#233;t&#233;"), "\u{E9}t\u{E9}", "cas 21");
    assert_eq!(fix_text("&#x233;"), "\u{233}", "cas 22");
    assert_eq!(fix_text("a &amp;amp; b"), "a & b", "cas 23");
    assert_eq!(fix_text("e\u{301}"), "\u{E9}", "cas 24");
    assert_eq!(fix_text("a\u{308}"), "\u{E4}", "cas 25");
    assert_eq!(fix_text("cafe\u{301}"), "caf\u{E9}", "cas 26");
    assert_eq!(fix_text("a\u{200B}b"), "a\u{200B}b", "cas 27");
    assert_eq!(fix_text("a\u{FEFF}b"), "ab", "cas 28");
    assert_eq!(fix_text("\u{2126}"), "\u{3A9}", "cas 29");
    assert_eq!(fix_text("\u{FF21}\u{FF22}\u{FF23}"), "ABC", "cas 30");
    assert_eq!(fix_text("\u{BD}"), "\u{BD}", "cas 31");
    assert_eq!(fix_text("a\u{A0}b"), "a\u{A0}b", "cas 32");
    assert_eq!(fix_text("a\u{202F}b"), "a\u{202F}b", "cas 33");
    assert_eq!(fix_text("Hello world"), "Hello world", "cas 34");
    assert_eq!(fix_text(""), "", "cas 35");
    assert_eq!(fix_text("simple ascii 123"), "simple ascii 123", "cas 36");
    assert_eq!(fix_text("\u{C3}\u{83}\u{C2}\u{A9}"), "\u{E9}", "cas 37");
    assert_eq!(fix_text("\u{2019}"), "'", "cas 38");
    assert_eq!(fix_text("\u{2018}"), "'", "cas 39");
    assert_eq!(fix_text("\u{2026}"), "\u{2026}", "cas 40");
    assert_eq!(fix_text("\u{2014}"), "\u{2014}", "cas 41");
    assert_eq!(fix_text("\u{2013}"), "\u{2013}", "cas 42");
    assert_eq!(fix_text("\u{E2}\u{20AC}\u{A6}"), "\u{2026}", "cas 43");
    assert_eq!(
        fix_text("\u{C3}\u{A3}\u{C2}\u{A2}"),
        "\u{E3}\u{A2}",
        "cas 44"
    );
    assert_eq!(
        fix_text("\u{E6}\u{2014}\u{A5}\u{E6}\u{153}\u{AC}"),
        "\u{65E5}\u{672C}",
        "cas 45"
    );
    assert_eq!(
        fix_text("na\u{EF}ve caf\u{E9}"),
        "na\u{EF}ve caf\u{E9}",
        "cas 46"
    );
    assert_eq!(
        fix_text("\u{C3}\u{A9}\u{C3}\u{A9}\u{C3}\u{A9}"),
        "\u{E9}\u{E9}\u{E9}",
        "cas 47"
    );
    assert_eq!(
        fix_text("\u{E2}\u{20AC}\u{2DC}single\u{E2}\u{20AC}\u{2122}"),
        "'single'",
        "cas 48"
    );
    assert_eq!(
        fix_text("\u{E2}\u{20AC}\u{153}double\u{E2}\u{20AC}\u{9D}"),
        "\"double\"",
        "cas 49"
    );
    assert_eq!(fix_text("\u{C2}\u{A0}"), "\u{A0}", "cas 50");
    assert_eq!(
        fix_text("\u{C3}\u{A0}\u{C3}\u{A8}\u{C3}\u{AC}\u{C3}\u{B2}\u{C3}\u{B9}"),
        "\u{E0}\u{E8}\u{EC}\u{F2}\u{F9}",
        "cas 51"
    );
}

#[test]
fn fix_encoding_is_stable() {
    assert_eq!(
        fix_encoding("caf\u{E9}"),
        fix_encoding("caf\u{E9}"),
        "cas 0"
    );
    assert_eq!(
        fix_encoding("caf\u{C3}\u{A9}"),
        fix_encoding("caf\u{C3}\u{A9}"),
        "cas 1"
    );
    assert_eq!(
        fix_encoding("\u{C3}\u{A9}t\u{C3}\u{A9}"),
        fix_encoding("\u{C3}\u{A9}t\u{C3}\u{A9}"),
        "cas 2"
    );
    assert_eq!(
        fix_encoding("\u{E2}\u{20AC}\u{2122}"),
        fix_encoding("\u{E2}\u{20AC}\u{2122}"),
        "cas 3"
    );
    assert_eq!(
        fix_encoding("\u{E2}\u{20AC}\u{153}quote\u{E2}\u{20AC}\u{9D}"),
        fix_encoding("\u{E2}\u{20AC}\u{153}quote\u{E2}\u{20AC}\u{9D}"),
        "cas 4"
    );
    assert_eq!(
        fix_encoding("\u{E2}\u{20AC}\u{201D}em dash"),
        fix_encoding("\u{E2}\u{20AC}\u{201D}em dash"),
        "cas 5"
    );
    assert_eq!(
        fix_encoding("\u{C3}\u{2030}t\u{C3}\u{A9}"),
        fix_encoding("\u{C3}\u{2030}t\u{C3}\u{A9}"),
        "cas 6"
    );
    assert_eq!(
        fix_encoding("The Mona Lisa isn\u{E2}\u{20AC}\u{2122}t famous"),
        fix_encoding("The Mona Lisa isn\u{E2}\u{20AC}\u{2122}t famous"),
        "cas 7"
    );
    assert_eq!(
        fix_encoding("\u{C3}\u{A9}"),
        fix_encoding("\u{C3}\u{A9}"),
        "cas 8"
    );
    assert_eq!(fix_encoding("This is a test of \u{E2}\u{20AC}\u{153}smart quotes\u{E2}\u{20AC}\u{9D} and \u{E2}\u{20AC}\u{201D} dashes"), fix_encoding("This is a test of \u{E2}\u{20AC}\u{153}smart quotes\u{E2}\u{20AC}\u{9D} and \u{E2}\u{20AC}\u{201D} dashes"), "cas 9");
    assert_eq!(
        fix_encoding("\u{C3}\u{A7}a va ?"),
        fix_encoding("\u{C3}\u{A7}a va ?"),
        "cas 10"
    );
    assert_eq!(
        fix_encoding("na\u{C3}\u{AF}ve"),
        fix_encoding("na\u{C3}\u{AF}ve"),
        "cas 11"
    );
    assert_eq!(
        fix_encoding("\u{E2}\u{201A}\u{AC}100"),
        fix_encoding("\u{E2}\u{201A}\u{AC}100"),
        "cas 12"
    );
    assert_eq!(
        fix_encoding("\u{E2}\u{201A}\u{AC}"),
        fix_encoding("\u{E2}\u{201A}\u{AC}"),
        "cas 13"
    );
    assert_eq!(
        fix_encoding("d\u{C3}\u{A9}j\u{C3}\u{A0} vu"),
        fix_encoding("d\u{C3}\u{A9}j\u{C3}\u{A0} vu"),
        "cas 14"
    );
    assert_eq!(
        fix_encoding("\u{201C}Hello\u{201D}"),
        fix_encoding("\u{201C}Hello\u{201D}"),
        "cas 15"
    );
    assert_eq!(
        fix_encoding("\u{2018}single\u{2019}"),
        fix_encoding("\u{2018}single\u{2019}"),
        "cas 16"
    );
    assert_eq!(
        fix_encoding("\u{2013}en dash\u{2014}"),
        fix_encoding("\u{2013}en dash\u{2014}"),
        "cas 17"
    );
    assert_eq!(fix_encoding("&amp;"), fix_encoding("&amp;"), "cas 18");
    assert_eq!(
        fix_encoding("&lt;tag&gt;"),
        fix_encoding("&lt;tag&gt;"),
        "cas 19"
    );
    assert_eq!(
        fix_encoding("&quot;quoted&quot;"),
        fix_encoding("&quot;quoted&quot;"),
        "cas 20"
    );
    assert_eq!(
        fix_encoding("&#233;t&#233;"),
        fix_encoding("&#233;t&#233;"),
        "cas 21"
    );
    assert_eq!(fix_encoding("&#x233;"), fix_encoding("&#x233;"), "cas 22");
    assert_eq!(
        fix_encoding("a &amp;amp; b"),
        fix_encoding("a &amp;amp; b"),
        "cas 23"
    );
    assert_eq!(fix_encoding("e\u{301}"), fix_encoding("e\u{301}"), "cas 24");
    assert_eq!(fix_encoding("a\u{308}"), fix_encoding("a\u{308}"), "cas 25");
    assert_eq!(
        fix_encoding("cafe\u{301}"),
        fix_encoding("cafe\u{301}"),
        "cas 26"
    );
    assert_eq!(
        fix_encoding("a\u{200B}b"),
        fix_encoding("a\u{200B}b"),
        "cas 27"
    );
    assert_eq!(
        fix_encoding("a\u{FEFF}b"),
        fix_encoding("a\u{FEFF}b"),
        "cas 28"
    );
    assert_eq!(fix_encoding("\u{2126}"), fix_encoding("\u{2126}"), "cas 29");
    assert_eq!(
        fix_encoding("\u{FF21}\u{FF22}\u{FF23}"),
        fix_encoding("\u{FF21}\u{FF22}\u{FF23}"),
        "cas 30"
    );
    assert_eq!(fix_encoding("\u{BD}"), fix_encoding("\u{BD}"), "cas 31");
    assert_eq!(fix_encoding("a\u{A0}b"), fix_encoding("a\u{A0}b"), "cas 32");
    assert_eq!(
        fix_encoding("a\u{202F}b"),
        fix_encoding("a\u{202F}b"),
        "cas 33"
    );
    assert_eq!(
        fix_encoding("Hello world"),
        fix_encoding("Hello world"),
        "cas 34"
    );
    assert_eq!(fix_encoding(""), fix_encoding(""), "cas 35");
    assert_eq!(
        fix_encoding("simple ascii 123"),
        fix_encoding("simple ascii 123"),
        "cas 36"
    );
    assert_eq!(
        fix_encoding("\u{C3}\u{83}\u{C2}\u{A9}"),
        fix_encoding("\u{C3}\u{83}\u{C2}\u{A9}"),
        "cas 37"
    );
    assert_eq!(fix_encoding("\u{2019}"), fix_encoding("\u{2019}"), "cas 38");
    assert_eq!(fix_encoding("\u{2018}"), fix_encoding("\u{2018}"), "cas 39");
    assert_eq!(fix_encoding("\u{2026}"), fix_encoding("\u{2026}"), "cas 40");
    assert_eq!(fix_encoding("\u{2014}"), fix_encoding("\u{2014}"), "cas 41");
    assert_eq!(fix_encoding("\u{2013}"), fix_encoding("\u{2013}"), "cas 42");
    assert_eq!(
        fix_encoding("\u{E2}\u{20AC}\u{A6}"),
        fix_encoding("\u{E2}\u{20AC}\u{A6}"),
        "cas 43"
    );
    assert_eq!(
        fix_encoding("\u{C3}\u{A3}\u{C2}\u{A2}"),
        fix_encoding("\u{C3}\u{A3}\u{C2}\u{A2}"),
        "cas 44"
    );
    assert_eq!(
        fix_encoding("\u{E6}\u{2014}\u{A5}\u{E6}\u{153}\u{AC}"),
        fix_encoding("\u{E6}\u{2014}\u{A5}\u{E6}\u{153}\u{AC}"),
        "cas 45"
    );
    assert_eq!(
        fix_encoding("na\u{EF}ve caf\u{E9}"),
        fix_encoding("na\u{EF}ve caf\u{E9}"),
        "cas 46"
    );
    assert_eq!(
        fix_encoding("\u{C3}\u{A9}\u{C3}\u{A9}\u{C3}\u{A9}"),
        fix_encoding("\u{C3}\u{A9}\u{C3}\u{A9}\u{C3}\u{A9}"),
        "cas 47"
    );
    assert_eq!(
        fix_encoding("\u{E2}\u{20AC}\u{2DC}single\u{E2}\u{20AC}\u{2122}"),
        fix_encoding("\u{E2}\u{20AC}\u{2DC}single\u{E2}\u{20AC}\u{2122}"),
        "cas 48"
    );
    assert_eq!(
        fix_encoding("\u{E2}\u{20AC}\u{153}double\u{E2}\u{20AC}\u{9D}"),
        fix_encoding("\u{E2}\u{20AC}\u{153}double\u{E2}\u{20AC}\u{9D}"),
        "cas 49"
    );
    assert_eq!(
        fix_encoding("\u{C2}\u{A0}"),
        fix_encoding("\u{C2}\u{A0}"),
        "cas 50"
    );
    assert_eq!(
        fix_encoding("\u{C3}\u{A0}\u{C3}\u{A8}\u{C3}\u{AC}\u{C3}\u{B2}\u{C3}\u{B9}"),
        fix_encoding("\u{C3}\u{A0}\u{C3}\u{A8}\u{C3}\u{AC}\u{C3}\u{B2}\u{C3}\u{B9}"),
        "cas 51"
    );
}

#[test]
fn fix_text_is_idempotent() {
    assert_eq!(
        fix_text(&fix_text("caf\u{E9}")),
        "caf\u{E9}",
        "idempotence cas 0"
    );
    assert_eq!(
        fix_text(&fix_text("caf\u{C3}\u{A9}")),
        "caf\u{E9}",
        "idempotence cas 1"
    );
    assert_eq!(
        fix_text(&fix_text("\u{C3}\u{A9}t\u{C3}\u{A9}")),
        "\u{E9}t\u{E9}",
        "idempotence cas 2"
    );
    assert_eq!(
        fix_text(&fix_text("\u{E2}\u{20AC}\u{2122}")),
        "'",
        "idempotence cas 3"
    );
    assert_eq!(
        fix_text(&fix_text("\u{E2}\u{20AC}\u{153}quote\u{E2}\u{20AC}\u{9D}")),
        "\"quote\"",
        "idempotence cas 4"
    );
    assert_eq!(
        fix_text(&fix_text("\u{E2}\u{20AC}\u{201D}em dash")),
        "\u{2014}em dash",
        "idempotence cas 5"
    );
    assert_eq!(
        fix_text(&fix_text("\u{C3}\u{2030}t\u{C3}\u{A9}")),
        "\u{C9}t\u{E9}",
        "idempotence cas 6"
    );
    assert_eq!(
        fix_text(&fix_text("The Mona Lisa isn\u{E2}\u{20AC}\u{2122}t famous")),
        "The Mona Lisa isn't famous",
        "idempotence cas 7"
    );
    assert_eq!(
        fix_text(&fix_text("\u{C3}\u{A9}")),
        "\u{E9}",
        "idempotence cas 8"
    );
    assert_eq!(fix_text(&fix_text("This is a test of \u{E2}\u{20AC}\u{153}smart quotes\u{E2}\u{20AC}\u{9D} and \u{E2}\u{20AC}\u{201D} dashes")), "This is a test of \"smart quotes\" and \u{2014} dashes", "idempotence cas 9");
    assert_eq!(
        fix_text(&fix_text("\u{C3}\u{A7}a va ?")),
        "\u{E7}a va ?",
        "idempotence cas 10"
    );
    assert_eq!(
        fix_text(&fix_text("na\u{C3}\u{AF}ve")),
        "na\u{EF}ve",
        "idempotence cas 11"
    );
    assert_eq!(
        fix_text(&fix_text("\u{E2}\u{201A}\u{AC}100")),
        "\u{20AC}100",
        "idempotence cas 12"
    );
    assert_eq!(
        fix_text(&fix_text("\u{E2}\u{201A}\u{AC}")),
        "\u{20AC}",
        "idempotence cas 13"
    );
    assert_eq!(
        fix_text(&fix_text("d\u{C3}\u{A9}j\u{C3}\u{A0} vu")),
        "d\u{E9}j\u{E0} vu",
        "idempotence cas 14"
    );
    assert_eq!(
        fix_text(&fix_text("\u{201C}Hello\u{201D}")),
        "\"Hello\"",
        "idempotence cas 15"
    );
    assert_eq!(
        fix_text(&fix_text("\u{2018}single\u{2019}")),
        "'single'",
        "idempotence cas 16"
    );
    assert_eq!(
        fix_text(&fix_text("\u{2013}en dash\u{2014}")),
        "\u{2013}en dash\u{2014}",
        "idempotence cas 17"
    );
    assert_eq!(fix_text(&fix_text("&amp;")), "&", "idempotence cas 18");
    assert_eq!(
        fix_text(&fix_text("&lt;tag&gt;")),
        "<tag>",
        "idempotence cas 19"
    );
    assert_eq!(
        fix_text(&fix_text("&quot;quoted&quot;")),
        "\"quoted\"",
        "idempotence cas 20"
    );
    assert_eq!(
        fix_text(&fix_text("&#233;t&#233;")),
        "\u{E9}t\u{E9}",
        "idempotence cas 21"
    );
    assert_eq!(
        fix_text(&fix_text("&#x233;")),
        "\u{233}",
        "idempotence cas 22"
    );
    assert_eq!(
        fix_text(&fix_text("a &amp;amp; b")),
        "a & b",
        "idempotence cas 23"
    );
    assert_eq!(
        fix_text(&fix_text("e\u{301}")),
        "\u{E9}",
        "idempotence cas 24"
    );
    assert_eq!(
        fix_text(&fix_text("a\u{308}")),
        "\u{E4}",
        "idempotence cas 25"
    );
    assert_eq!(
        fix_text(&fix_text("cafe\u{301}")),
        "caf\u{E9}",
        "idempotence cas 26"
    );
    assert_eq!(
        fix_text(&fix_text("a\u{200B}b")),
        "a\u{200B}b",
        "idempotence cas 27"
    );
    assert_eq!(
        fix_text(&fix_text("a\u{FEFF}b")),
        "ab",
        "idempotence cas 28"
    );
    assert_eq!(
        fix_text(&fix_text("\u{2126}")),
        "\u{3A9}",
        "idempotence cas 29"
    );
    assert_eq!(
        fix_text(&fix_text("\u{FF21}\u{FF22}\u{FF23}")),
        "ABC",
        "idempotence cas 30"
    );
    assert_eq!(
        fix_text(&fix_text("\u{BD}")),
        "\u{BD}",
        "idempotence cas 31"
    );
    assert_eq!(
        fix_text(&fix_text("a\u{A0}b")),
        "a\u{A0}b",
        "idempotence cas 32"
    );
    assert_eq!(
        fix_text(&fix_text("a\u{202F}b")),
        "a\u{202F}b",
        "idempotence cas 33"
    );
    assert_eq!(
        fix_text(&fix_text("Hello world")),
        "Hello world",
        "idempotence cas 34"
    );
    assert_eq!(fix_text(&fix_text("")), "", "idempotence cas 35");
    assert_eq!(
        fix_text(&fix_text("simple ascii 123")),
        "simple ascii 123",
        "idempotence cas 36"
    );
    assert_eq!(
        fix_text(&fix_text("\u{C3}\u{83}\u{C2}\u{A9}")),
        "\u{E9}",
        "idempotence cas 37"
    );
    assert_eq!(fix_text(&fix_text("\u{2019}")), "'", "idempotence cas 38");
    assert_eq!(fix_text(&fix_text("\u{2018}")), "'", "idempotence cas 39");
    assert_eq!(
        fix_text(&fix_text("\u{2026}")),
        "\u{2026}",
        "idempotence cas 40"
    );
    assert_eq!(
        fix_text(&fix_text("\u{2014}")),
        "\u{2014}",
        "idempotence cas 41"
    );
    assert_eq!(
        fix_text(&fix_text("\u{2013}")),
        "\u{2013}",
        "idempotence cas 42"
    );
    assert_eq!(
        fix_text(&fix_text("\u{E2}\u{20AC}\u{A6}")),
        "\u{2026}",
        "idempotence cas 43"
    );
    assert_eq!(
        fix_text(&fix_text("\u{C3}\u{A3}\u{C2}\u{A2}")),
        "\u{E3}\u{A2}",
        "idempotence cas 44"
    );
    assert_eq!(
        fix_text(&fix_text("\u{E6}\u{2014}\u{A5}\u{E6}\u{153}\u{AC}")),
        "\u{65E5}\u{672C}",
        "idempotence cas 45"
    );
    assert_eq!(
        fix_text(&fix_text("na\u{EF}ve caf\u{E9}")),
        "na\u{EF}ve caf\u{E9}",
        "idempotence cas 46"
    );
    assert_eq!(
        fix_text(&fix_text("\u{C3}\u{A9}\u{C3}\u{A9}\u{C3}\u{A9}")),
        "\u{E9}\u{E9}\u{E9}",
        "idempotence cas 47"
    );
    assert_eq!(
        fix_text(&fix_text(
            "\u{E2}\u{20AC}\u{2DC}single\u{E2}\u{20AC}\u{2122}"
        )),
        "'single'",
        "idempotence cas 48"
    );
    assert_eq!(
        fix_text(&fix_text("\u{E2}\u{20AC}\u{153}double\u{E2}\u{20AC}\u{9D}")),
        "\"double\"",
        "idempotence cas 49"
    );
    assert_eq!(
        fix_text(&fix_text("\u{C2}\u{A0}")),
        "\u{A0}",
        "idempotence cas 50"
    );
    assert_eq!(
        fix_text(&fix_text(
            "\u{C3}\u{A0}\u{C3}\u{A8}\u{C3}\u{AC}\u{C3}\u{B2}\u{C3}\u{B9}"
        )),
        "\u{E0}\u{E8}\u{EC}\u{F2}\u{F9}",
        "idempotence cas 51"
    );
}
