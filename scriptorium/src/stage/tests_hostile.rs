//! Decks made to break the program: groups in groups, and other things that nest or grow. Each opens
//! on the 2 MiB stack the host gives it.

use super::*;
use crate::ground::bus::Bus;
use crate::ground::opc::Package;
use crate::small_stack;

/// The invented deck with this in its first slide's shape tree.
fn with(shapes: &str) -> Vec<u8> {
    let mut pkg = Package::open(&deck_bytes()).unwrap();
    let xml = format!("{DECL}<p:sld {NS} xmlns:mc=\"http://schemas.openxmlformats.org/markup-compatibility/2006\"><p:cSld><p:spTree>{HEAD}{shapes}</p:spTree></p:cSld></p:sld>");
    pkg.set_part_bytes("/ppt/slides/slide1.xml", xml.into_bytes()).unwrap();
    pkg.save()
}

fn shape(id: u32, inner: &str) -> String {
    format!(
        "<p:sp><p:nvSpPr><p:cNvPr id=\"{id}\" name=\"Deep\"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr>{}<a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></p:spPr>{inner}</p:sp>",
        xfrm(1270000, 1270000, 2540000, 1270000)
    )
}

fn text(t: &str) -> String {
    format!("<p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>{t}</a:t></a:r></a:p></p:txBody>")
}

fn groups(n: usize, inner: &str) -> String {
    let open = |i: usize| format!("<p:grpSp><p:nvGrpSpPr><p:cNvPr id=\"{}\" name=\"G\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr>{}</p:grpSpPr>", 100 + i, xfrm(0, 0, 9144000, 6858000));
    format!("{}{inner}{}", (0..n).map(open).collect::<String>(), "</p:grpSp>".repeat(n))
}

#[test]
fn groups_in_groups() {
    small_stack(|| {
        // Deep groups draw, and their shapes are found, edited and put back.
        for n in [50, 500] {
            let bytes = with(&groups(n, &shape(50, &text("deep"))));
            let doc = open(&bytes);
            assert_eq!(doc.save(), bytes);
            assert!(!doc.describe().to_string().is_empty());
            let at = Json::obj().with("slide", 0).with("shape", 50);
            let caret = Json::obj().with("anchor", at.clone().with("para", 0).with("char", 4));
            let mut bus = Bus::new(doc);
            let mut run = |name: &str, args: Json| bus.do_user(Command::new(name, args)).unwrap_or_else(|e| panic!("{name}: {e}"));
            run("stage.insert_text", Json::obj().with("sel", caret).with("text", "er"));
            let whole = Json::obj().with("slide", 0).with("shape", 100).with("shapes", Json::Arr(vec![Json::from(100)]));
            let whole = Json::obj().with("anchor", whole.clone()).with("focus", whole);
            run("stage.duplicate", Json::obj().with("sel", whole.clone()));
            run("stage.ungroup", Json::obj().with("sel", whole));
            for _ in 0..3 {
                bus.undo().unwrap();
            }
            StageDoc::open_with_fonts(&bus.doc().save(), FontCache::empty()).unwrap();
        }
        // A slide that nests past what a part may is a slide we cannot read; the deck still opens and
        // is saved as it came.
        for n in [600, 5_000, 50_000] {
            let bytes = with(&groups(n, &shape(50, &text("deep"))));
            let doc = open(&bytes);
            assert_eq!(doc.page_count(), 2);
            assert_eq!(doc.save(), bytes);
        }
    });
}

#[test]
fn other_things_that_nest() {
    small_stack(|| {
        let nest = |open: &str, inner: &str, close: &str, n: usize| format!("{}{inner}{}", open.repeat(n), close.repeat(n));
        for n in [100, 230, 50_000] {
            let alt = nest("<mc:AlternateContent><mc:Fallback>", &shape(50, ""), "</mc:Fallback></mc:AlternateContent>", n);
            let run = shape(50, &nest("<p:txBody><a:p><a:r>", "", "</a:r></a:p></p:txBody>", n / 2));
            let fill = shape(50, "").replace("<a:avLst/>", &nest("<a:solidFill>", "", "</a:solidFill>", n));
            for x in [alt, run, fill] {
                let bytes = with(&x);
                assert_eq!(open(&bytes).save(), bytes);
            }
        }
    });
}

#[test]
fn numbers_no_deck_has() {
    small_stack(|| {
        let auto = format!("<p:txBody><a:bodyPr/><a:lstStyle/>{}</p:txBody>", "<a:p><a:pPr><a:buAutoNum type=\"alphaUcPeriod\" startAt=\"4294967295\"/></a:pPr><a:r><a:t>x</a:t></a:r></a:p>".repeat(50));
        open(&with(&shape(50, &auto)));
        let cell = "<a:tc gridSpan=\"4000000000\" rowSpan=\"4000000000\"><a:txBody><a:bodyPr/><a:p/></a:txBody></a:tc>";
        let table = format!(
            "<p:graphicFrame><p:nvGraphicFramePr><p:cNvPr id=\"6\" name=\"T\"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"1\" cy=\"1\"/></p:xfrm>\
             <a:graphic><a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/table\"><a:tbl><a:tblGrid><a:gridCol w=\"9223372036854775807\"/></a:tblGrid><a:tr h=\"9223372036854775807\">{cell}{cell}</a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"
        );
        open(&with(&table));
        let size = "<p:txBody><a:bodyPr lIns=\"99999999999\"/><a:p><a:r><a:rPr sz=\"2147483647\"/><a:t>big words here</a:t></a:r></a:p></p:txBody>";
        open(&with(&shape(50, size)));
    });
}
