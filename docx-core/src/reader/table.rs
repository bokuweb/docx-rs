use std::io::Read;
use std::str::FromStr;

use super::*;
use crate::types::*;

impl ElementReader for Table {
    fn read<R: Read>(r: &mut EventReader<R>, _: &[OwnedAttribute]) -> Result<Self, ReaderError> {
        let mut t = Table::without_borders(vec![]);
        let mut grid_col: Vec<usize> = vec![];
        loop {
            let e = r.next_event();
            match e {
                Ok(XmlEvent::StartElement {
                    attributes, name, ..
                }) => {
                    let e = XMLElement::from_str(&name.local_name).unwrap();

                    ignore::ignore_element(e.clone(), XMLElement::TablePropertyChange, r);
                    ignore::ignore_element(e.clone(), XMLElement::TableGridChange, r);

                    match e {
                        XMLElement::TableRow => {
                            t = t.add_row(TableRow::read(r, &attributes)?);
                            continue;
                        }
                        XMLElement::TableWidth => {
                            if let Ok((w, width_type)) = read_width(&attributes) {
                                t = t.width(w as usize, width_type);
                            }
                            continue;
                        }
                        XMLElement::TableProperty => {
                            if let Ok(p) = TableProperty::read(r, &attributes) {
                                t.property = p;
                            }
                        }
                        XMLElement::Justification => {
                            t = t.align(TableAlignmentType::from_str(&attributes[0].value)?);
                        }
                        XMLElement::TableIndent => {
                            if let Ok((w, _)) = read_width(&attributes) {
                                t = t.indent(w as i32);
                            }
                            continue;
                        }
                        XMLElement::TableBorders => {
                            if let Ok(borders) = TableBorders::read(r, &attributes) {
                                t = t.set_borders(borders);
                            }
                        }
                        XMLElement::TableStyle => {
                            if let Some(s) = read_val(&attributes) {
                                t = t.style(s);
                            }
                        }
                        XMLElement::TableCellMargin => {
                            if let Ok(margins) = TableCellMargins::read(r, &attributes) {
                                t = t.margins(margins)
                            }
                        }
                        XMLElement::GridCol => {
                            // Keep the column even if its width is unreadable.
                            let w = read_width(&attributes).map_or(0, |(w, _)| w);
                            grid_col.push(w as usize);
                        }
                        _ => {}
                    }
                }
                Ok(XmlEvent::EndElement { name, .. }) => {
                    let e = XMLElement::from_str(&name.local_name).unwrap();
                    if e == XMLElement::Table {
                        t = t.set_grid(grid_col);
                        return Ok(t);
                    }
                }
                Err(_) => return Err(ReaderError::XMLReadError),
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_read_table_with_width_prop() {
        let c = r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
<w:tbl>
    <w:tblPr>
        <w:tblW w:w="9638" w:type="dxa"/>
    </w:tblPr>
    <w:tblGrid>
        <w:gridCol w:w="3212"/>
        <w:gridCol w:w="3213"/>
        <w:gridCol w:w="3213"/>
    </w:tblGrid>
</w:tbl>
</w:document>"#;
        let mut parser = EventReader::new(c.as_bytes());
        let t = Table::read(&mut parser, &[]).unwrap();
        assert_eq!(
            t,
            Table::without_borders(vec![])
                .set_grid(vec![3212, 3213, 3213])
                .width(9638, WidthType::Dxa)
        );
    }

    #[test]
    fn test_read_table_with_layout() {
        let c = r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
<w:tbl>
    <w:tblPr>
        <w:jc w:val="center"/>
        <w:tblInd w:w="100" w:type="dxa"/>
        <w:tblLayout w:type="fixed"/>
    </w:tblPr>
</w:tbl>
</w:document>"#;
        let mut parser = EventReader::new(c.as_bytes());
        let t = Table::read(&mut parser, &[]).unwrap();
        assert_eq!(
            t,
            Table::without_borders(vec![])
                .align(TableAlignmentType::Center)
                .indent(100)
                .layout(TableLayoutType::Fixed)
        );
    }

    fn read_table(width: &str) -> Table {
        let c = format!(
            r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
<w:tbl>
    <w:tblPr>
        <w:tblW w:w="{width}" w:type="dxa"/>
        <w:tblInd w:w="{width}" w:type="dxa"/>
        <w:tblLayout w:type="fixed"/>
    </w:tblPr>
    <w:tblGrid>
        <w:gridCol w:w="{width}"/>
        <w:gridCol w:w="3213"/>
    </w:tblGrid>
    <w:tr>
        <w:tc>
            <w:tcPr>
                <w:tcW w:w="{width}" w:type="dxa"/>
                <w:gridSpan w:val="2"/>
            </w:tcPr>
            <w:p/>
        </w:tc>
    </w:tr>
</w:tbl>
</w:document>"#
        );
        let mut parser = EventReader::new(c.as_bytes());
        Table::read(&mut parser, &[]).unwrap()
    }

    fn table_with_cell(cell: TableCell) -> Table {
        Table::without_borders(vec![TableRow::new(vec![cell
            .add_paragraph(Paragraph::new())
            .grid_span(2)])])
        .layout(TableLayoutType::Fixed)
    }

    #[test]
    fn test_read_table_with_universal_measure() {
        assert_eq!(
            read_table("2.54cm"),
            table_with_cell(TableCell::new().width(1440, WidthType::Dxa))
                .set_grid(vec![1440, 3213])
                .width(1440, WidthType::Dxa)
                .indent(1440)
        );
    }

    #[test]
    fn test_read_table_with_unreadable_width() {
        // Only the unreadable widths are dropped. The grid keeps its column count.
        assert_eq!(
            read_table("auto"),
            table_with_cell(TableCell::new()).set_grid(vec![0, 3213])
        );
    }
}
