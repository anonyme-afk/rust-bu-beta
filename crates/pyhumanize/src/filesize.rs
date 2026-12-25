//! Tailles de fichiers lisibles, dans l'esprit de `humanize.naturalsize`.

/// Format de la taille : décimal (ko, Mo…), binaire (KiB, MiB…) ou GNU (ls -h).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SizeStyle {
    /// Décimal, base 1000 : `3.0 kB`, `3.0 MB` (défaut de Python).
    #[default]
    Decimal,
    /// Binaire, base 1024 : `2.9 KiB`, `2.9 MiB`.
    Binary,
    /// Style GNU `ls -h` : `2.9K`, `2.9M`.
    Gnu,
}

/// Formate une taille en octets de façon lisible, comme
/// `humanize.naturalsize(value, binary=…, gnu=…)`.
///
/// ```
/// use pyhumanize::{naturalsize, SizeStyle};
///
/// assert_eq!(naturalsize(3000.0, SizeStyle::Decimal, "%.1f"), "3.0 kB");
/// assert_eq!(naturalsize(3000.0, SizeStyle::Binary, "%.1f"), "2.9 KiB");
/// assert_eq!(naturalsize(3000.0, SizeStyle::Gnu, "%.1f"), "2.9K");
/// assert_eq!(naturalsize(1.0, SizeStyle::Decimal, "%.1f"), "1 Byte");
/// assert_eq!(naturalsize(-300.0, SizeStyle::Decimal, "%.1f"), "-300 Bytes");
/// ```
#[must_use]
pub fn naturalsize(value: f64, style: SizeStyle, format: &str) -> String {
    let (base, units, bytes_label, single_byte_label): (f64, &[&str], &str, &str) = match style {
        SizeStyle::Decimal => (
            1000.0,
            &["kB", "MB", "GB", "TB", "PB", "EB", "ZB", "YB"],
            "Bytes",
            "Byte",
        ),
        SizeStyle::Binary => (
            1024.0,
            &["KiB", "MiB", "GiB", "TiB", "PiB", "EiB", "ZiB", "YiB"],
            "Bytes",
            "Byte",
        ),
        SizeStyle::Gnu => (1024.0, &["K", "M", "G", "T", "P", "E", "Z", "Y"], "B", "B"),
    };
    let bytes = value.abs();
    let sign = if value < 0.0 { "-" } else { "" };
    if bytes == 1.0 {
        return match style {
            SizeStyle::Gnu => format!("{sign}1{single_byte_label}"),
            _ => format!("{sign}1 {single_byte_label}"),
        };
    }
    if bytes < base {
        return match style {
            SizeStyle::Gnu => format!("{sign}{bytes:.0}{bytes_label}"),
            _ => format!("{sign}{bytes:.0} {bytes_label}"),
        };
    }
    let mut unit_index = 0;
    let mut scaled = bytes / base;
    while scaled >= base && unit_index < units.len() - 1 {
        scaled /= base;
        unit_index += 1;
    }
    let unit = units[unit_index];
    if style == SizeStyle::Gnu {
        return format!("{sign}{format} {unit}", format = gnu_format(format, scaled))
            .replace(' ', "");
    }
    format!("{sign}{} {unit}", sprintf(format, scaled))
}

/// Applique un format de type printf limité aux usages de `naturalsize`
/// (`%.Nf`, `%d`, `%s`).
fn sprintf(format: &str, value: f64) -> String {
    if let Some(rest) = format.strip_prefix("%.") {
        if let Some(digits) = rest.strip_suffix('f') {
            let digits: usize = digits.parse().unwrap_or(1);
            return format!("{value:.digits$}");
        }
    }
    if format == "%d" {
        return format!("{}", value as i64);
    }
    format!("{value}")
}

/// Version GNU : pas d'espace avant l'unité, une décimale si nécessaire.
fn gnu_format(format: &str, value: f64) -> String {
    let rendered = sprintf(format, value);
    // Python naturalsize(gnu=True) : tronque « .0 » final.
    if let Some(stripped) = rendered.strip_suffix(".0") {
        stripped.to_string()
    } else {
        rendered
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimal_style() {
        assert_eq!(naturalsize(0.0, SizeStyle::Decimal, "%.1f"), "0 Bytes");
        assert_eq!(naturalsize(1.0, SizeStyle::Decimal, "%.1f"), "1 Byte");
        assert_eq!(naturalsize(300.0, SizeStyle::Decimal, "%.1f"), "300 Bytes");
        assert_eq!(naturalsize(3000.0, SizeStyle::Decimal, "%.1f"), "3.0 kB");
        assert_eq!(naturalsize(3000000.0, SizeStyle::Decimal, "%.1f"), "3.0 MB");
        assert_eq!(naturalsize(3e9, SizeStyle::Decimal, "%.1f"), "3.0 GB");
        assert_eq!(naturalsize(1e12, SizeStyle::Decimal, "%.1f"), "1.0 TB");
        assert_eq!(naturalsize(1e15, SizeStyle::Decimal, "%.1f"), "1.0 PB");
        assert_eq!(naturalsize(1e18, SizeStyle::Decimal, "%.1f"), "1.0 EB");
        assert_eq!(naturalsize(1e21, SizeStyle::Decimal, "%.1f"), "1.0 ZB");
        // Formats personnalisés.
        assert_eq!(naturalsize(3000.0, SizeStyle::Decimal, "%.2f"), "3.00 kB");
        assert_eq!(naturalsize(3000000.0, SizeStyle::Decimal, "%.1f"), "3.0 MB");
        // Négatifs.
        assert_eq!(
            naturalsize(-300.0, SizeStyle::Decimal, "%.1f"),
            "-300 Bytes"
        );
        assert_eq!(
            naturalsize(-3000000.0, SizeStyle::Decimal, "%.1f"),
            "-3.0 MB"
        );
    }

    #[test]
    fn binary_style() {
        assert_eq!(naturalsize(0.0, SizeStyle::Binary, "%.1f"), "0 Bytes");
        assert_eq!(naturalsize(1.0, SizeStyle::Binary, "%.1f"), "1 Byte");
        assert_eq!(naturalsize(300.0, SizeStyle::Binary, "%.1f"), "300 Bytes");
        assert_eq!(naturalsize(3000.0, SizeStyle::Binary, "%.1f"), "2.9 KiB");
        assert_eq!(naturalsize(3000000.0, SizeStyle::Binary, "%.1f"), "2.9 MiB");
        assert_eq!(naturalsize(3e9, SizeStyle::Binary, "%.1f"), "2.8 GiB");
        assert_eq!(naturalsize(1e12, SizeStyle::Binary, "%.1f"), "931.3 GiB");
        assert_eq!(naturalsize(1e15, SizeStyle::Binary, "%.1f"), "909.5 TiB");
    }

    #[test]
    fn gnu_style() {
        assert_eq!(naturalsize(1.0, SizeStyle::Gnu, "%.1f"), "1B");
        assert_eq!(naturalsize(300.0, SizeStyle::Gnu, "%.1f"), "300B");
        assert_eq!(naturalsize(3000.0, SizeStyle::Gnu, "%.1f"), "2.9K");
        assert_eq!(naturalsize(3000000.0, SizeStyle::Gnu, "%.1f"), "2.9M");
        assert_eq!(naturalsize(3e9, SizeStyle::Gnu, "%.1f"), "2.8G");
    }
}
