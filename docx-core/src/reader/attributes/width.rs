use std::str::FromStr;

use crate::reader::OwnedAttribute;

use crate::types::*;

use super::super::errors::*;

/// Twips per unit of `ST_UniversalMeasure`.
const UNIVERSAL_MEASURES: [(&str, f64); 6] = [
    ("mm", 1440.0 / 25.4),
    ("cm", 1440.0 / 2.54),
    ("in", 1440.0),
    ("pt", 20.0),
    ("pc", 240.0),
    ("pi", 240.0),
];

fn read_universal_measure(v: &str) -> Option<Result<isize, ReaderError>> {
    UNIVERSAL_MEASURES.iter().find_map(|(unit, twips)| {
        let number = v.strip_suffix(unit)?;
        Some(
            f64::from_str(number)
                .map(|n| (n * twips).round() as isize)
                .map_err(ReaderError::from),
        )
    })
}

/// Reads `w:w` and `w:type`. A `w:w` with a unit is converted to twips.
pub fn read_width(attrs: &[OwnedAttribute]) -> Result<(isize, WidthType), ReaderError> {
    let mut w = 0;
    let mut has_unit = false;
    let mut width_type = None;
    for a in attrs {
        // The parser returns `xmlns:w="..."` as an attribute named `w` too.
        if a.name.prefix.as_deref() == Some("xmlns") {
            continue;
        }
        let local_name = &a.name.local_name;
        if local_name == "type" {
            width_type = Some(WidthType::from_str(&a.value)?);
        } else if local_name == "w" {
            if let Some(v) = read_universal_measure(&a.value) {
                w = v?;
                has_unit = true;
            } else {
                w = f64::from_str(&a.value.replace('%', ""))? as isize;
            }
        }
    }
    let width_type = match width_type {
        None | Some(WidthType::Pct) if has_unit => WidthType::Dxa,
        Some(width_type) => width_type,
        None => WidthType::Auto,
    };
    Ok((w, width_type))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reader::{EventReader, XmlEvent};

    fn read(attrs: &[(&str, &str)]) -> Result<(isize, WidthType), ReaderError> {
        let attrs: String = attrs
            .iter()
            .map(|(name, value)| format!(r#" {name}="{value}""#))
            .collect();
        let xml = format!(r#"<w:tblW{attrs}/>"#);
        let mut parser = EventReader::new(xml.as_bytes());
        loop {
            if let XmlEvent::StartElement { attributes, .. } = parser.next_event().unwrap() {
                return read_width(&attributes);
            }
        }
    }

    #[test]
    fn test_read_width_number() {
        for (w, expected) in [("5000", 5000), ("-100", -100), ("50.5", 50), ("50%", 50)] {
            assert_eq!(
                read(&[("w:w", w), ("w:type", "dxa")]).unwrap(),
                (expected, WidthType::Dxa)
            );
        }
    }

    #[test]
    fn test_read_width_universal_measure() {
        for (w, expected) in [
            ("2.54cm", 1440),
            ("25.4mm", 1440),
            ("1in", 1440),
            ("400pt", 8000),
            ("6pc", 1440),
            ("6pi", 1440),
            ("-5.4pt", -108),
        ] {
            assert_eq!(
                read(&[("w:w", w), ("w:type", "dxa")]).unwrap(),
                (expected, WidthType::Dxa),
                "{w}"
            );
        }
    }

    #[test]
    fn test_read_width_universal_measure_type() {
        // Strict documents write an automatic width as `0pt`.
        assert_eq!(
            read(&[("w:w", "0pt"), ("w:type", "auto")]).unwrap(),
            (0, WidthType::Auto)
        );
        assert_eq!(read(&[("w:w", "10pt")]).unwrap(), (200, WidthType::Dxa));
        assert_eq!(
            read(&[("w:type", "pct"), ("w:w", "10pt")]).unwrap(),
            (200, WidthType::Dxa)
        );
    }

    #[test]
    fn test_read_width_ignores_namespace_declaration() {
        let ns = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
        for attrs in [
            [("xmlns:w", ns), ("w:w", "5000"), ("w:type", "dxa")],
            [("w:w", "5000"), ("w:type", "dxa"), ("xmlns:w", ns)],
        ] {
            assert_eq!(read(&attrs).unwrap(), (5000, WidthType::Dxa));
        }
    }

    #[test]
    fn test_read_width_unreadable() {
        for w in ["", "auto", "5,000", "cm", "10px", "あ"] {
            assert!(read(&[("w:w", w), ("w:type", "dxa")]).is_err(), "{w}");
        }
    }
}
