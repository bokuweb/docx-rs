use docx_rs::{read_docx, Docx, Paragraph, Run};
use std::io::{Cursor, Read, Write};
use std::sync::mpsc;
use std::time::Duration;

/// Packs a document and replaces `word/document.xml` with `document`.
fn docx_with_document_xml(document: &str) -> Vec<u8> {
    let mut original = Cursor::new(Vec::new());
    Docx::new()
        .add_paragraph(Paragraph::new().add_run(Run::new().add_text("Hello")))
        .build()
        .pack(&mut original)
        .unwrap();
    let mut source = zip::ZipArchive::new(Cursor::new(original.into_inner())).unwrap();
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for index in 0..source.len() {
        let mut entry = source.by_index(index).unwrap();
        let name = entry.name().unwrap().to_string();
        let mut contents = Vec::new();
        entry.read_to_end(&mut contents).unwrap();
        if name == "word/document.xml" {
            contents = document.as_bytes().to_vec();
        }
        writer
            .start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        writer.write_all(&contents).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

#[test]
fn read_docx_returns_an_error_for_a_truncated_document() {
    let prefix = r#"<?xml version="1.0" encoding="UTF-8"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>"#;
    for truncated in ["<w:p>", "<w:p><w:r>", "<w:p><w:r><w:t>x", "<w:tbl>"] {
        let bytes = docx_with_document_xml(&format!("{prefix}{truncated}"));
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || sender.send(read_docx(&bytes).is_ok()).unwrap());
        let is_ok = receiver
            .recv_timeout(Duration::from_secs(10))
            .unwrap_or_else(|_| {
                panic!("read_docx did not return for a document cut after {truncated}")
            });
        assert!(!is_ok, "a document cut after {truncated} was read");
    }
}
