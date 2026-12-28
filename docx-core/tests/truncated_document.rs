use docx_rs::{
    read_docx, CustomProps, DocumentChild, Docx, FromXML, Numberings, ReaderError, Styles,
};
use std::io::Cursor;
use std::sync::mpsc;
use std::time::Duration;

// Bound the wait so a regression fails the test instead of hanging the test suite.
fn assert_xml_error<T>(part: &str, read: impl FnOnce() -> Result<T, ReaderError> + Send + 'static) {
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(read().err());
    });
    let error = receiver
        .recv_timeout(Duration::from_secs(10))
        .unwrap_or_else(|e| panic!("reading {part} did not finish: {e}"));
    assert!(
        matches!(error, Some(ReaderError::XMLReadError)),
        "expected XMLReadError for {part}, got {error:?}"
    );
}

fn docx_with_body(body: &str) -> Vec<u8> {
    let mut package = Docx::new().build();
    package.document = format!(
        r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>{body}"#
    )
    .into_bytes();
    let mut bytes = Cursor::new(Vec::new());
    package.pack(&mut bytes).unwrap();
    bytes.into_inner()
}

#[test]
fn read_docx_returns_an_error_for_a_truncated_document() {
    for truncated in [
        "<w:p>",
        "<w:p><w:r>",
        "<w:p><w:r><w:t>x",
        "<w:tbl>",
        "<w:p><w:r><w:rPr><w:rPrChange>",
    ] {
        let bytes = docx_with_body(truncated);
        assert_xml_error(truncated, move || read_docx(&bytes));
    }
}

#[test]
fn read_docx_preserves_text_in_a_complete_document() {
    let bytes =
        docx_with_body("<w:p><w:r><w:t>A &amp; B</w:t></w:r></w:p></w:body></w:document>\n");
    let doc = read_docx(&bytes).unwrap();
    let DocumentChild::Paragraph(p) = &doc.document.children[0] else {
        panic!("expected a paragraph");
    };
    assert_eq!(p.raw_text(), "A & B");
}

#[test]
fn truncated_part_readers_return_xml_errors() {
    assert_xml_error("styles", || Styles::from_xml("<w:styles>".as_bytes()));
    for xml in ["<w:numbering><w:abstractNum>", "<w:numbering><w:num>"] {
        assert_xml_error(xml, move || Numberings::from_xml(xml.as_bytes()));
    }
    assert_xml_error("custom properties", || {
        CustomProps::from_xml(r#"<Properties><property name="Title"><vt:lpwstr>x"#.as_bytes())
    });
}
