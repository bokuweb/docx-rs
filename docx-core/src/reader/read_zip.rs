use std::io::{Cursor, Read};

use super::ReaderError;

pub fn read_zip(
    archive: &mut zip::read::ZipArchive<Cursor<&[u8]>>,
    name: &str,
) -> Result<Vec<u8>, ReaderError> {
    // Archives zipped on Windows keep '\' in paths, replace them to avoid zip error.
    let normalized;
    let path = if name.contains('\\') {
        normalized = name.replace('\\', "/");
        normalized.trim_start_matches('/')
    } else {
        name.trim_start_matches('/')
    };
    let mut xml = archive.by_name(path)?;
    let capacity = usize::try_from(xml.size()).unwrap_or(0);
    let mut data = Vec::with_capacity(capacity);
    xml.read_to_end(&mut data)
        .map_err(zip::result::ZipError::Io)?;
    // Remove BOM
    if data.starts_with(&[0xef, 0xbb, 0xbf]) {
        data.copy_within(3.., 0);
        data.truncate(data.len() - 3);
    }
    Ok(data)
}

/// OPC ZIP item names are ASCII (ECMA-376 Part 2, 7.3.3). An extra-field
/// override must not silently redirect an ASCII relationship to another part.
pub(crate) fn validate_ascii_part_names(
    bytes: &[u8],
    archive: &mut zip::read::ZipArchive<Cursor<&[u8]>>,
) -> Result<(), ReaderError> {
    let invalid_header =
        || zip::result::ZipError::InvalidArchive("Invalid ZIP filename header".into());
    for index in 0..archive.len() {
        let entry = archive.by_index_raw(index)?;
        for (start, length_offset, name_offset) in [
            (entry.header_start(), 26, 30),
            (entry.central_header_start(), 28, 46),
        ] {
            let start = usize::try_from(start).map_err(|_| invalid_header())?;
            let header = bytes.get(start..).ok_or_else(invalid_header)?;
            let length = header
                .get(length_offset..length_offset + 2)
                .ok_or_else(invalid_header)?;
            let name_length = usize::from(u16::from_le_bytes([length[0], length[1]]));
            let raw_name = header
                .get(name_offset..name_offset + name_length)
                .ok_or_else(invalid_header)?;
            if raw_name.is_ascii() && raw_name != entry.name()?.as_bytes() {
                return Err(zip::result::ZipError::InvalidArchive(
                    "ASCII ZIP part name disagrees with resolved filename".into(),
                )
                .into());
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{ErrorKind, Write};
    use zip::{write::SimpleFileOptions, CompressionMethod, ZipArchive, ZipWriter};

    fn stored_part(bytes: &[u8]) -> Vec<u8> {
        let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        writer.start_file("word/document.xml", options).unwrap();
        writer.write_all(bytes).unwrap();
        writer.finish().unwrap().into_inner()
    }

    #[test]
    fn zip_part_reports_a_read_error_after_the_member_opens() {
        let part = b"<document>text</document>";
        let mut bytes = stored_part(part);
        let mut intact = ZipArchive::new(Cursor::new(bytes.as_slice())).unwrap();
        assert_eq!(read_zip(&mut intact, "word/document.xml").unwrap(), part);
        drop(intact);

        let offset = bytes.windows(part.len()).position(|s| s == part).unwrap();
        bytes[offset + b"<document>".len()] = b'n';
        let mut damaged = ZipArchive::new(Cursor::new(bytes.as_slice())).unwrap();
        assert!(matches!(
            read_zip(&mut damaged, "word/document.xml"),
            Err(ReaderError::ZipError(zip::result::ZipError::Io(ref e)))
                if e.kind() == ErrorKind::InvalidData
        ));
    }

    #[test]
    fn zip_part_keeps_paths_bom_and_empty_content() {
        for content in [b"".as_slice(), b"<document/>", b"\xef\xbb\xbf<document/>"] {
            let bytes = stored_part(content);
            let mut archive = ZipArchive::new(Cursor::new(bytes.as_slice())).unwrap();
            let expected = content.strip_prefix(b"\xef\xbb\xbf").unwrap_or(content);
            assert_eq!(
                read_zip(&mut archive, r"\word\document.xml").unwrap(),
                expected
            );
        }
    }
}
