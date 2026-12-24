use serde::Serialize;
use std::io::Write;

use super::*;
use crate::documents::BuildXML;
use crate::types::{AlignmentType, SpecialIndentType};
use crate::ParagraphBorderPosition;
use crate::{xml_builder::*, TextAlignmentType};

#[derive(Serialize, Debug, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct ParagraphProperty {
    pub run_property: RunProperty,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<ParagraphStyle>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub numbering_property: Option<NumberingProperty>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alignment: Option<Justification>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub indent: Option<Indent>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_spacing: Option<LineSpacing>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep_next: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep_lines: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bidi: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_break_before: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub widow_control: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outline_lvl: Option<OutlineLvl>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub section_property: Option<SectionProperty>,
    pub tabs: Vec<Tab>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paragraph_property_change: Option<ParagraphPropertyChange>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub borders: Option<ParagraphBorders>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frame_property: Option<FrameProperty>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_alignment: Option<TextAlignment>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adjust_right_ind: Option<AdjustRightInd>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snap_to_grid: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contextual_spacing: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kinsoku: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub word_wrap: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overflow_punct: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_line_punct: Option<bool>,
    #[serde(rename = "autoSpaceDN", skip_serializing_if = "Option::is_none")]
    pub auto_space_dn: Option<bool>,
    #[serde(rename = "autoSpaceDE", skip_serializing_if = "Option::is_none")]
    pub auto_space_de: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shading: Option<Shading>,
    // read only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) div_id: Option<String>,
}

// 17.3.1.26
// pPr (Paragraph Properties)
// This element specifies a set of paragraph properties which shall be applied to the contents of the parent
// paragraph after all style/numbering/table properties have been applied to the text. These properties are defined
// as direct formatting, since they are directly applied to the paragraph and supersede any formatting from styles.
impl ParagraphProperty {
    pub fn new() -> ParagraphProperty {
        Default::default()
    }

    pub fn kinsoku(mut self, v: bool) -> Self {
        self.kinsoku = Some(v);
        self
    }

    pub fn word_wrap(mut self, v: bool) -> Self {
        self.word_wrap = Some(v);
        self
    }

    pub fn overflow_punct(mut self, v: bool) -> Self {
        self.overflow_punct = Some(v);
        self
    }

    pub fn top_line_punct(mut self, v: bool) -> Self {
        self.top_line_punct = Some(v);
        self
    }

    pub fn auto_space_dn(mut self, v: bool) -> Self {
        self.auto_space_dn = Some(v);
        self
    }

    pub fn auto_space_de(mut self, v: bool) -> Self {
        self.auto_space_de = Some(v);
        self
    }

    pub fn align(mut self, alignment_type: AlignmentType) -> Self {
        self.alignment = Some(Justification::new(alignment_type.to_string()));
        self
    }

    pub fn style(mut self, style_id: &str) -> Self {
        self.style = Some(ParagraphStyle::new(Some(style_id)));
        self
    }

    pub fn indent(
        mut self,
        left: Option<i32>,
        special_indent: Option<SpecialIndentType>,
        end: Option<i32>,
        start_chars: Option<i32>,
    ) -> Self {
        self.indent = Some(Indent::new(left, special_indent, end, start_chars));
        self
    }

    pub fn numbering(mut self, id: NumberingId, level: IndentLevel) -> Self {
        self.numbering_property = Some(NumberingProperty::new().add_num(id, level));
        self
    }

    pub fn numbering_property(mut self, np: NumberingProperty) -> Self {
        self.numbering_property = Some(np);
        self
    }

    pub fn line_spacing(mut self, spacing: LineSpacing) -> Self {
        self.line_spacing = Some(spacing);
        self
    }

    pub fn character_spacing(mut self, spacing: i32) -> Self {
        self.run_property.character_spacing = Some(CharacterSpacing::new(spacing));
        self
    }

    pub fn snap_to_grid(mut self, v: bool) -> Self {
        self.snap_to_grid = Some(v);
        self
    }

    pub fn contextual_spacing(mut self, v: bool) -> Self {
        self.contextual_spacing = Some(v);
        self
    }

    pub fn shading(mut self, s: Shading) -> Self {
        self.shading = Some(s);
        self
    }

    pub fn keep_next(mut self, v: bool) -> Self {
        self.keep_next = Some(v);
        self
    }

    pub fn keep_lines(mut self, v: bool) -> Self {
        self.keep_lines = Some(v);
        self
    }

    pub fn outline_lvl(mut self, v: usize) -> Self {
        if v >= 10 {
            // clamped
            self.outline_lvl = Some(OutlineLvl::new(9));
            return self;
        }
        self.outline_lvl = Some(OutlineLvl::new(v));
        self
    }

    pub fn page_break_before(mut self, v: bool) -> Self {
        self.page_break_before = Some(v);
        self
    }
    pub fn bidi(mut self, v: bool) -> Self {
        self.bidi = Some(v);
        self
    }
    pub fn widow_control(mut self, v: bool) -> Self {
        self.widow_control = Some(v);
        self
    }

    pub fn add_tab(mut self, t: Tab) -> Self {
        self.tabs.push(t);
        self
    }

    pub fn section_property(mut self, s: SectionProperty) -> Self {
        self.section_property = Some(s);
        self
    }

    pub fn paragraph_property_change(mut self, p: ParagraphPropertyChange) -> Self {
        self.paragraph_property_change = Some(p);
        self
    }

    pub fn frame_property(mut self, s: FrameProperty) -> Self {
        self.frame_property = Some(s);
        self
    }

    pub fn run_property(mut self, s: RunProperty) -> Self {
        self.run_property = s;
        self
    }

    pub fn text_alignment(mut self, s: TextAlignmentType) -> Self {
        self.text_alignment = Some(TextAlignment::new(s));
        self
    }

    pub fn adjust_right_ind(mut self, s: isize) -> Self {
        self.adjust_right_ind = Some(AdjustRightInd::new(s));
        self
    }

    // Character-unit indents (hundredths of a character). These keep the
    // absolute values already set by `indent`, so call `indent` first.
    // If no indent exists yet, one is created with only the chars value set.
    pub fn start_chars(mut self, chars: i32) -> Self {
        self.indent = Some(self.indent.take().unwrap_or_default().start_chars(chars));
        self
    }

    pub fn end_chars(mut self, chars: i32) -> Self {
        self.indent = Some(self.indent.take().unwrap_or_default().end_chars(chars));
        self
    }

    pub fn hanging_chars(mut self, chars: i32) -> Self {
        self.indent = Some(self.indent.take().unwrap_or_default().hanging_chars(chars));
        self
    }

    pub fn first_line_chars(mut self, chars: i32) -> Self {
        self.indent = Some(
            self.indent
                .take()
                .unwrap_or_default()
                .first_line_chars(chars),
        );
        self
    }

    pub fn set_borders(mut self, borders: ParagraphBorders) -> Self {
        self.borders = Some(borders);
        self
    }

    pub fn set_border(mut self, border: ParagraphBorder) -> Self {
        self.borders = Some(self.borders.unwrap_or_default().set(border));
        self
    }

    pub fn clear_border(mut self, position: ParagraphBorderPosition) -> Self {
        self.borders = Some(self.borders.unwrap_or_default().clear(position));
        self
    }

    pub fn clear_all_borders(mut self) -> Self {
        self.borders = Some(self.borders.unwrap_or_default().clear_all());
        self
    }
}

impl ParagraphProperty {
    /// Writes the children in the sequence of CT_PPr in wml.xsd. With `general`, it writes
    /// the form of a style, a numbering level, the document defaults and `w:pPrChange`
    /// (CT_PPrGeneral and CT_PPrBase), which holds no `w:rPr` and no `w:sectPr`.
    fn build_in_order<W: Write>(
        &self,
        stream: crate::xml::writer::EventWriter<W>,
        general: bool,
    ) -> crate::xml::writer::Result<crate::xml::writer::EventWriter<W>> {
        XMLBuilder::from(stream)
            .open_paragraph_property()?
            .add_optional_child(&self.style)?
            .apply_if(self.keep_next, |b| b.keep_next())?
            .apply_if(self.keep_lines, |b| b.keep_lines())?
            .apply_if(self.page_break_before, |b| b.page_break_before())?
            .add_optional_child(&self.frame_property)?
            .apply_opt(self.widow_control, |flag, b| {
                b.widow_control(if flag { "1" } else { "0" })
            })?
            .add_optional_child(&self.numbering_property)?
            .add_optional_child(&self.borders)?
            .add_optional_child(&self.shading)?
            .apply_if(!self.tabs.is_empty(), |b| {
                b.open_tabs()?
                    .apply_each(&self.tabs, |tab, b| b.tab(tab.val, tab.leader, tab.pos))?
                    .close()
            })?
            .apply_opt(self.kinsoku, |v, b| b.kinsoku(if v { "1" } else { "0" }))?
            .apply_opt(self.word_wrap, |v, b| {
                b.word_wrap(if v { "1" } else { "0" })
            })?
            .apply_opt(self.overflow_punct, |v, b| {
                b.overflow_punct(if v { "1" } else { "0" })
            })?
            .apply_opt(self.top_line_punct, |v, b| {
                b.top_line_punct(if v { "1" } else { "0" })
            })?
            .apply_opt(self.auto_space_de, |v, b| {
                b.auto_space_de(if v { "1" } else { "0" })
            })?
            .apply_opt(self.auto_space_dn, |v, b| {
                b.auto_space_dn(if v { "1" } else { "0" })
            })?
            .apply_if(self.bidi, |b| b.bidi())?
            .add_optional_child(&self.adjust_right_ind)?
            .apply_opt(self.snap_to_grid, |v, b| b.snap_to_grid(v))?
            .add_optional_child(&self.line_spacing)?
            .add_optional_child(&self.indent)?
            .apply_opt(self.contextual_spacing, |v, b| b.contextual_spacing(v))?
            .add_optional_child(&self.alignment)?
            .add_optional_child(&self.text_alignment)?
            .add_optional_child(&self.outline_lvl)?
            .apply_if(!general, |b| {
                b.add_child(&self.run_property)?
                    .add_optional_child(&self.section_property)
            })?
            .add_optional_child(&self.paragraph_property_change)?
            .close()?
            .into_inner()
    }
}

impl BuildXML for ParagraphProperty {
    fn build_to<W: Write>(
        &self,
        stream: crate::xml::writer::EventWriter<W>,
    ) -> crate::xml::writer::Result<crate::xml::writer::EventWriter<W>> {
        self.build_in_order(stream, false)
    }
}

/// A paragraph property in a style, a numbering level, the document defaults or `w:pPrChange`.
pub(crate) struct GeneralParagraphProperty<'a>(pub(crate) &'a ParagraphProperty);

impl BuildXML for GeneralParagraphProperty<'_> {
    fn build_to<W: Write>(
        &self,
        stream: crate::xml::writer::EventWriter<W>,
    ) -> crate::xml::writer::Result<crate::xml::writer::EventWriter<W>> {
        self.0.build_in_order(stream, true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::LineSpacingType;
    use crate::types::SectionType;
    use crate::xml::test_utils::assert_xml_eq;
    use pretty_assertions::assert_eq;
    use std::str;

    #[test]
    fn test_default() {
        let c = ParagraphProperty::new();
        let b = c.build();
        assert_xml_eq(str::from_utf8(&b).unwrap(), r#"<w:pPr><w:rPr /></w:pPr>"#);
    }

    #[test]
    fn test_bidi() {
        let c = ParagraphProperty::new().bidi(true);
        let b = c.build();
        println!("-----Test bidi: {}", str::from_utf8(&b).unwrap());
        assert_xml_eq(
            str::from_utf8(&b).unwrap(),
            r#"<w:pPr><w:bidi /><w:rPr /></w:pPr>"#
        );
    }
    #[test]
    fn test_contextual_spacing() {
        let b = ParagraphProperty::new().contextual_spacing(true).build();
        assert_xml_eq(
            str::from_utf8(&b).unwrap(),
            r#"<w:pPr><w:contextualSpacing w:val="true" /><w:rPr /></w:pPr>"#,
        );

        let b = ParagraphProperty::new().contextual_spacing(false).build();
        assert_xml_eq(
            str::from_utf8(&b).unwrap(),
            r#"<w:pPr><w:contextualSpacing w:val="false" /><w:rPr /></w:pPr>"#,
        );
    }

    #[test]
    fn test_alignment() {
        let c = ParagraphProperty::new();
        let b = c.align(AlignmentType::Right).build();
        assert_xml_eq(
            str::from_utf8(&b).unwrap(),
            r#"<w:pPr><w:jc w:val="right" /><w:rPr /></w:pPr>"#
        );
    }

    #[test]
    fn test_indent() {
        let c = ParagraphProperty::new();
        let b = c.indent(Some(20), None, None, None).build();
        assert_xml_eq(
            str::from_utf8(&b).unwrap(),
            r#"<w:pPr><w:ind w:left="20" w:right="0" /><w:rPr /></w:pPr>"#
        );
    }

    #[test]
    fn test_children_in_schema_order() {
        let c = ParagraphProperty::new()
            .run_property(RunProperty::new().bold())
            .align(AlignmentType::Center)
            .indent(Some(20), None, None, None)
            .numbering(NumberingId::new(2), IndentLevel::new(1))
            .keep_next(true)
            .style("Heading1");
        let b = c.build();
        assert_eq!(
            str::from_utf8(&b).unwrap(),
            r#"<w:pPr><w:pStyle w:val="Heading1" /><w:keepNext /><w:numPr><w:ilvl w:val="1" /><w:numId w:val="2" /></w:numPr><w:ind w:left="20" w:right="0" /><w:jc w:val="center" /><w:rPr><w:b /><w:bCs /></w:rPr></w:pPr>"#
        );
    }

    #[test]
    fn test_keep_next() {
        let c = ParagraphProperty::new();
        let b = c.keep_next(true).build();
        assert_xml_eq(
            str::from_utf8(&b).unwrap(),
            r#"<w:pPr><w:keepNext /><w:rPr /></w:pPr>"#
        );
    }

    #[test]
    fn test_outline_lvl() {
        let props = ParagraphProperty::new();
        let bytes = props.outline_lvl(1).build();
        assert_xml_eq(
            str::from_utf8(&bytes).unwrap(),
            r#"<w:pPr><w:outlineLvl w:val="1" /><w:rPr /></w:pPr>"#
        )
    }

    #[test]
    fn test_indent_json() {
        let c = ParagraphProperty::new();
        let b = c.indent(Some(20), Some(SpecialIndentType::FirstLine(10)), None, None);
        assert_eq!(
            serde_json::to_string(&b).unwrap(),
            r#"{"runProperty":{},"indent":{"start":20,"startChars":null,"end":null,"endChars":null,"specialIndent":{"type":"firstLine","val":10},"hangingChars":null,"firstLineChars":null},"tabs":[]}"#
        );
    }

    #[test]
    fn test_line_spacing() {
        let props = ParagraphProperty::new();
        let spacing = LineSpacing::new()
            .line_rule(LineSpacingType::AtLeast)
            .line(100);
        let bytes = props.line_spacing(spacing).build();
        assert_xml_eq(
            str::from_utf8(&bytes).unwrap(),
            r#"<w:pPr><w:spacing w:line="100" w:lineRule="atLeast" /><w:rPr /></w:pPr>"#
        )
    }

    #[test]
    fn test_shading() {
        let props = ParagraphProperty::new().shading(Shading::new().fill("F0F0F0"));
        let bytes = props.build();
        assert_xml_eq(
            str::from_utf8(&bytes).unwrap(),
            r#"<w:pPr><w:shd w:val="clear" w:color="auto" w:fill="F0F0F0" /><w:rPr /></w:pPr>"#
        );
    }

    #[test]
    fn test_section_property() {
        let props = ParagraphProperty::new().section_property(SectionProperty {
            section_type: Some(SectionType::NextPage),
            ..Default::default()
        });
        let bytes = props.build();
        assert_xml_eq(
            str::from_utf8(&bytes).unwrap(),
            r#"<w:pPr><w:rPr /><w:sectPr><w:type w:val="nextPage" /><w:pgSz w:w="11906" w:h="16838" /><w:pgMar w:top="1985" w:right="1701" w:bottom="1701" w:left="1701" w:header="851" w:footer="992" w:gutter="0" /><w:cols w:space="425" w:num="1" /></w:sectPr></w:pPr>"#
        )
    }
}
