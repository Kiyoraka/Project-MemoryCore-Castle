//! A CSV cell that goes back as it was read. A field becomes a number, a date or a truth value only
//! when writing that cell gives the same characters again (a number format is chosen for it:
//! `1.50` -> `0.00`, `2026-12-30` -> `yyyy-mm-dd`); any other field stays text. So nothing has to be
//! remembered per cell, and a sorted, moved or undone cell is still written as the file had it.

use std::collections::BTreeSet;

use super::entry::{parse_date_time, parse_input, parse_number, Entry};
use super::model::CellValue;
use super::numfmt::{format_value_full, is_date_format};

const GENERAL: &str = "General";

/// How a CSV file was written, kept with the workbook opened from it.
#[derive(Debug, Clone, PartialEq)]
pub struct Shape {
    pub sep: char,
    /// The line end, and whether the last line has one.
    pub eol: &'static str,
    pub end: bool,
    /// Every row has as many fields as the first (rows without any field aside).
    pub even: bool,
    /// Columns at the right that hold nothing in any row (`a,b,` on every line).
    pub spare: usize,
    /// The columns that held something when it was read.
    pub used: usize,
    /// Rows at the end that hold nothing.
    pub tail: usize,
    /// Rows without any field are blank lines, not separators alone.
    pub blank: bool,
    /// The file held formulas, so formulas go back as formulas.
    pub formulas: bool,
    /// The number formats chosen while reading: such a cell is written with all its digits.
    pub codes: BTreeSet<String>,
}

impl Shape {
    /// The shape of a text and its rows.
    pub fn of(text: &str, sep: char, rows: &[Vec<String>]) -> Shape {
        // the first line end that is not inside a quoted field
        let mut quoted = false;
        let end_at = text.char_indices().find(|&(_, c)| {
            quoted ^= c == '"';
            !quoted && matches!(c, '\r' | '\n')
        });
        let first = end_at.map(|(i, _)| &text[i..]).unwrap_or("\r\n");
        let eol = if first.starts_with("\r\n") { "\r\n" } else if first.starts_with('\r') { "\r" } else { "\n" };
        let filled = || rows.iter().filter(|r| r.len() > 1 || r.iter().any(|f| !f.is_empty()));
        let width = filled().map(Vec::len).max().unwrap_or(0);
        let used = rows.iter().filter_map(|r| r.iter().rposition(|f| !f.is_empty())).max().map_or(0, |i| i + 1);
        Shape {
            sep,
            eol,
            end: text.ends_with(['\r', '\n']) || text.is_empty(),
            even: filled().all(|r| r.len() == width),
            spare: width.saturating_sub(used),
            used,
            tail: rows.iter().rev().take_while(|r| r.iter().all(String::is_empty)).count(),
            blank: width > 1 && rows.iter().any(|r| r.len() == 1 && r[0].is_empty()),
            formulas: rows.iter().flatten().any(|f| is_formula(f)),
            codes: BTreeSet::new(),
        }
    }

    /// A row of written fields brought to the file's width.
    pub fn fit(&self, row: &mut Vec<String>, used: usize) {
        while row.last().is_some_and(String::is_empty) && row.len() > 1 {
            row.pop();
        }
        let empty = row.iter().all(String::is_empty);
        if self.even && !(empty && self.blank) {
            // words typed into an empty column take it: the row does not grow for them
            let spare = self.spare.saturating_sub(used.saturating_sub(self.used));
            row.resize(used + spare, String::new());
        }
    }
}

fn is_formula(field: &str) -> bool {
    field.strip_prefix('=').is_some_and(|f| !f.trim().is_empty())
}

/// What a value is written as under a number format: the shown text, but a number whose digits do
/// not all show is written whole.
pub fn written(value: &CellValue, code: &str, date1904: bool) -> String {
    let shown = format_value_full(value, code, date1904).text;
    match value {
        CellValue::Number(n) if !is_date_format(code) && parse_number(&shown).map(|p| p.0) != Some(*n) => format!("{n}"),
        _ => shown,
    }
}

/// A field as an entry, and the number format that writes it back. `dates` keeps the date formats found
/// so far: a column mostly has one, so it is tried first.
pub fn read(field: &str, date1904: bool, dates: &mut Vec<String>) -> (Entry, Option<String>) {
    if is_formula(field) {
        return (Entry { value: CellValue::Empty, formula: Some(field[1..].to_string()), format: None }, None);
    }
    let text = (Entry { value: CellValue::Text(field.to_string()), formula: None, format: None }, None);
    let t = field.trim_matches(' ');
    let digits = !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
    // codes and IDs
    if digits && ((t.len() > 1 && t.starts_with('0')) || t.len() > 15) || t.starts_with('\'') {
        return text;
    }
    let (value, codes) = if let Some((n, _)) = parse_number(t) {
        (CellValue::Number(n), number_codes(t))
    } else if let Some((n, _)) = parse_date_time(t, date1904) {
        (CellValue::Number(n), Vec::new())
    } else {
        (parse_input(t, date1904, false).value, Vec::new())
    };
    if matches!(value, CellValue::Text(_) | CellValue::Empty) {
        return text;
    }
    let entry = |value| Entry { value, formula: None, format: None };
    if format_value_full(&value, GENERAL, date1904).text == field {
        return (entry(value), None);
    }
    let pad = |n: usize| if n == 0 { String::new() } else { format!("\"{}\"", " ".repeat(n)) };
    let (before, after) = (pad(field.len() - field.trim_start_matches(' ').len()), pad(field.len() - field.trim_end_matches(' ').len()));
    let fits = |code: &String| written(&value, code, date1904) == field;
    if parse_number(t).is_none() && matches!(value, CellValue::Number(_)) {
        if let Some(code) = dates.iter().find(|c| fits(c)) {
            return (entry(value.clone()), Some(code.clone()));
        }
        if let Some(code) = date_codes(t).iter().map(|c| format!("{before}{c}{after}")).find(fits) {
            dates.push(code.clone());
            return (entry(value), Some(code));
        }
    } else if let Some(code) = codes.iter().map(|c| format!("{before}{c}{after}")).find(fits) {
        return (entry(value), Some(code));
    }
    if written(&value, GENERAL, date1904) == field {
        return (entry(value), None);
    }
    text
}

/// The format a written number asks for, from its own shape.
fn number_codes(t: &str) -> Vec<String> {
    let bracketed = t.starts_with('(') && t.ends_with(')');
    let t = t.trim_start_matches('(').trim_end_matches(')').trim_start_matches('-');
    let symbol = |c: char| "$€£¥".contains(c);
    let (front, t) = t.strip_prefix(symbol).map_or(("", t), |r| (&t[..t.len() - r.len()], r));
    let (back, t) = t.strip_suffix(|c| c == '%' || symbol(c)).map_or(("", t), |r| (&t[r.len()..], r));
    let (mantissa, exponent) = match t.find(['e', 'E']) {
        Some(i) => (&t[..i], &t[i..]),
        None => (t, ""),
    };
    let (whole, part) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    // more digits than a number holds are written whole anyway
    if part.len() > 15 || exponent.len() > 5 {
        return Vec::new();
    }
    let mut code = String::new();
    if !front.is_empty() {
        code += &format!("\"{front}\"");
    }
    code += if whole.is_empty() { "" } else if whole.contains(',') { "#,##0" } else { "0" };
    if !part.is_empty() {
        code += &format!(".{}", "0".repeat(part.len()));
    }
    if exponent.len() > 2 {
        code += &format!("{}{}", &exponent[..2], "0".repeat(exponent.len() - 2));
    }
    match back {
        "" => {}
        "%" => code.push('%'),
        s => code += &format!("\"{s}\""),
    }
    vec![if bracketed { format!("{code};({code})") } else { code }]
}

/// The formats a written date or time may have. A day without its year stays text: which year it
/// means depends on the day the file is opened.
fn date_codes(t: &str) -> Vec<String> {
    const DATES: [&str; 26] = [
        "yyyy-mm-dd", "yyyy/mm/dd", "yyyy-m-d", "yyyy/m/d", "mm/dd/yyyy", "m/d/yyyy", "mm-dd-yyyy", "m-d-yyyy", "mm/dd/yy", "m/d/yy", "mm-dd-yy", "m-d-yy", "dd-mmm-yyyy", "d-mmm-yyyy", "dd-mmm-yy", "d-mmm-yy", "dd mmm yyyy", "d mmm yyyy", "dd mmmm yyyy", "d mmmm yyyy", "mmm d, yyyy", "mmm dd, yyyy", "mmmm d, yyyy", "mmmm dd, yyyy", "mmm-yy", "mmm yyyy",
    ];
    const TIMES: [&str; 7] = ["hh:mm:ss", "h:mm:ss", "hh:mm", "h:mm", "h:mm AM/PM", "hh:mm AM/PM", "h:mm:ss AM/PM"];
    if !t.contains(':') {
        return DATES.iter().map(|d| d.to_string()).collect();
    }
    if !t.contains(['-', '/']) {
        return TIMES.iter().chain(&["[h]:mm", "[h]:mm:ss"]).map(|c| c.to_string()).collect();
    }
    let between = if t.as_bytes().get(10) == Some(&b'T') { "\"T\"" } else { " " };
    DATES[..16].iter().flat_map(|d| TIMES.iter().map(move |h| format!("{d}{between}{h}"))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_field_that_reads_as_a_value_is_written_back_the_same() {
        let numbers = ["0", "42", "-5", "1.50", "-0.10", ".5", "1,234", "1,234,567.80", "12.5%", "$1,200.50", "-$5.00", "5.00€", "(12.50)", "123456789012", "0.30000000000000004", "3.141592653589793", "1.5e-07", "1e+21", "6.02E+23", " 42", "7  "];
        let dates = ["2026-12-30", "2026/1/5", "12/05/2026", "1/5/26", "30-Dec-2026", "5 Jan 2026", "Jan 5, 2026", "13:45", "09:05:07", "1:45 PM", "25:30", "2026-12-30 08:05", "2026-12-30T08:05:09", "Dec 2026"];
        for f in numbers.iter().chain(&dates) {
            let (e, code) = read(f, false, &mut Vec::new());
            assert!(matches!(e.value, CellValue::Number(_)), "{f} is a number: {e:?}");
            assert_eq!(written(&e.value, code.as_deref().unwrap_or(GENERAL), false), *f, "{code:?}");
        }
    }

    #[test]
    fn a_field_that_would_come_back_changed_stays_text() {
        for f in ["007", "+60123456789", "1234567890123456", "true", "'123", "1/2", "30/12/2026", "26-Nov", "1.", "+5", "-0", "00.5", "#n/a", "1e5", " x ", "1.2.3", "2026-1-05"] {
            let (e, code) = read(f, false, &mut Vec::new());
            assert_eq!((e.value, code), (CellValue::Text(f.to_string()), None), "{f}");
        }
        assert_eq!(read("TRUE", false, &mut Vec::new()).0.value, CellValue::Bool(true));
        assert_eq!(read("#N/A", false, &mut Vec::new()).0.value, CellValue::Error("#N/A".into()));
    }
}
