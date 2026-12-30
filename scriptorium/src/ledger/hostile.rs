//! Workbooks made to break the program as they open: what a file repeats, nests or counts. (The
//! formulas made for that are in `calc/hostile.rs`.) Each opens on the 2 MiB stack the host gives it.

use super::tests::{book, sheet_xml};
use super::*;
use crate::ground::bus::Bus;
use crate::small_stack;

const S: &str = "xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"";

fn try_open(sheet: &str, sst: Option<&str>) -> Result<LedgerDoc, String> {
    let bytes = book(&[("Sheet1", &sheet_xml(&format!("<sheetData>{sheet}</sheetData>")), "")], sst, None, "", "");
    let doc = LedgerDoc::open_with_fonts(&bytes, FontCache::empty())?;
    assert_eq!(doc.save(), bytes);
    Ok(doc)
}

#[test]
fn a_formula_too_deep_to_read_is_kept_shown_and_saved() {
    small_stack(|| {
        let deep = format!("{}1{}", "(".repeat(4_000), ")".repeat(4_000));
        let long = format!("1{}", "+1".repeat(4_000));
        let rows = format!("<row r=\"1\"><c r=\"A1\"><f>{deep}</f><v>7</v></c><c r=\"B1\"><f>{long}</f><v>0</v></c><c r=\"C1\"><v>1</v></c></row>");
        let mut bus = Bus::new(try_open(&rows, None).unwrap());
        let mut run = |name: &str, args: Json| bus.do_user(Command::new(name, args)).unwrap_or_else(|e| panic!("{name}: {e}"));
        // The first edit works everything out; the one we cannot read keeps the value it came with.
        let one = |v: &str| Json::Arr(vec![Json::Arr(vec![Json::from(v)])]);
        run("ledger.set_cells", Json::obj().with("cell", "C1").with("values", one("2")));
        run("ledger.set_cells", Json::obj().with("cell", "D1").with("values", one(&format!("={deep}"))));
        run("ledger.insert", Json::obj().with("sheet", 0).with("range", "1:1").with("what", "rows"));
        let doc = LedgerDoc::open_with_fonts(&bus.doc().save(), FontCache::empty()).unwrap();
        let cell = |c: u32| doc.sheets()[0].cell(1, c).unwrap().clone();
        assert_eq!((cell(0).formula.as_deref(), cell(0).value), (Some(deep.as_str()), CellValue::Number(7.0)));
        assert_eq!((cell(1).formula.as_deref(), cell(1).value), (Some(long.as_str()), CellValue::Number(4_001.0)));
        assert_eq!((cell(3).formula.as_deref(), cell(3).value), (Some(deep.as_str()), CellValue::Error("#NAME?".into())));
    });
}

#[test]
fn text_a_file_repeats_is_refused_before_it_fills_the_memory() {
    small_stack(|| {
        let rows = |n: usize, cell: &str| (0..n).map(|_| format!("<row>{}</row>", cell.repeat(100))).collect::<String>();
        // One long string shown by many cells.
        let sst = format!("<sst {S}><si><t>{}</t></si></sst>", "x".repeat(32_767));
        assert!(try_open(&rows(300, "<c t=\"s\"><v>0</v></c>"), Some(&sst.replace(&"x".repeat(32_000), ""))).is_ok());
        let e = try_open(&rows(300, "<c t=\"s\"><v>0</v></c>"), Some(&sst)).unwrap_err();
        assert_eq!(e, "This workbook repeats more text than can be opened.");
        // One long formula shared by many cells.
        let master = |n: usize| format!("<row r=\"1\"><c r=\"A1\"><f t=\"shared\" si=\"0\" ref=\"A1:CV400\">{}</f></c></row>", vec!["B1"; n].join("+"));
        let child = "<c><f t=\"shared\" si=\"0\"/></c>";
        assert!(try_open(&(master(5) + &rows(300, child).replacen("<row>", "<row r=\"2\">", 1)), None).is_ok());
        let e = try_open(&(master(10_000) + &rows(300, child).replacen("<row>", "<row r=\"2\">", 1)), None).unwrap_err();
        assert_eq!(e, "This workbook repeats more text than can be opened.");
    });
}

#[test]
fn numbers_no_workbook_has() {
    small_stack(|| {
        for v in ["4000000000", "99999999999999999999", "1E300", "-5", "NaN", "1E-9"] {
            let rows = format!("<row r=\"{v}\" ht=\"{v}\" customHeight=\"1\"><c r=\"XFD1048577\"><v>{v}</v></c><c t=\"s\"><v>{v}</v></c></row><row r=\"3\" ht=\"{v}\"><c r=\"B3\" s=\"{v}\"><v>1</v></c></row>");
            let doc = try_open(&rows, None).unwrap();
            assert!(!doc.describe().to_string().is_empty());
        }
        // Rows as thin as nothing, every one of them painted.
        let bytes = book(&[("Sheet1", &sheet_xml("<sheetFormatPr defaultRowHeight=\"0.000001\"/><sheetData/>"), "")], None, None, "", "");
        let doc = LedgerDoc::open_with_fonts(&bytes, FontCache::empty()).unwrap();
        assert!(doc.display(0).items.len() < 100_000);
        assert!(doc.sheets()[0].row_height(5) >= 0.75);
    });
}
