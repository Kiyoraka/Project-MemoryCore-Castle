//! Documents made to break the program: tables in tables, wrappers in wrappers, fields that never
//! end, numbers no document has. Each opens on the 2 MiB stack the host gives it.

use super::tests::{p, Docx};
use super::*;
use crate::ground::bus::Bus;
use crate::small_stack;

fn try_open(d: &Docx) -> Result<ScrollDoc, String> {
    ScrollDoc::open_with_fonts(&d.bytes(), Arc::new(FontIndex::new()))
}

/// `n` tables, each in the only cell of the one around it, with `inner` in the last.
fn tables(n: usize, inner: &str) -> String {
    let open = "<w:tbl><w:tblPr/><w:tblGrid><w:gridCol w:w=\"5000\"/></w:tblGrid><w:tr><w:tc>";
    format!("{}{inner}{}", open.repeat(n), "<w:p/></w:tc></w:tr></w:tbl>".repeat(n))
}

fn sel(para: usize, o: usize) -> Json {
    let at = Json::obj().with("p", para).with("o", o);
    Json::obj().with("anchor", at.clone()).with("focus", at)
}

/// Opens it, and does what a member does: type, press Enter, format, find, take all of it back.
fn works(body: &str, para: usize) {
    let d = Docx::new(body);
    let bytes = d.bytes();
    let doc = try_open(&d).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(doc.save(), bytes, "an unedited document is saved as it came");
    assert_eq!(doc.paragraph_text(para), Some("deep"));
    assert!(!doc.describe().to_string().is_empty());
    let mut bus = Bus::new(doc);
    let mut run = |name: &str, args: Json| bus.do_user(Command::new(name, args)).unwrap_or_else(|e| panic!("{name}: {e}"));
    run("scroll.insert_text", Json::obj().with("sel", sel(para, 4)).with("text", "er"));
    run("scroll.enter", Json::obj().with("sel", sel(para, 2)));
    run("scroll.find", Json::obj().with("text", "eper"));
    run("scroll.align", Json::obj().with("sel", sel(para, 0)).with("value", "center"));
    assert_eq!(bus.doc().paragraph_text(para), Some("de"));
    assert_eq!(bus.doc().paragraph_text(para + 1), Some("eper"));
    try_open_bytes(&bus.doc().save());
    while bus.can_undo() {
        bus.undo().unwrap();
    }
    assert_eq!(bus.doc().paragraph_text(para), Some("deep"));
}

fn try_open_bytes(b: &[u8]) {
    ScrollDoc::open_with_fonts(b, Arc::new(FontIndex::new())).expect("the saved document opens");
}

#[test]
fn tables_as_deep_as_word_allows_work_and_deeper_ones_are_refused() {
    small_stack(|| {
        works(&tables(63, &p("deep")), 0);
        for n in [64, 100, 160, 1_360, 50_000] {
            let e = try_open(&Docx::new(&tables(n, &p("deep")))).unwrap_err();
            assert!(e.starts_with("This document's") && e.ends_with("nested too deeply to open."), "{n}: {e}");
        }
        assert_eq!(try_open(&Docx::new(&tables(64, ""))).unwrap_err(), "This document's tables are nested too deeply to open.");
        // In a header too.
        let sect = "<w:p/><w:sectPr><w:headerReference w:type=\"default\" r:id=\"rIdA\"/></w:sectPr>";
        assert!(try_open(&Docx::new(sect).header("rIdA", "header1.xml", &tables(63, &p("deep")))).is_ok());
        assert_eq!(try_open(&Docx::new(sect).header("rIdA", "header1.xml", &tables(64, ""))).unwrap_err(), "This document's tables are nested too deeply to open.");
        // One more table in the deepest cell is taken back, and the document goes on.
        let mut bus = Bus::new(try_open(&Docx::new(&tables(63, &p("deep")))).unwrap());
        let before = bus.doc().save();
        assert!(bus.do_user(Command::new("scroll.insert_table", Json::obj().with("sel", sel(0, 0)).with("rows", 1).with("cols", 1))).is_err());
        assert_eq!(bus.doc().paragraph_text(0), Some("deep"));
        let (a, b) = (bus.doc().save(), before);
        try_open_bytes(&a);
        try_open_bytes(&b);
    });
}

#[test]
fn wrappers_in_wrappers_work_or_are_refused() {
    small_stack(|| {
        let block = [("<w:sdt><w:sdtContent>", "</w:sdtContent></w:sdt>"), ("<w:customXml>", "</w:customXml>"), ("<w:ins>", "</w:ins>")];
        for (open, close) in block {
            let nest = |n: usize| format!("{}{}{}", open.repeat(n), p("deep"), close.repeat(n));
            works(&nest(100), 0);
            // Together with as many tables as there may be.
            works(&nest(40).replace(&p("deep"), &tables(63, &p("deep"))), 0);
            for n in [101, 200, 2_000, 50_000] {
                assert_eq!(try_open(&Docx::new(&nest(n))).unwrap_err(), "This document's content is nested too deeply to open.", "{open} {n}");
            }
        }
        let inline = [
            ("<w:sdt><w:sdtContent>", "</w:sdtContent></w:sdt>"),
            ("<w:ins>", "</w:ins>"),
            ("<w:smartTag>", "</w:smartTag>"),
            ("<w:hyperlink w:anchor=\"x\">", "</w:hyperlink>"),
            ("<w:fldSimple w:instr=\"REF x\">", "</w:fldSimple>"),
        ];
        for (open, close) in inline {
            let nest = |n: usize| format!("<w:p>{}<w:r><w:t>deep</w:t></w:r>{}</w:p>", open.repeat(n), close.repeat(n));
            works(&nest(100), 0);
            works(&tables(63, &nest(100)), 0);
            for n in [101, 200, 2_000, 50_000] {
                assert_eq!(try_open(&Docx::new(&nest(n))).unwrap_err(), "This document's content is nested too deeply to open.", "{open} {n}");
            }
        }
        // Around cells.
        let cells = |n: usize| format!("<w:tbl><w:tr>{}<w:tc>{}</w:tc>{}</w:tr></w:tbl>", "<w:customXml>".repeat(n), p("deep"), "</w:customXml>".repeat(n));
        works(&cells(100), 0);
        assert!(try_open(&Docx::new(&cells(101))).is_err());
        // Where we only read through: formulas, drawings, things we do not know.
        for (open, close) in [("<w:oMath>", "</w:oMath>"), ("<w:r><w:drawing><wp:inline>", "</wp:inline></w:drawing></w:r>"), ("<w:r><w:pict>", "</w:pict></w:r>")] {
            let nest = |n: usize| format!("<w:p><w:r><w:t>deep</w:t></w:r>{}{}</w:p>", open.repeat(n), close.repeat(n));
            for n in [80, 160] {
                assert!(try_open(&Docx::new(&nest(n))).is_ok(), "{open} {n}");
            }
            assert!(try_open(&Docx::new(&nest(50_000))).is_err());
        }
    });
}

#[test]
fn fields_that_never_end_are_refused_before_they_fill_the_memory() {
    small_stack(|| {
        let begin = "<w:r><w:fldChar w:fldCharType=\"begin\"/></w:r><w:r><w:instrText>REF x</w:instrText></w:r>";
        let open = |fields: usize, paras: usize| try_open(&Docx::new(&format!("<w:p>{}</w:p>{}", begin.repeat(fields), "<w:p/>".repeat(paras))));
        assert!(open(20, 200).is_ok());
        assert!(open(1_000, 100).is_ok());
        assert_eq!(open(20_000, 20_000).unwrap_err(), "This document's fields are nested too deeply to open.");
    });
}

#[test]
fn numbers_no_document_has() {
    small_stack(|| {
        for v in ["4000000000", "99999999999999999999", "1E300", "-5", "NaN"] {
            let cell = format!("<w:tc><w:tcPr><w:gridSpan w:val=\"{v}\"/></w:tcPr>{}</w:tc>", p("deep"));
            let body = format!(
                "<w:tbl><w:tblGrid><w:gridCol w:w=\"{v}\"/></w:tblGrid><w:tr><w:trPr><w:gridBefore w:val=\"{v}\"/><w:trHeight w:val=\"{v}\"/></w:trPr>{cell}{cell}</w:tr></w:tbl>\
                 <w:p><w:pPr><w:spacing w:before=\"{v}\" w:after=\"{v}\" w:line=\"{v}\"/><w:ind w:left=\"{v}\" w:right=\"{v}\"/></w:pPr><w:r><w:rPr><w:sz w:val=\"{v}\"/></w:rPr><w:t>big</w:t></w:r></w:p>"
            );
            let doc = try_open(&Docx::new(&body)).unwrap();
            assert_eq!(doc.paragraph_text(0), Some("deep"), "{v}");
            let mut bus = Bus::new(doc);
            for (name, args) in [("scroll.table_insert", Json::obj().with("sel", sel(0, 0)).with("what", "col_right")), ("scroll.insert_text", Json::obj().with("sel", sel(1, 0)).with("text", "x"))] {
                let _ = bus.do_user(Command::new(name, args));
            }
            // A page smaller than its margins, and a wide row of cells.
            let page = format!("{}<w:sectPr><w:pgSz w:w=\"{v}\" w:h=\"{v}\"/><w:pgMar w:top=\"{v}\" w:bottom=\"{v}\" w:left=\"{v}\" w:right=\"{v}\" w:header=\"{v}\" w:footer=\"{v}\"/></w:sectPr>", p("deep"));
            assert!(try_open(&Docx::new(&page)).is_ok(), "{v}");
        }
        let wide = "<w:tc><w:tcPr><w:gridSpan w:val=\"4000000000\"/></w:tcPr><w:p/></w:tc>".repeat(3_000);
        assert!(try_open(&Docx::new(&format!("<w:tbl><w:tr>{wide}</w:tr></w:tbl>"))).is_ok());
    });
}
