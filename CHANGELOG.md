# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## @0.4.23 (Unreleased)

- Read underline, highlight, vertical alignment and font size by `w:val` in run
  properties. Skip missing values and keep the underline style when its color
  comes first (#972).

### docx-wasm 0.4.23-rc2 (24. Dec, 2026)

- Read and write East Asian typography settings. Use `kinsoku`, `wordWrap`,
  `overflowPunct`, `topLinePunct`, `autoSpaceDE`, and `autoSpaceDN` on
  `Paragraph`, `ParagraphProperty`, and `Style`, or set them in document defaults.
- Read and write contextual spacing between paragraphs of the same style.
- Preserve explicit off values for paragraph pagination options and honor
  legal numbering flags (`w:isLgl`).
- Read footnote references in runs and retain picture rotation.
- Preserve the `w:cantSplit` setting that keeps a table row on one page.
- Preserve default table styles and table layout. Write the table style before
  other properties so Word honors settings such as table indentation.
- Avoid duplicate IDs when a document already defines a default numbering
  or style ID.
- Reject DOCX archives whose ASCII ZIP entry names conflict with their
  resolved filenames.
- Reduce copying when reading XML parts and passing XML writer state.
- Preserve run character scaling (`w:w`) when reading, using the existing
  `RunProperty::stretch` field and builder.
- Support character-unit indents (`w:leftChars` / `w:rightChars` /
  `w:hangingChars` / `w:firstLineChars`, in hundredths of a character) for
  both reading and writing. `Indent` gains `end_chars` and `start_chars` /
  `end_chars` / `hanging_chars` / `first_line_chars` builders, which are also
  available on `Paragraph`, `ParagraphProperty`, `Style`, and `Level`. The
  absolute `w:left` / `w:right` / `w:hanging` / `w:firstLine` values are still
  written as a fallback, and output is unchanged when no chars are set.
- Read `w:rightChars` / `w:endChars`, exposed as `endChars` in the indent JSON,
  and keep `hangingChars` / `firstLineChars` when reading numbering levels.
- docx-wasm: add `indentChars({ startChars, endChars, hangingChars,
  firstLineChars })` to `Paragraph`, `Style`, and `Level`.
- Support non-breaking and soft hyphens (`w:noBreakHyphen` / `w:softHyphen`)
  for both reading and writing. They were previously dropped on read, so
  "long‑term" was read as "longterm". `Run` gains `add_no_break_hyphen` /
  `add_soft_hyphen`, and `Paragraph::raw_text` returns them as U+2011 /
  U+00AD.
- docx-wasm: add `addNoBreakHyphen()` / `addSoftHyphen()` to `Run`.
- Read table widths written as a universal measure (`w:w="2.54cm"`, `mm`, `in`,
  `pt`, `pc`, `pi`), as Strict documents do, by converting them to twips. A width
  that cannot be read, such as `w:w=""` or `w:w="auto"`, is now ignored instead of
  panicking. This covers `w:tblW`, `w:tblInd`, `w:gridCol`, `w:tcW`, cell margins,
  `w:wBefore` and `w:wAfter`.
- Read the width of a table element that declares its own namespace. `<w:tblW
  xmlns:w="…" w:w="5000"/>` took the namespace for the width and panicked.

## @0.4.22 (21. Jul, 2026)

- Improve DOCX reading and writing performance by reducing XML allocations,
  avoiding repeated ZIP lookups, and deduplicating embedded images without
  cloning their full buffers. Existing tables of contents are no longer deeply
  cloned during package preparation, and automatic TOC expansion reuses the
  document tree allocation without allocating style IDs per paragraph.
- Add `Docx::pack` to stream XML package parts directly into a DOCX archive.
  This avoids retaining every rendered XML part in memory and is faster than
  calling `Docx::build` followed by `XMLDocx::pack`.
- Use the streaming package path in `docx-wasm`, optimize release WASM with one
  codegen unit and an explicit `wasm-opt -O`, and avoid rebuilding the same
  WASM package repeatedly in CI.
- Add `ReadDocxOptions::with_image_previews(false)` for callers that want to
  preserve original image data without generating decoded previews.
- Fix paragraph ID normalization when generated IDs collide, and ensure
  automatically generated table-of-contents content is normalized before
  dependency collection.
- Fix images inside footer structured data tags using header relationship IDs.
- Deduplicate identical media across the document, header, and footer parts
  while preserving each part's image relationships. Images and footnotes in
  nested sections, structured data tags, tables, and tracked content are now
  collected through one shared document-tree traversal.
- Support paragraph borders in the reader.

## @0.4.21 (20. Jul, 2026)

- Support theme colors on `<w:color>`: new `ThemeColor` enum and
  `theme_color` / `theme_shade` / `theme_tint` builders on `Color`,
  `RunProperty`, `Run`, and `Style`. Emits `w:themeColor` / `w:themeShade`
  / `w:themeTint` (with the `w:val` hex kept as a fallback) and reads them
  back, so generated documents adapt when the Word theme changes.
- Convert embedded EMF images to SVG in docx-wasm via the
  [`emf-core`](https://github.com/mythrnr/emf-rs) crate. EMF entries are
  surfaced through the existing `Docx.images` field; the original bytes
  are preserved and docx-wasm fills the preview slot with SVG instead of
  PNG. The published `docx-rs` crate does not depend on the unpublished
  EMF conversion crates.
- Added `Style::shading` and `Paragraph::set_borders` delegating builders (fork).

## @0.4.20 (2. Apr, 2026)

- Support `fitText`
- Support `qFormat` / `uiPriority` / `semiHidden` / `unhideWhenUsed`
- Support `off`

## @0.4.19 (8. Feb, 2026)

- Make compatible with the rust edition 2021 (#838)
- Support `Section`.
- fix: emit paragraph sectPr and update snapshots (#862)
- Include LICENSE file for final crate (#863)

## @0.4.18 (29. Jul, 2025)

- Support `TC`
- Support `dstrike`
- Update Add after for default toc styles #806
- Update `Level` styles.
- Support `titlePg`
- Support  AbstractNumbering <w:multiLevelType w:val="multilevel"/> 
- Support `caps` in wasm.

## @0.4.17 (26. Apr, 2024)

- Floating images cause docx generation to fail with error `should end: LastElementNameNotAvailable`

## @0.4.16 (24. Apr, 2024)

- Fixed a `framePr`

## @0.4.14 (12. Apr, 2024)

- Remove `dbg!`
- Support `caps`

## @0.4.13 (29. Mar, 2024)

- Support `tblppr`
- Support `tcMar`
- Support `textAlignment`
- Support `adjustRightInd`
- Support `framePr`
- Support `pageNumType`

## @0.4.11 (1. Mar, 2024)

- Fixed a `title_pg` condition when read.
- Parse `even_and_odd_headers`.

## @0.4.9 (1. Mar, 2024)

- Fixed a js header/footer types.

## @0.4.8 (19. Feb, 2024)

- Fixed a bug, image in header/footer is not stored in media when read.
- Fixed a bug, image in header/footer is broken.

## docx-wasm@0.0.278-rc27 (17. Jan, 2024)

- Support part of `pPrDefault`.

## docx-wasm@0.0.278-rc26 (1. Dec, 2023)

- read sectPr.type as `section_type`.

## docx-wasm@0.0.278-rc23 (21. Aug, 2023)

- escape author in del/ins.

## docx-wasm@0.0.278-rc19 (9. Aug, 20)

- use i32 for line instead of u32.

## docx-wasm@0.0.278-rc18 (24. Jul, 2023)

- read caps.

## docx-wasm@0.0.278-rc16 (14. Jul, 2023)

- Improve read numbering types.

## docx-wasm@0.0.278-rc15 (23. Jun, 2023)

- Make docGrid Optional in sectionProperty

## docx-wasm@0.0.278-rc14 (23. Jun, 2023)

- Support character spacing in run property

## docx-wasm@0.0.278-rc10 (23. Jun, 2023)

- Support character space control function

## docx-rs@0.4.7 (23. Jun, 2023)

- Support character space control
- Fix widow_control behavior
- Support indent right for js
- [Breaking] make docGrid optional
- Support `<sym />`
- Fixed a bug, style.link is not output.
- Fixed a bug, escape style name.
- Support `link` in style.
- fix after contents in toc.
- Support outline_level in Paragraph and style.
- Support before/after contents in ToC.
- Support Toc from instrText.
- fix #584 Remove `%` from width.
- fixed a bug, `adjustLineHeightInTable` is not affected in js interface.
- fix lineRule ts type

## docx-wasm@0.0.278-rc8 (23. Jun, 2023)

- Support character space control
- Fix widow_control behavior

## docx-wasm@0.0.278-rc7 (19. Jun, 2023)

- Support indent right for js

## docx-wasm@0.0.278-rc6 (19. Jun, 2023)

- [Breaking] make docGrid optional

## docx-wasm@0.0.278-rc3 (19. May, 2023)

- Support `<sym />`

## docx-wasm@0.0.278-rc1 (11. Apr, 2023)

- Fixed a bug, style.link is not output.

## docx-wasm@0.0.278-rc0 (27. Mar, 2023)

- Fixed a bug, escape style name.

## docx-wasm@0.0.277-rc1 (20. Dec, 2022)

- Support `link` in style.

## docx-wasm@0.0.277-rc0 (15. Dec, 2022)

- fix after contents in toc.

## docx-wasm@0.0.276 (13. Dec, 2022)

- Support outline_level in Paragraph and style.

## docx-wasm@0.0.276-rc39 (13. Dec, 2022)

- Support before/after contents in ToC.
- Support Toc from instrText.

## docx-wasm@0.0.276-rc38 (7. Dec, 2022)

- fix #584 Remove `%` from width.

## docx-wasm@0.0.276-rc37 (28. Nov, 2022)

- fixed a bug, `adjustLineHeightInTable` is not affected in js interface.

## docx-wasm@0.0.276-rc36 (16. Nov, 2022)

- fix lineRule ts type

## docx-wasm@0.0.276-rc34, docx-rs@0.4.6 (4. Nov, 2022)

- Support Pic alignment
- fix #554 Special characters are being carried across using HTML entities vs unicode

## docx-wasm@0.0.276-rc32 (1. Nov, 2022)

- Fix TableProperty json types.

## docx-wasm@0.0.276-rc31 (1. Nov, 2022)

- Support `specVanish`.

## docx-wasm@0.0.276-rc30 (1. Nov, 2022)

- Use `None` if heightRule not found instead of `auto`

## docx-wasm@0.0.276-rc29 (31. Oct, 2022)

- escape hyperlink url(export)

## docx-wasm@0.0.276-rc27, rc28 (26. Oct, 2022)

- improve js/json types

## docx-wasm@0.0.276-rc26 (14. Oct, 2022)

- Support text direction (#545)
- read `<sdt>`

## docx-rs@0.4.5 (14. Oct, 2022)

- Support text direction (#545)

## docx-rs@0.4.4 (27. Sep, 2022)

- Support rotate in pic

## docx-wasm@0.0.276-rc25 (21. Sep, 2022)

- [BugFix] Fixed a bug, hyperlink is broken with special characters.

## docx-wasm@0.0.276-rc20 (9. Sep, 2022)

- Support `sectionProperty` in pPr.

## docx-rs@0.4.3 (8. Sep, 2022)

- Support table style #531

## docx-wasm@0.0.276-rc12 (26. Aug, 2022)

- [BugFix] Fixed a bug, hRule is not read in reader.

## docx-wasm@0.0.276-rc11 (25. Aug, 2022)

- [Breaking] change table row `hightRule` to `auto` in reader.

## docx-wasm@0.0.276-rc10 (25. Aug, 2022)

- Support `adjustLineHeightInTable` in document setting

## docx-rs@0.4.2 (25. Aug, 2022)

- [Breaking] Hyperlink interface.
- Support hyperlink reader.
- [Breaking] Remove default `TableCellMargin`. Please specify if needed.
- Support table cell margins reader.
- Support nested table reader.
- Add png image converter
- Add `imageData` in `Shape` reader.
- [BUGFIX] Fixed a bug, it is not able to read jpeg from js.
- [BUGFIX] Fixed a bug, it is not able to write images.
- [Breaking] Add `id` and `path` to `images` output.
- [BUGFIX] Use default `numPr` if numId not found to avoid panic.
- [Breaking] Use `self.based_on` and `self.next` in `style` instead of `Normal`.
- [Breaking] Use `i32` for `PageMargin` props instead of unsigned.
- support `columns` in document.

## docx-wasm@0.0.275 (8. Aug, 2022)

- re enable Hyperlink interface.

## docx-wasm@0.0.273 (6. Jul, 2022)

- [Breaking] Hyperlink interface.
- Support hyperlink reader.

## docx-wasm@0.0.271, @0.0.272 (15. Jun, 2022)

- [Breaking] Remove default `TableCellMargin`. Please specify if needed.
- Support table cell margins reader.

## docx-wasm@0.0.269, @0.0.270 (14. Jun, 2022)

- Support nested table reader.

## docx-wasm@0.0.268 (13. Jun, 2022)

- Add png image converter

## docx-wasm@0.0.264 (7. Jun, 2022)

- Add `imageData` in `Shape` reader.

## docx-wasm@0.0.262 (27. May, 2022)

- [BUGFIX] Fixed a bug, it is not able to read jpeg from js.

## docx-wasm@0.0.261 (25. May, 2022)

- [BUGFIX] Fixed a bug, it is not able to write images.

## docx-wasm@0.0.260 (23. May, 2022)

- [Breaking] Add `id` and `path` to `images` output.

## docx-wasm@0.0.259 (20. May, 2022)

- [BUGFIX] Use default `numPr` if numId not found to avoid panic.

## docx-wasm@0.0.258 (19. May, 2022)

- [Breaking] Use `self.based_on` and `self.next` in `style` instead of `Normal`.

## docx-wasm@0.0.257 (18. May, 2022)

- [Breaking] Use `i32` for `PageMargin` props instead of unsigned.

## docx-rs@0.4.0, docx-wasm@0.0.252 (29. March, 2022)

- [Breaking] Change image size unit `px` to `emu`.
- [Breaking] fix `drawing` json types.

## docx-wasm@0.0.249 (25. March, 2022)

- Change `widthType` case to camelCase in JS.

## docx-wasm@0.0.248 (24. March, 2022)

- Change `lineRule` case to camelCase in JS.

## docx-wasm@0.0.247 (16. March, 2022)

- Add js interface for `rStyle`.

## docx-wasm@0.0.246, docx-rs@0.3.4 (16. March, 2022)

- Support `rStyle`.

## docx-wasm@0.0.245, docx-rs@0.3.3 (15. March, 2022)

- Fixed a author of `del` in `ins`.

## docx-wasm@0.0.242 (4. February, 2022)

- Support `ins` in table row property

## docx-wasm@0.0.235 (25. January, 2022)

- Support `del` in table row property

## docx-wasm@0.0.232, 0.0.233, 0.0.234 (24. January, 2022)

- Fixed a level reader to read paragraphProperty and runProperty

## docx-wasm@0.0.231 (19. January, 2022)

- Fixed a pPr reader.

## docx-wasm@0.0.229 (19. January, 2022)

- Fixed a del/ins type in runProperty

## docx-wasm@0.0.228 (18. January, 2022)

- Fixed a bug, numPr reader panic when id is none.

## docx-wasm@0.0.226, 0.0.227 (17. January, 2022)

- Add `paragraphPropertyChange` api for JS.

## docx-wasm@0.0.222, 223, 224, 225 (14. January, 2022)

- Fixed a typo `window_control` -> `widow_control`
- Fixed a numPr reader.

## docx-wasm@0.0.219, 220, 221 (6. January, 2022)

- [Internal]Support runFonts reader.

## docx-wasm@0.0.218 (6. January, 2022)

- Support minimum ToC API for JS (see https://github.com/bokuweb/docx-rs/pull/394).

## docx-wasm@0.0.217 (21. December, 2021)

- Fix `strike` API for JS.

## docx-wasm@0.0.216 (21. December, 2021)

- Support `strike` for run.

## docx-rs@0.3.2 (9. December, 2021)

- Add `DataBinding` API. See docx-core/examples/data_binding.rs
- Add minimum `ToC` API. See docx-core/examples/dirty_toc.rs

## docx-wasm@0.0.215 (26. November, 2021)

- Add before/afterLines to LineSpacingJSON.

## docx-wasm@0.0.214 (26. November, 2021)

- Fixed a missed pkg.

## docx-rs@0.3.1/docx-wasm@0.0.212 (25. November, 2021)

- Fix #327. Disable header if empty. (https://github.com/bokuweb/docx-rs/pull/369)

## docx-rs@0.3.0/docx-wasm@0.0.211 (25. November, 2021)

- Improve lineSpacing interface (https://github.com/bokuweb/docx-rs/pull/367)
