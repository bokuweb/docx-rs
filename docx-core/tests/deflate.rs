use docx_rs::{read_docx, Docx, Paragraph, Run};
use std::io::Cursor;

#[test]
fn write_and_read_deflated_docx() {
    let mut output = Cursor::new(Vec::new());
    Docx::new()
        .add_paragraph(Paragraph::new().add_run(Run::new().add_text("Deflated")))
        .build()
        .pack(&mut output)
        .unwrap();
    let bytes = output.into_inner();

    let mut archive = zip::ZipArchive::new(Cursor::new(&bytes)).unwrap();
    for index in 0..archive.len() {
        let entry = archive.by_index(index).unwrap();
        if !entry.is_dir() {
            assert_eq!(
                entry.compression(),
                zip::CompressionMethod::Deflated,
                "entry {index}"
            );
        }
    }

    let docx = read_docx(&bytes).unwrap();
    assert!(docx.json().contains("Deflated"));
}
