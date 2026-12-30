//! Formulas made to break the program: nested, long, chained and enormous ones. Each runs on a
//! thread with the 2 MiB stack the host opens documents on, where going too deep ends the process.

use super::super::cellref::{cell_name, MAX_ROWS};
use super::super::model::{Cell, CellValue, DefinedName, Sheet};
use super::*;
use crate::small_stack;

fn put(s: &mut Sheet, row: u32, col: u32, formula: Option<&str>, value: CellValue) {
    s.rows.entry(row).or_default().cells.insert(col, Cell { value, formula: formula.map(str::to_string), style: 0 });
}

fn name(n: &str, v: &str) -> DefinedName {
    DefinedName { name: n.into(), value: v.into(), local_sheet: None, hidden: false }
}

/// 1..=10 in A1:A10 of the first sheet, 1..=5 in A1:A5 of the second.
fn book() -> Vec<Sheet> {
    let mut one = Sheet::new("Sheet1");
    let mut two = Sheet::new("Two");
    for r in 0..10 {
        put(&mut one, r, 0, None, num(r as f64 + 1.0));
        if r < 5 {
            put(&mut two, r, 0, None, num(r as f64 + 1.0));
        }
    }
    vec![one, two]
}

/// What `formula` gives in D1 of [`book`], through every road a formula takes.
fn with(formula: &str, names: &[DefinedName]) -> CellValue {
    let mut sheets = book();
    put(&mut sheets[0], 0, 3, Some(formula), CellValue::Empty);
    let opts = Options { names, date1904: false };
    recalc_all(&mut sheets, &opts);
    let c = sheets[0].cell(0, 3).unwrap().clone();
    assert_eq!(c.formula.as_deref(), Some(formula), "the text stays as written");
    recalc_from_with(&mut sheets, &[(0, 0, 0)], &opts);
    assert_eq!(sheets[0].cell(0, 3), Some(&c));
    assert_eq!(evaluate(&book(), &opts, 0, 0, 3, formula), c.value);
    precedents(&sheets, &opts, (0, 0, 3));
    is_volatile(formula);
    c.value
}

fn ev(formula: &str) -> CellValue {
    with(formula, &[])
}

fn num(n: f64) -> CellValue {
    CellValue::Number(n)
}

fn err(e: &str) -> CellValue {
    CellValue::Error(e.into())
}

/// `open` n times, `mid`, `close` n times.
fn nest(open: &str, mid: &str, close: &str, n: usize) -> String {
    format!("{}{mid}{}", open.repeat(n), close.repeat(n))
}

#[test]
fn nesting_past_the_limit_is_text_we_cannot_read() {
    small_stack(|| {
        for n in [300, 4_000, 200_000] {
            for (open, close) in [("(", ")"), ("-", ""), ("+", ""), ("-(", ")"), ("SUM(", ")"), ("IF(1,", ",2)"), ("IF(", ",1,2)"), ("NOSUCH(", ")"), ("LAMBDA(x,", ")(1)"), ("LET(x,1,", ")"), ("(1=1&1+1*1^", ")"), ("@(A1:", ")"), ("SUM({1,2},", ")")] {
                assert_eq!(ev(&nest(open, "1", close, n)), err("#NAME?"), "{open} {n} times");
            }
            // Never closed, or closed too often.
            assert!(parse_formula(&"(".repeat(n)).is_err());
            assert!(parse_formula(&"SUM(".repeat(n)).is_err());
            assert!(parse_formula(&format!("1{}", ")".repeat(n))).is_err());
        }
        // A cell that shows a stored value keeps it.
        let deep = nest("(", "1", ")", 4_000);
        let mut sheets = book();
        put(&mut sheets[0], 0, 3, Some(&deep), num(7.0));
        recalc(&mut sheets);
        assert_eq!(sheets[0].cell(0, 3), Some(&Cell { value: num(7.0), formula: Some(deep), style: 0 }));
    });
}

#[test]
fn what_the_spreadsheet_allows_still_works() {
    small_stack(|| {
        // 64 functions inside each other, each with operators, a sign and parentheses of its own.
        assert_eq!(ev(&nest("IF(1=1,1+2*(-(", "1", ")),0)", 64)), num((0..64).fold(1.0, |x, _| 1.0 - 2.0 * x)));
        assert_eq!(ev(&nest("SUM(", "A1:A10", ")", 200)), num(55.0));
        assert_eq!(ev(&nest("IFERROR(", "1/0", ",2)", 64)), num(2.0));
        assert_eq!(ev(&nest("(", "3", ")", 250)), num(3.0));
        // A LAMBDA that calls itself.
        let fact = [name("F", "LAMBDA(n,IF(n<=1,1,n*F(n-1)))"), name("DOWN", "LAMBDA(n,IF(n<=1,0,LET(m,n-1,1+DOWN(m))))")];
        assert_eq!(with("F(20)", &fact), num(2432902008176640000.0));
        assert_eq!(with("DOWN(90)", &fact), num(89.0));
        assert_eq!(with("DOWN(9000)", &fact), err("#NUM!"));
    });
}

#[test]
fn every_function_inside_itself_ends_cleanly() {
    small_stack(|| {
        for f in FUNCTIONS {
            for args in 1..=3 {
                for at in 0..args {
                    let open = format!("{f}({}", "1,".repeat(at));
                    let close = format!("{})", ",1".repeat(args - at - 1));
                    ev(&nest(&open, "2", &close, 250));
                    // The same through a LAMBDA that never stops.
                    with("R(1)", &[name("R", &format!("LAMBDA(n,{open}R(n){close})"))]);
                }
            }
        }
    });
}

#[test]
fn a_long_row_of_operators_is_worked_out() {
    small_stack(|| {
        for n in [4_000, 100_000] {
            assert_eq!(ev(&format!("1{}", "+1".repeat(n))), num(n as f64 + 1.0));
            assert_eq!(ev(&format!("0-1{}", "-1".repeat(n))), num(-(n as f64) - 1.0));
            assert_eq!(ev(&format!("SUM(1{})*2", "*1+1".repeat(n))), num(2.0 * (n as f64 + 1.0)));
            assert_eq!(ev(&format!("0{}", "%".repeat(n))), num(0.0));
            assert_eq!(ev(&format!("SUM(A1{})", ":A2".repeat(n))), num(3.0));
            assert_eq!(ev(&format!("SUM(A1:A3{})", " A2:A9".repeat(n))), num(5.0));
            assert_eq!(ev(&format!("1{}", "=1".repeat(n))), CellValue::Bool(false));
            assert_eq!(ev(&format!("LAMBDA(x,x){}", "(1)".repeat(n))), err("#VALUE!"));
        }
        assert_eq!(ev(&format!("LEN(\"\"{})", "&\"a\"".repeat(8_000))), num(8_000.0));
        // One step is a node of its own, more are one row; both copy and compare.
        for t in ["1+2", "1+2-3%", "F(1)(2)(3)", "A1:B2:C3 A1:C9"] {
            let e = parse_formula(t).unwrap();
            assert_eq!(e.clone(), e);
        }
        assert_eq!(ev("0.3-0.2-0.1"), num(0.0));
        assert_eq!(ev("2^3^2-(1-2-3)*2%"), num(64.08));
        assert_eq!(ev("SUM(INDIRECT(\"A1:A2:A4\"))"), num(10.0));
    });
}

#[test]
fn a_hundred_thousand_cells_in_a_chain() {
    small_stack(|| {
        let n = 100_000u32;
        let last = |sheets: &[Sheet]| sheets[0].cell(n - 1, 0).unwrap().value.clone();
        // A2 = A1 + 1 ... seen in the formulas, in both directions.
        for down in [true, false] {
            let mut s = Sheet::new("Sheet1");
            let at = |i: u32| if down { i } else { n - 1 - i };
            put(&mut s, at(0), 0, None, num(1.0));
            for i in 1..n {
                put(&mut s, at(i), 0, Some(&format!("{}+1", cell_name(at(i - 1), 0))), CellValue::Empty);
            }
            let mut sheets = vec![s];
            assert_eq!(recalc(&mut sheets), n as usize - 1);
            assert_eq!(sheets[0].cell(at(n - 1), 0).unwrap().value, num(n as f64));
            put(&mut sheets[0], at(0), 0, None, num(2.0));
            assert_eq!(recalc_from(&mut sheets, &[(0, at(0), 0)]), n as usize - 1);
            assert!(cycles(&sheets, &Options::default()).is_empty());
            assert_eq!(dependents(&sheets, &Options::default(), (0, at(0), 0)).len(), n as usize - 1);
        }
        // Read on demand, each from the one below it: no order is known beforehand.
        for f in ["INDIRECT(\"A\"&ROW()+1)+1", "OFFSET(B1,ROW(),-1)+1", "SUM(1,INDIRECT(\"A\"&ROW()+1))"] {
            let n = 20_000u32;
            let mut s = Sheet::new("Sheet1");
            for r in 0..n {
                put(&mut s, r, 0, Some(f), CellValue::Empty);
            }
            put(&mut s, n, 0, None, num(1.0));
            let mut sheets = vec![s];
            recalc(&mut sheets);
            assert_eq!(sheets[0].cell(0, 0).unwrap().value, num(n as f64 + 1.0), "{f}");
        }
        // The same bitten into its own tail: a circle no one can see ends too.
        let mut s = Sheet::new("Sheet1");
        for r in 0..5_000u32 {
            put(&mut s, r, 0, Some("INDIRECT(\"A\"&MOD(ROW(),5000)+1)+1"), CellValue::Empty);
        }
        recalc(&mut [s]);
        // And one great circle in plain sight.
        let mut s = Sheet::new("Sheet1");
        for r in 0..n {
            put(&mut s, r, 0, Some(&format!("{}+1", cell_name((r + 1) % n, 0))), num(3.0));
        }
        let mut sheets = vec![s];
        assert_eq!(recalc_all(&mut sheets, &Options::default()).cycles.len(), 1);
        assert_eq!(last(&sheets), num(3.0));
    });
}

#[test]
fn names_that_double_at_every_level_end() {
    small_stack(|| {
        // The references of N0 are 2^60 when each use is followed; its value takes 2^60 steps.
        let mut names: Vec<DefinedName> = (0..60).map(|i| name(&format!("N_{i}"), &format!("N_{}+N_{}", i + 1, i + 1))).collect();
        names.push(name("N_60", "Sheet1!$A$1"));
        let mut sheets = book();
        put(&mut sheets[0], 0, 3, Some("N_45"), CellValue::Empty);
        recalc_all(&mut sheets, &Options { names: &names, date1904: false });
        assert_eq!(sheets[0].cell(0, 3).unwrap().value, num(32768.0));
        assert_eq!(precedents(&sheets, &Options { names: &names, date1904: false }, (0, 0, 3)).len(), 1);
        put(&mut sheets[0], 0, 3, Some("N_0"), CellValue::Empty);
        recalc_all(&mut sheets, &Options { names: &names, date1904: false });
        assert_eq!(sheets[0].cell(0, 3).unwrap().value, err("#NUM!"));
        // A name that is itself.
        assert_eq!(with("ME", &[name("ME", "ME+1")]), err("#NAME?"));
    });
}

#[test]
fn ranges_larger_than_memory_are_read_where_the_sheet_is_used() {
    small_stack(|| {
        for r in ["A1:XFC1048575", "A1:XFD1048576", "A1:XFD1048575", "A:XFC", "1:1048575"] {
            // The formula's own cell is inside: give it the second sheet's range.
            let r = format!("Two!{r}");
            assert_eq!(ev(&format!("SUMPRODUCT({r})")), num(15.0), "{r}");
            assert_eq!(ev(&format!("SUMPRODUCT({r},{r})")), num(55.0));
            assert_eq!(ev(&format!("SUM({r})")), num(15.0));
            assert_eq!(ev(&format!("SUM({r}*2)")), num(30.0));
            assert_eq!(ev(&format!("SUM(--({r}>2))")), num(3.0));
            assert_eq!(ev(&format!("ROUND(SUM(-{r}%),9)")), num(-0.15));
            assert_eq!(ev(&format!("COUNTIF({r},\">2\")")), num(3.0));
            assert_eq!(ev(&format!("SUMIF({r},\">2\")")), num(12.0));
            assert_eq!(ev(&format!("SUM(IF({r}>2,{r},0))")), num(12.0));
            assert_eq!(ev(&format!("VLOOKUP(4,{r},1,FALSE)")), num(4.0));
            assert_eq!(ev(&format!("SUM(TRANSPOSE({r}))")), num(15.0));
            assert_eq!(ev(&format!("SUM(SORT({r},1,-1))")), num(15.0));
            assert_eq!(ev(&format!("SUM(UNIQUE({r}))")), num(15.0));
            assert_eq!(ev(&format!("INDEX({r},3,1)")), num(3.0));
            assert_eq!(ev(&format!("CONCAT({r})")), CellValue::Text("12345".into()));
            // A size is what was written, not what is used.
            let g = CellRange::parse(&r).unwrap();
            assert_eq!(ev(&format!("ROWS({r})")), num(g.rows() as f64));
            assert_eq!(ev(&format!("COLUMNS({r})")), num(g.cols() as f64));
            let empty = g.rows() as f64 * g.cols() as f64 - 5.0;
            assert_eq!(ev(&format!("COUNTBLANK({r})")), num(empty));
            assert_eq!(ev(&format!("COUNTIF({r},\"\")")), num(empty));
            assert_eq!(ev(&format!("COUNTIFS({r},\"\",{r},\"\")")), num(empty));
            assert_eq!(ev(&format!("SUMPRODUCT({r},Two!A1:A5)")), err("#VALUE!"));
            assert_eq!(ev(&format!("SUM(OFFSET({r},1,0,3,1))")), num(9.0));
        }
        // Used to a different depth on each sheet, but one shape.
        assert_eq!(ev("SUMPRODUCT(Two!A:A,Sheet1!A:A)"), num(55.0));
        let both = "SUMPRODUCT(Two!A1:Q1048575,Sheet1!A1:Q1048575)"; // its own cell is in there
        assert_eq!(evaluate(&book(), &Options::default(), 0, 0, 3, both), num(55.0));
        assert_eq!(ev("SUMPRODUCT((Two!A:A>0)*Sheet1!A1:A5)"), num(15.0));
        assert_eq!(ev("SUMPRODUCT(A1:A1000,B1:B999)"), err("#VALUE!"));
        assert_eq!(ev("COUNTIFS(Two!A:A,\">1\",Sheet1!A:A,\"<4\")"), num(2.0));
        assert_eq!(ev("SUMIFS(Sheet1!A:A,Two!A:A,\">1\")"), num(14.0));
        // Positions and lengths count from the range's own corner, empty cells included.
        assert_eq!(ev("MATCH(4,Two!A2:A1048575,0)"), num(3.0));
        assert_eq!(ev("XLOOKUP(4,Two!A:A,Sheet1!A:A)"), num(4.0));
        assert_eq!(ev("SUMPRODUCT(--(A1:A1000=\"\"))"), num(990.0));
        assert_eq!(ev("VLOOKUP(4,Two!A:Z,9,FALSE)"), num(0.0));
        assert_eq!(ev("VLOOKUP(4,Two!A:Z,27,FALSE)"), err("#REF!"));
        assert_eq!(ev("SUM(ROW(A2:A1048576))"), num((2u64..=1_048_576).sum::<u64>() as f64));
        // Used to the last corner: nothing to cut, too much to hold.
        let mut sheets = book();
        put(&mut sheets[1], MAX_ROWS - 1, 16_383, None, num(1.0));
        let at = |f: &str| evaluate(&sheets, &Options::default(), 0, 0, 3, f);
        assert_eq!(at("SUMPRODUCT(Two!A1:XFC1048575)"), err("#NUM!"));
        assert_eq!(at("SUM(Two!A1:XFC1048575*1)"), err("#NUM!"));
        assert_eq!(at("SUM(Two!A1:XFC1048575)"), num(15.0));
        assert_eq!(at("MATCH(3,Two!A:A,0)"), num(3.0));
    });
}

#[test]
fn arrays_and_text_too_large_to_hold_are_an_error() {
    small_stack(|| {
        assert_eq!(ev("SEQUENCE(1048576,16384)"), err("#NUM!"));
        assert_eq!(ev("SEQUENCE(1E300,1E300)"), err("#NUM!"));
        assert_eq!(ev("SUM(SEQUENCE(1048576)*SEQUENCE(1,16384))"), err("#NUM!"));
        assert_eq!(ev("ROWS(VSTACK(SEQUENCE(1048576),SEQUENCE(1,16384)))"), err("#NUM!"));
        // Each doubling twice as long as the one before.
        let twice: String = (0..60).map(|i| format!("v{}_,v{}_&v{}_,", i + 1, i, i)).collect();
        assert_eq!(ev(&format!("LEN(LET(v0_,\"abcdefgh\",{twice}v60_))")), err("#VALUE!"));
        assert_eq!(ev("LEN(REPT(\"x\",32767))"), num(32767.0));
        assert_eq!(ev("REPT(\"x\",32760)&\"12345678\""), err("#VALUE!"));
        assert_eq!(ev("LEN(REPT(\"\u{e9}\",32760)&\"1234567\")"), num(32767.0));
        assert_eq!(ev("REPT(\"x\",1E300)"), err("#VALUE!"));
        assert_eq!(ev("SUBSTITUTE(REPT(\"x\",32767),\"x\",REPT(\"y\",32767))"), err("#VALUE!"));
        assert_eq!(ev("LEN(TEXTJOIN(REPT(\",\",32767),FALSE,SEQUENCE(1000000)))"), err("#VALUE!"));
        // 32,767 characters in each of a million cells of one array.
        assert_eq!(ev("SUM(LEN(REPT(\"x\",32767+0*SEQUENCE(1048576))))"), err("#NUM!"));
        assert_eq!(ev("ROWS(TEXTSPLIT(REPT(\"a,\",8000)&REPT(\"b;\",8000),\",\",\";\",FALSE,0,REPT(\"p\",32767)))"), err("#NUM!"));
    });
}

#[test]
fn many_large_results_share_one_allowance() {
    small_stack(|| {
        let mut s = Sheet::new("Sheet1");
        for r in 0..12 {
            put(&mut s, r, 0, Some("SEQUENCE(1048576,8)"), CellValue::Empty);
        }
        let mut sheets = vec![s];
        recalc(&mut sheets);
        let got: Vec<CellValue> = (0..12).map(|r| sheets[0].cell(r, 0).unwrap().value.clone()).collect();
        assert_eq!(got[0], num(1.0));
        assert_eq!(got[11], err("#NUM!"));
        // The room comes back with the pass: the next one starts with all of it.
        assert_eq!(ev("SUM(SEQUENCE(1000000)*0+1)"), num(1_000_000.0));
        assert_eq!(value::room(value::MAX_CELLS, 0), Ok(()));
    });
}
