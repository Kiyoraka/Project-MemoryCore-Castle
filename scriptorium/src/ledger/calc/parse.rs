//! Formula text to a tree. The grammar of the file's formulas (no leading `=` needed, `,` between
//! arguments): numbers, strings, TRUE/FALSE, error literals, references (`A1`, `$A$1`, `A$1`,
//! `A1:B2`, `A:C`, `3:5`, `Sheet2!A1`, `'My Sheet'!A1:B2`), names, function calls (the `_xlfn.`
//! and `_xlws.` prefixes dropped, `_xlpm.` on LET/LAMBDA names), array constants `{1,2;3,4}`,
//! prefix `+ - @`, postfix `%`, and the binary operators with the spreadsheet's precedence:
//! `:` and space (intersection) first, then negation, `%`, `^` (left to right), `* /`, `+ -`, `&`,
//! and the comparisons last. Structured (`Table1[Col]`), external (`[1]Sheet1!A1`), 3D
//! (`Sheet1:Sheet3!A1`) references and unions are kept as `Bad` (evaluated as `#REF!`).

use super::super::cellref::{col_index, parse_cell, CellRange, MAX_COLS, MAX_ROWS};
use super::value::ErrKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Concat,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

/// How deep a formula may nest: parentheses, function calls and signs, each one level. The
/// spreadsheet allows 64 functions inside each other; this leaves every one of them room for
/// parentheses and signs of its own, and keeps the walks over the tree well inside a 2 MiB stack.
/// (A long row of operators is not nesting: `1+1+1...` is one flat [`Expr::Row`].)
pub const MAX_NEST: u32 = 256;

/// A parsed formula.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Num(f64),
    Str(String),
    Bool(bool),
    Err(ErrKind),
    /// A cell or rectangle; `sheet` None is the formula's own sheet.
    Ref { sheet: Option<String>, range: CellRange },
    /// A defined name, or a LET/LAMBDA variable (upper case).
    Name { sheet: Option<String>, name: String },
    /// An array constant, row by row.
    Array(Vec<Vec<Expr>>),
    Neg(Box<Expr>),
    Plus(Box<Expr>),
    Percent(Box<Expr>),
    Bin(BinOp, Box<Expr>, Box<Expr>),
    /// `a:b` between two reference expressions.
    Range(Box<Expr>, Box<Expr>),
    /// `a b`: the intersection of two references.
    Isect(Box<Expr>, Box<Expr>),
    /// `@a`: implicit intersection.
    At(Box<Expr>),
    /// A function by its upper-case name.
    Call(String, Vec<Expr>),
    /// `LAMBDA(x, x+1)(2)`: a call on an expression's value.
    CallExpr(Box<Expr>, Vec<Expr>),
    /// A value and two or more operators applied to it one after the other: `1+2+3`, `(1+2)*3%`.
    Row(Box<Expr>, Vec<Step>),
    /// An argument left empty (`IF(A1,,2)`).
    Missing,
    /// Something we read but do not evaluate (structured, external, 3D references, unions).
    Bad(String),
}

/// What one operator does to the value on its left.
#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    Bin(BinOp, Expr),
    Percent,
    Range(Expr),
    Isect(Expr),
    Call(Vec<Expr>),
}

impl Expr {
    /// `self` with one more operator after it. The first operator makes its own node; more of them
    /// make a [`Expr::Row`], so a formula gets longer, never deeper, by them.
    fn then(self, step: Step) -> Expr {
        let (first, mut steps) = match self {
            Expr::Row(first, steps) => (first, steps),
            Expr::Bin(op, l, r) => (l, vec![Step::Bin(op, *r)]),
            Expr::Percent(l) => (l, vec![Step::Percent]),
            Expr::Range(l, r) => (l, vec![Step::Range(*r)]),
            Expr::Isect(l, r) => (l, vec![Step::Isect(*r)]),
            Expr::CallExpr(l, args) => (l, vec![Step::Call(args)]),
            other => {
                let l = Box::new(other);
                return match step {
                    Step::Bin(op, r) => Expr::Bin(op, l, Box::new(r)),
                    Step::Percent => Expr::Percent(l),
                    Step::Range(r) => Expr::Range(l, Box::new(r)),
                    Step::Isect(r) => Expr::Isect(l, Box::new(r)),
                    Step::Call(args) => Expr::CallExpr(l, args),
                };
            }
        };
        steps.push(step);
        Expr::Row(first, steps)
    }

    /// Everything right below this node goes on `out`.
    pub fn parts<'a>(&'a self, out: &mut Vec<&'a Expr>) {
        match self {
            Expr::Array(rows) => out.extend(rows.iter().flatten()),
            Expr::Neg(x) | Expr::Plus(x) | Expr::Percent(x) | Expr::At(x) => out.push(x),
            Expr::Bin(_, l, r) | Expr::Range(l, r) | Expr::Isect(l, r) => out.extend([&**l, &**r]),
            Expr::Call(_, args) => out.extend(args),
            Expr::CallExpr(c, args) => {
                out.push(c);
                out.extend(args);
            }
            Expr::Row(first, steps) => {
                out.push(first);
                for s in steps {
                    match s {
                        Step::Bin(_, x) | Step::Range(x) | Step::Isect(x) => out.push(x),
                        Step::Call(args) => out.extend(args),
                        Step::Percent => {}
                    }
                }
            }
            _ => {}
        }
    }

    /// True for a reference another reference can follow: `A1:B2`, a name, or a range or
    /// intersection of those.
    pub fn is_ref(&self) -> bool {
        match self {
            Expr::Ref { .. } | Expr::Name { .. } | Expr::Range(..) | Expr::Isect(..) => true,
            Expr::Row(_, steps) => matches!(steps.last(), Some(Step::Range(_) | Step::Isect(_))),
            _ => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(f64),
    Str(String),
    Bool(bool),
    Err(ErrKind),
    Ref(Option<String>, CellRange),
    Name(Option<String>, String),
    Func(String),
    Op(&'static str),
    LParen,
    RParen,
    Comma,
    Semi,
    LBrace,
    RBrace,
    Bad(String),
}

fn is_ident_start(c: char) -> bool {
    c.is_alphabetic() || c == '_' || c == '\\' || c == '$'
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '.' || c == '\\' || c == '$' || c == '?'
}

/// A function name as the evaluator knows it: upper case, file prefixes dropped.
pub fn normalize_fn(name: &str) -> String {
    let mut u = name.to_ascii_uppercase();
    loop {
        let before = u.len();
        for p in ["_XLFN.", "_XLWS.", "_XLL."] {
            if let Some(x) = u.strip_prefix(p) {
                u = x.to_string();
            }
        }
        if u.len() == before {
            break;
        }
    }
    u
}

fn normalize_name(name: &str) -> String {
    let u = name.to_ascii_uppercase();
    match u.strip_prefix("_XLPM.") {
        Some(x) => x.to_string(),
        None => u,
    }
}

struct Lexer {
    ch: Vec<char>,
    i: usize,
}

impl Lexer {
    fn peek(&self) -> Option<char> {
        self.ch.get(self.i).copied()
    }

    fn at(&self, j: usize) -> Option<char> {
        self.ch.get(j).copied()
    }

    /// `$`? digits at `j`: a 0-based row and the position after it.
    fn scan_row(&self, mut j: usize) -> Option<(u32, usize)> {
        if self.at(j) == Some('$') {
            j += 1;
        }
        let s = j;
        while self.at(j).is_some_and(|c| c.is_ascii_digit()) {
            j += 1;
        }
        if j == s || j - s > 7 {
            return None;
        }
        let digits: String = self.ch[s..j].iter().collect();
        let r: u32 = digits.parse().ok()?;
        if r == 0 || r > MAX_ROWS {
            return None;
        }
        Some((r - 1, j))
    }

    /// `3:5` / `$3:$5` at the cursor.
    fn row_range(&mut self) -> Option<CellRange> {
        let (r1, j) = self.scan_row(self.i)?;
        if self.at(j) != Some(':') {
            return None;
        }
        let (r2, k) = self.scan_row(j + 1)?;
        if self.at(k).is_some_and(|c| is_ident(c) || c == '(') {
            return None;
        }
        self.i = k;
        Some(CellRange::new(r1, 0, r2, MAX_COLS - 1))
    }

    fn ident(&mut self) -> String {
        let s = self.i;
        while self.peek().is_some_and(is_ident) {
            self.i += 1;
        }
        self.ch[s..self.i].iter().collect()
    }

    fn error_literal(&mut self) -> Option<ErrKind> {
        for (k, t) in ErrKind::all() {
            let n = t.chars().count();
            if self.i + n <= self.ch.len() {
                let s: String = self.ch[self.i..self.i + n].iter().collect();
                if s.eq_ignore_ascii_case(t) {
                    self.i += n;
                    return Some(k);
                }
            }
        }
        None
    }

    fn col_of(w: &str) -> Option<u32> {
        col_index(w.strip_prefix('$').unwrap_or(w))
    }

    /// After an identifier `w`: a cell, a range, a column range, TRUE/FALSE or a name.
    fn ref_or_name(&mut self, sheet: Option<String>, w: String) -> Tok {
        if let Some((r, c)) = parse_cell(&w) {
            if self.peek() == Some(':') {
                let save = self.i;
                self.i += 1;
                if self.peek().is_some_and(is_ident_start) {
                    let w2 = self.ident();
                    if let Some((r2, c2)) = parse_cell(&w2) {
                        if self.peek() != Some('(') && self.peek() != Some('!') {
                            return Tok::Ref(sheet, CellRange::new(r, c, r2, c2));
                        }
                    }
                }
                self.i = save;
            }
            return Tok::Ref(sheet, CellRange::cell(r, c));
        }
        if let Some(c1) = Self::col_of(&w) {
            if self.peek() == Some(':') && !w.ends_with('$') {
                let save = self.i;
                self.i += 1;
                if self.peek().is_some_and(is_ident_start) {
                    let w2 = self.ident();
                    if let Some(c2) = Self::col_of(&w2) {
                        if self.peek() != Some('(') && self.peek() != Some('!') {
                            return Tok::Ref(sheet, CellRange::new(0, c1, MAX_ROWS - 1, c2));
                        }
                    }
                }
                self.i = save;
            }
        }
        if sheet.is_none() {
            if w.eq_ignore_ascii_case("TRUE") {
                return Tok::Bool(true);
            }
            if w.eq_ignore_ascii_case("FALSE") {
                return Tok::Bool(false);
            }
        }
        Tok::Name(sheet, normalize_name(&w))
    }

    /// What follows `Sheet!`.
    fn ref_part(&mut self, sheet: String) -> Result<Tok, String> {
        match self.peek() {
            Some('#') => match self.error_literal() {
                Some(k) => Ok(Tok::Err(k)),
                None => Err("bad error literal".into()),
            },
            Some(c) if c.is_ascii_digit() || (c == '$' && self.at(self.i + 1).is_some_and(|d| d.is_ascii_digit())) => match self.row_range() {
                Some(r) => Ok(Tok::Ref(Some(sheet), r)),
                None => Err("bad row reference".into()),
            },
            Some(c) if is_ident_start(c) => {
                let w = self.ident();
                Ok(self.ref_or_name(Some(sheet), w))
            }
            _ => Err("a reference must follow '!'".into()),
        }
    }

    fn skip_brackets(&mut self) {
        let mut depth = 0;
        while let Some(c) = self.peek() {
            self.i += 1;
            if c == '[' {
                depth += 1;
            } else if c == ']' {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
        }
    }

    fn number(&mut self) -> Result<Tok, String> {
        let s = self.i;
        while self.peek().is_some_and(|c| c.is_ascii_digit()) {
            self.i += 1;
        }
        if self.peek() == Some('.') {
            self.i += 1;
            while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                self.i += 1;
            }
        }
        if matches!(self.peek(), Some('e') | Some('E')) {
            let mut j = self.i + 1;
            if matches!(self.at(j), Some('+') | Some('-')) {
                j += 1;
            }
            if self.at(j).is_some_and(|c| c.is_ascii_digit()) {
                self.i = j;
                while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                    self.i += 1;
                }
            }
        }
        let t: String = self.ch[s..self.i].iter().collect();
        t.parse::<f64>().map(Tok::Num).map_err(|_| format!("bad number {t}"))
    }

    fn tokens(mut self) -> Result<Vec<(Tok, bool)>, String> {
        let mut out = Vec::new();
        loop {
            let mut space = false;
            while self.peek().is_some_and(|c| c.is_whitespace()) {
                self.i += 1;
                space = true;
            }
            let Some(c) = self.peek() else { break };
            let tok = match c {
                '"' => {
                    self.i += 1;
                    let mut s = String::new();
                    loop {
                        match self.peek() {
                            None => return Err("unclosed string".into()),
                            Some('"') => {
                                self.i += 1;
                                if self.peek() == Some('"') {
                                    s.push('"');
                                    self.i += 1;
                                } else {
                                    break;
                                }
                            }
                            Some(ch) => {
                                s.push(ch);
                                self.i += 1;
                            }
                        }
                    }
                    Tok::Str(s)
                }
                '#' => match self.error_literal() {
                    Some(k) => Tok::Err(k),
                    None => return Err("bad error literal".into()),
                },
                '\'' => {
                    self.i += 1;
                    let mut s = String::new();
                    loop {
                        match self.peek() {
                            None => return Err("unclosed sheet name".into()),
                            Some('\'') => {
                                self.i += 1;
                                if self.peek() == Some('\'') {
                                    s.push('\'');
                                    self.i += 1;
                                } else {
                                    break;
                                }
                            }
                            Some(ch) => {
                                s.push(ch);
                                self.i += 1;
                            }
                        }
                    }
                    if self.peek() != Some('!') {
                        return Err("a quoted sheet name must be followed by '!'".into());
                    }
                    self.i += 1;
                    let t = self.ref_part(s.clone())?;
                    if s.contains(':') || s.starts_with('[') {
                        Tok::Bad(format!("'{s}'!"))
                    } else {
                        t
                    }
                }
                '[' => {
                    let s = self.i;
                    self.skip_brackets();
                    while self.peek().is_some_and(|c| is_ident(c) || c == '[') {
                        if self.peek() == Some('[') {
                            self.skip_brackets();
                        } else {
                            self.i += 1;
                        }
                    }
                    if self.peek() == Some('!') {
                        let _ = self.ident();
                        self.i += 1;
                        if self.peek().is_some_and(|c| is_ident_start(c) || c.is_ascii_digit()) {
                            let _ = self.ident();
                            if self.peek() == Some(':') {
                                self.i += 1;
                                let _ = self.ident();
                            }
                        }
                    }
                    Tok::Bad(self.ch[s..self.i].iter().collect())
                }
                c if c.is_ascii_digit() || (c == '.' && self.at(self.i + 1).is_some_and(|d| d.is_ascii_digit())) => match self.row_range() {
                    Some(r) => Tok::Ref(None, r),
                    None => self.number()?,
                },
                '$' if self.at(self.i + 1).is_some_and(|d| d.is_ascii_digit()) => match self.row_range() {
                    Some(r) => Tok::Ref(None, r),
                    None => return Err("bad reference".into()),
                },
                c if is_ident_start(c) => {
                    let w = self.ident();
                    match self.peek() {
                        Some('!') => {
                            self.i += 1;
                            self.ref_part(w)?
                        }
                        Some('(') => {
                            self.i += 1;
                            Tok::Func(normalize_fn(&w))
                        }
                        Some('[') => {
                            let s = self.i;
                            self.skip_brackets();
                            Tok::Bad(format!("{w}{}", self.ch[s..self.i].iter().collect::<String>()))
                        }
                        Some(':') if self.at(self.i + 1).is_some_and(is_ident_start) && !w.starts_with('$') && parse_cell(&w).is_none() && Self::col_of(&w).is_none() => {
                            // `Sheet1:Sheet3!A1` (a 3D reference).
                            let s = self.i;
                            self.i += 1;
                            let _ = self.ident();
                            if self.peek() == Some('!') {
                                self.i += 1;
                                let _ = self.ref_part(String::new());
                                Tok::Bad(format!("{w}{}", self.ch[s..self.i].iter().collect::<String>()))
                            } else {
                                self.i = s;
                                self.ref_or_name(None, w)
                            }
                        }
                        _ => self.ref_or_name(None, w),
                    }
                }
                '+' | '-' | '*' | '/' | '^' | '&' | '%' | '@' | '=' | ':' => {
                    self.i += 1;
                    Tok::Op(match c {
                        '+' => "+",
                        '-' => "-",
                        '*' => "*",
                        '/' => "/",
                        '^' => "^",
                        '&' => "&",
                        '%' => "%",
                        '@' => "@",
                        ':' => ":",
                        _ => "=",
                    })
                }
                '<' => {
                    self.i += 1;
                    match self.peek() {
                        Some('=') => {
                            self.i += 1;
                            Tok::Op("<=")
                        }
                        Some('>') => {
                            self.i += 1;
                            Tok::Op("<>")
                        }
                        _ => Tok::Op("<"),
                    }
                }
                '>' => {
                    self.i += 1;
                    if self.peek() == Some('=') {
                        self.i += 1;
                        Tok::Op(">=")
                    } else {
                        Tok::Op(">")
                    }
                }
                '(' | ')' | ',' | ';' | '{' | '}' => {
                    self.i += 1;
                    match c {
                        '(' => Tok::LParen,
                        ')' => Tok::RParen,
                        ',' => Tok::Comma,
                        ';' => Tok::Semi,
                        '{' => Tok::LBrace,
                        _ => Tok::RBrace,
                    }
                }
                other => return Err(format!("unexpected '{other}'")),
            };
            out.push((tok, space));
        }
        Ok(out)
    }
}

/// Reads tokens by descent. What is read goes on `out` instead of being handed back, so a level of
/// nesting costs the stack a few small frames and no expressions.
struct Parser {
    toks: Vec<(Tok, bool)>,
    p: usize,
    /// How many parentheses, calls and signs are open around the cursor.
    nest: u32,
    out: Vec<Expr>,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.p).map(|t| &t.0)
    }

    fn space(&self) -> bool {
        self.toks.get(self.p).is_some_and(|t| t.1)
    }

    fn bump(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.p).map(|t| t.0.clone());
        self.p += 1;
        t
    }

    fn op(&self) -> Option<&'static str> {
        match self.peek() {
            Some(Tok::Op(o)) => Some(o),
            _ => None,
        }
    }

    /// The expression read last, taken back.
    fn take(&mut self) -> Expr {
        self.out.pop().unwrap_or(Expr::Missing)
    }

    /// The two expressions read last become one: the second is the operand `step` puts after the first.
    #[inline(never)]
    fn join(&mut self, step: fn(Expr) -> Step) {
        let r = self.take();
        let l = self.take();
        self.out.push(l.then(step(r)));
    }

    #[inline(never)]
    fn join_op(&mut self, op: BinOp) {
        let r = self.take();
        let l = self.take();
        self.out.push(l.then(Step::Bin(op, r)));
    }

    /// The expression read last, wrapped.
    #[inline(never)]
    fn wrap(&mut self, how: fn(Expr) -> Expr) {
        let e = self.take();
        self.out.push(how(e));
    }

    /// One level deeper; an error ends the whole parse, so only success steps back out.
    fn deeper(&mut self) -> Result<(), String> {
        self.nest += 1;
        if self.nest > MAX_NEST {
            return Err("the formula nests too deeply".into());
        }
        Ok(())
    }

    /// The operator at the cursor and how tightly it binds (`^` most, the comparisons least).
    fn binop(&self) -> Option<(BinOp, u8)> {
        Some(match self.op()? {
            "=" => (BinOp::Eq, 0),
            "<>" => (BinOp::Ne, 0),
            "<" => (BinOp::Lt, 0),
            "<=" => (BinOp::Le, 0),
            ">" => (BinOp::Gt, 0),
            ">=" => (BinOp::Ge, 0),
            "&" => (BinOp::Concat, 1),
            "+" => (BinOp::Add, 2),
            "-" => (BinOp::Sub, 2),
            "*" => (BinOp::Mul, 3),
            "/" => (BinOp::Div, 3),
            "^" => (BinOp::Pow, 4),
            _ => return None,
        })
    }

    /// Operators binding at least as tightly as `min`, all of them left to right.
    fn binary(&mut self, min: u8) -> Result<(), String> {
        self.unary()?;
        while self.op() == Some("%") {
            self.p += 1;
            self.wrap(|e| e.then(Step::Percent));
        }
        while let Some((op, k)) = self.binop() {
            if k < min {
                break;
            }
            self.p += 1;
            self.binary(k + 1)?;
            self.join_op(op);
        }
        Ok(())
    }

    fn unary(&mut self) -> Result<(), String> {
        match self.op() {
            Some(sign @ ("-" | "+")) => {
                self.p += 1;
                self.deeper()?;
                self.unary()?;
                self.nest -= 1;
                self.wrap(if sign == "-" { |e| Expr::Neg(Box::new(e)) } else { |e| Expr::Plus(Box::new(e)) });
                Ok(())
            }
            Some("@") => {
                self.p += 1;
                self.refexpr()?;
                self.wrap(|e| Expr::At(Box::new(e)));
                Ok(())
            }
            _ => self.refexpr(),
        }
    }

    fn refexpr(&mut self) -> Result<(), String> {
        self.postfix()?;
        loop {
            if self.op() == Some(":") {
                self.p += 1;
                self.postfix()?;
                self.join(Step::Range);
            } else if self.space() && matches!(self.peek(), Some(Tok::Ref(..)) | Some(Tok::Name(..))) && self.out.last().is_some_and(Expr::is_ref) {
                self.postfix()?;
                self.join(Step::Isect);
            } else {
                return Ok(());
            }
        }
    }

    fn postfix(&mut self) -> Result<(), String> {
        let callable = self.atom()?;
        while callable && self.peek() == Some(&Tok::LParen) && !self.space() {
            self.p += 1;
            let from = self.out.len();
            self.args()?;
            self.called(from);
        }
        Ok(())
    }

    #[inline(never)]
    fn called(&mut self, from: usize) {
        let args = self.out.split_off(from);
        let callee = self.take();
        self.out.push(callee.then(Step::Call(args)));
    }

    /// The arguments up to the `)`, left on `out`.
    fn args(&mut self) -> Result<(), String> {
        if self.peek() == Some(&Tok::RParen) {
            self.p += 1;
            return Ok(());
        }
        loop {
            if matches!(self.peek(), Some(Tok::Comma) | Some(Tok::RParen)) {
                self.out.push(Expr::Missing);
            } else {
                self.deeper()?;
                self.binary(0)?;
                self.nest -= 1;
            }
            let more = match self.peek() {
                Some(Tok::Comma) => true,
                Some(Tok::RParen) => false,
                _ => return Err("expected ',' or ')'".into()),
            };
            self.p += 1;
            if !more {
                return Ok(());
            }
        }
    }

    fn constant(&mut self) -> Result<Expr, String> {
        let neg = match self.op() {
            Some("-") => {
                self.p += 1;
                true
            }
            Some("+") => {
                self.p += 1;
                false
            }
            _ => false,
        };
        match self.bump() {
            Some(Tok::Num(n)) => Ok(Expr::Num(if neg { -n } else { n })),
            Some(Tok::Str(s)) if !neg => Ok(Expr::Str(s)),
            Some(Tok::Bool(b)) if !neg => Ok(Expr::Bool(b)),
            Some(Tok::Err(e)) if !neg => Ok(Expr::Err(e)),
            _ => Err("an array constant holds only numbers, text, booleans and errors".into()),
        }
    }

    /// One value; true when `(` right after it calls it.
    fn atom(&mut self) -> Result<bool, String> {
        match self.peek() {
            Some(Tok::Func(_)) => {
                let (at, from) = (self.p, self.out.len());
                self.p += 1;
                self.args()?;
                self.function(at, from);
                Ok(true)
            }
            Some(Tok::LParen) => {
                self.p += 1;
                self.deeper()?;
                self.binary(0)?;
                self.nest -= 1;
                self.closed()
            }
            _ => {
                let e = self.plain()?;
                self.out.push(e);
                Ok(false)
            }
        }
    }

    #[inline(never)]
    fn function(&mut self, at: usize, from: usize) {
        let args = self.out.split_off(from);
        if let Tok::Func(name) = &self.toks[at].0 {
            self.out.push(Expr::Call(name.clone(), args));
        }
    }

    /// What ends a parenthesis: `)`, or a `,` that makes it a union.
    #[inline(never)]
    fn closed(&mut self) -> Result<bool, String> {
        match self.bump() {
            Some(Tok::RParen) => Ok(true),
            Some(Tok::Comma) => {
                // A union `(A1,B2)`: read and kept unevaluated.
                let mut depth = 1;
                while let Some(t) = self.bump() {
                    match t {
                        Tok::LParen | Tok::Func(_) => depth += 1,
                        Tok::RParen => {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        _ => {}
                    }
                }
                self.wrap(|_| Expr::Bad("union".into()));
                Ok(false)
            }
            _ => Err("expected ')'".into()),
        }
    }

    #[inline(never)]
    fn plain(&mut self) -> Result<Expr, String> {
        Ok(match self.bump() {
            Some(Tok::Num(n)) => Expr::Num(n),
            Some(Tok::Str(s)) => Expr::Str(s),
            Some(Tok::Bool(b)) => Expr::Bool(b),
            Some(Tok::Err(e)) => Expr::Err(e),
            Some(Tok::Ref(sheet, range)) => Expr::Ref { sheet, range },
            Some(Tok::Name(sheet, name)) => Expr::Name { sheet, name },
            Some(Tok::Bad(s)) => Expr::Bad(s),
            Some(Tok::LBrace) => {
                let mut rows = vec![Vec::new()];
                loop {
                    let c = self.constant()?;
                    rows.last_mut().expect("a row").push(c);
                    match self.bump() {
                        Some(Tok::Comma) => {}
                        Some(Tok::Semi) => rows.push(Vec::new()),
                        Some(Tok::RBrace) => break,
                        _ => return Err("expected ',', ';' or '}'".into()),
                    }
                }
                let w = rows[0].len();
                if rows.iter().any(|r| r.len() != w) {
                    return Err("array constant rows differ in length".into());
                }
                Expr::Array(rows)
            }
            Some(t) => return Err(format!("unexpected {t:?}")),
            None => return Err("the formula ends too early".into()),
        })
    }
}

/// Parses formula text (with or without the leading `=`).
pub fn parse_formula(text: &str) -> Result<Expr, String> {
    parse_sized(text).map(|(e, _)| e)
}

/// [`parse_formula`], and how many tokens the text had (the tree has no more nodes than that).
pub fn parse_sized(text: &str) -> Result<(Expr, usize), String> {
    let t = text.trim_start();
    let t = t.strip_prefix('=').unwrap_or(t);
    let toks = Lexer { ch: t.chars().collect(), i: 0 }.tokens()?;
    if toks.is_empty() {
        return Err("empty formula".into());
    }
    let mut p = Parser { toks, p: 0, nest: 0, out: Vec::new() };
    p.binary(0)?;
    if p.p < p.toks.len() {
        return Err(format!("unexpected {:?}", p.toks[p.p].0));
    }
    Ok((p.take(), p.toks.len()))
}
