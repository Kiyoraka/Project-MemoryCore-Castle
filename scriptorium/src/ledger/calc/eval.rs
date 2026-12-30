//! The evaluator: a formula tree worked out against the workbook. Results of this pass are kept
//! in an overlay (`results`) and written into the cells by the caller at the end, so a cell read
//! during the pass sees this pass's value; a dirty formula cell read before its turn (through
//! INDIRECT or OFFSET) is worked out on demand, and one already in progress (a circle) answers its
//! cached value.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::super::cellref::{CellRange, MAX_COLS, MAX_ROWS};
use super::super::model::{CellValue, DefinedName, Sheet};
use super::parse::{parse_formula, BinOp, Expr, Step};
use super::value::*;

/// (sheet index, row, col), 0-based.
pub type Key = (usize, u32, u32);

/// A LET or LAMBDA variable binding (a chain; the innermost first).
#[derive(Debug)]
pub struct Scope {
    pub name: String,
    pub value: Value,
    pub parent: Option<Rc<Scope>>,
}

/// A LAMBDA value.
#[derive(Debug)]
pub struct Lambda {
    pub params: Vec<String>,
    pub body: Rc<Expr>,
    pub scope: Option<Rc<Scope>>,
}

/// Where a formula is being evaluated, and its variables.
#[derive(Debug, Clone)]
pub struct Frame {
    pub sheet: usize,
    pub row: u32,
    pub col: u32,
    pub vars: Option<Rc<Scope>>,
}

impl Frame {
    pub fn at(sheet: usize, row: u32, col: u32) -> Frame {
        Frame { sheet, row, col, vars: None }
    }

    fn var(&self, name: &str) -> Option<Value> {
        let mut s = self.vars.as_ref();
        while let Some(sc) = s {
            if sc.name == name {
                return Some(sc.value.clone());
            }
            s = sc.parent.as_ref();
        }
        None
    }
}

/// One calculation pass over a workbook.
pub struct Ctx<'a> {
    pub sheets: &'a [Sheet],
    pub names: &'a [DefinedName],
    pub date1904: bool,
    sheet_ix: HashMap<String, usize>,
    /// Per sheet: the last used row and column (whole-column references stop there).
    extent: Vec<Option<(u32, u32)>>,
    pub results: RefCell<HashMap<Key, CellValue>>,
    pub spills: RefCell<HashMap<Key, Rc<Array>>>,
    /// The formula cells this pass works out (cells in a circle are left out).
    pub pending: HashMap<Key, Rc<Expr>>,
    in_progress: RefCell<HashSet<Key>>,
    unsupported: Cell<bool>,
    /// Names and LAMBDA calls open inside each other.
    depth: Cell<u32>,
    /// How much of the stack's allowance ([`MAX_WEIGHT`]) the evaluation under way has used.
    weight: Cell<u32>,
    /// Evaluation steps the current cell has taken ([`MAX_STEPS`]).
    steps: Cell<u32>,
    /// The cells being worked out inside each other, innermost last.
    open: RefCell<Vec<Key>>,
    /// Set when a cell met on the way had no room left: it is worked out from a fresh start, and the
    /// cells that wanted it start again after it.
    deferred: Cell<Option<Key>>,
    /// Bytes of text in `results`.
    result_text: Cell<usize>,
    name_cache: RefCell<HashMap<String, Option<Rc<Expr>>>>,
}

const MAX_DEPTH: u32 = 96;

/// The stack's allowance for one evaluation, counted instead of measured so that every build gives
/// the same answer: a step into an operand weighs 1 (a name, a call on a value, a row of operators 2),
/// a worksheet function [`CALL_WEIGHT`], a cell worked out on demand [`CELL_WEIGHT`]. Chosen so that
/// the heaviest path fits a 2 MiB stack in a debug build with half a megabyte to spare, while 64
/// functions inside each other (the spreadsheet's own limit) and a LAMBDA calling itself
/// [`MAX_DEPTH`] times still fit.
const MAX_WEIGHT: u32 = 1200;
const CALL_WEIGHT: u32 = 5;
const CELL_WEIGHT: u32 = 3;

/// The most steps one cell's formula may take: names or LAMBDAs that use each other twice double the
/// work at every level, and would never end.
const MAX_STEPS: u32 = 5_000_000;

/// The most bytes of text one pass keeps as results.
const MAX_RESULT_TEXT: usize = 512 << 20;

impl<'a> Ctx<'a> {
    pub fn new(sheets: &'a [Sheet], names: &'a [DefinedName], date1904: bool, pending: HashMap<Key, Rc<Expr>>) -> Ctx<'a> {
        set_coercion_date1904(date1904);
        let sheet_ix = sheets.iter().enumerate().map(|(i, s)| (s.name.to_lowercase(), i)).collect();
        let extent = sheets
            .iter()
            .map(|s| {
                let last_row = *s.rows.keys().next_back()?;
                let last_col = s.rows.values().filter_map(|r| r.cells.keys().next_back().copied()).max()?;
                Some((last_row, last_col))
            })
            .collect();
        Ctx {
            sheets,
            names,
            date1904,
            sheet_ix,
            extent,
            results: RefCell::new(HashMap::new()),
            spills: RefCell::new(HashMap::new()),
            pending,
            in_progress: RefCell::new(HashSet::new()),
            unsupported: Cell::new(false),
            depth: Cell::new(0),
            weight: Cell::new(0),
            steps: Cell::new(0),
            open: RefCell::new(Vec::new()),
            deferred: Cell::new(None),
            result_text: Cell::new(0),
            name_cache: RefCell::new(HashMap::new()),
        }
    }

    pub fn sheet_index(&self, name: &str) -> Option<usize> {
        self.sheet_ix.get(&name.to_lowercase()).copied()
    }

    fn sheet_of(&self, sheet: &Option<String>, f: &Frame) -> Option<usize> {
        match sheet {
            None => Some(f.sheet),
            Some(n) => self.sheet_index(n),
        }
    }

    /// Marks this cell's formula as using something we do not have (an unknown function or name).
    pub fn mark_unsupported(&self) {
        self.unsupported.set(true);
    }

    /// The value of a cell as this pass sees it.
    pub fn value_at(&self, k: Key) -> Value {
        if let Some(v) = self.results.borrow().get(&k) {
            return cell_to_value(v);
        }
        if let Some(e) = self.pending.get(&k).cloned() {
            if self.deferred.get().is_some() {
                return Value::Blank;
            }
            if !self.in_progress.borrow().contains(&k) {
                self.work_out(k, &e);
                if let Some(v) = self.results.borrow().get(&k) {
                    return cell_to_value(v);
                }
            }
        }
        match self.sheets.get(k.0).and_then(|s| s.cell(k.1, k.2)) {
            Some(c) => cell_to_value(&c.value),
            None => Value::Blank,
        }
    }

    /// Works out one formula cell into `results` (and `spills`). Cells it reads on demand (through
    /// INDIRECT or OFFSET) are worked out inside it while there is room; a longer chain goes on from
    /// the cell where the room ended, and comes back.
    pub fn compute(&self, k: Key, e: &Expr) {
        if self.work_out(k, e) {
            return;
        }
        let mut chain = vec![k];
        while let Some(&k) = chain.last() {
            match self.deferred.take() {
                Some(d) => {
                    self.in_progress.borrow_mut().insert(k);
                    chain.push(d);
                }
                None => {
                    chain.pop();
                    continue;
                }
            }
            while let Some(&k) = chain.last() {
                let e = self.pending.get(&k).cloned();
                if !e.map_or(true, |e| self.work_out(k, &e)) {
                    break;
                }
                chain.pop();
            }
        }
    }

    /// One try at a cell: `false` when something it reads was deferred (nothing is kept then).
    fn work_out(&self, k: Key, e: &Expr) -> bool {
        self.in_progress.borrow_mut().insert(k);
        self.open.borrow_mut().push(k);
        let unsupported = self.unsupported.replace(false);
        let depth = self.depth.replace(0);
        let steps = self.steps.replace(0);
        let weight = self.weight.get();
        self.weight.set(weight + CELL_WEIGHT);
        let f = Frame::at(k.0, k.1, k.2);
        let v = self.eval_top(e, &f);
        let unsup = self.unsupported.replace(unsupported);
        if self.deferred.get().is_none() {
            let old = if unsup { self.sheets.get(k.0).and_then(|s| s.cell(k.1, k.2)).map(|c| c.value.clone()).filter(|v| !v.is_empty()) } else { None };
            let cv = old.unwrap_or_else(|| {
                let (cv, spill) = self.finish(v, &f);
                if let Some(a) = spill.filter(|_| self.deferred.get().is_none()) {
                    self.spills.borrow_mut().insert(k, a);
                }
                cv
            });
            if self.deferred.get().is_none() {
                self.keep(k, cv);
            }
        }
        self.weight.set(weight);
        self.steps.set(steps);
        self.depth.set(depth);
        self.open.borrow_mut().pop();
        self.in_progress.borrow_mut().remove(&k);
        self.deferred.get().is_none()
    }

    fn keep(&self, k: Key, mut cv: CellValue) {
        if let CellValue::Text(s) = &cv {
            let total = self.result_text.get() + s.len();
            if total > MAX_RESULT_TEXT {
                cv = CellValue::Error(ErrKind::Num.text().into());
            } else {
                self.result_text.set(total);
            }
        }
        self.results.borrow_mut().insert(k, cv);
    }

    /// Takes `w` of the stack's allowance for a step inside; `None` when it is used up. Then a cell
    /// that was being read on demand is deferred, and only a formula that is too deep all by itself
    /// answers `#NUM!`.
    fn enter(&self, w: u32) -> Option<u32> {
        if self.deferred.get().is_some() {
            return None;
        }
        let steps = self.steps.get().saturating_add(1);
        self.steps.set(steps);
        let before = self.weight.get();
        if steps > MAX_STEPS {
            return None;
        }
        if before + w > MAX_WEIGHT {
            let open = self.open.borrow();
            if open.len() > 1 {
                self.deferred.set(open.last().copied());
            }
            return None;
        }
        self.weight.set(before + w);
        Some(before)
    }

    /// A formula's final value as a cell value (plus the whole array when it spills).
    pub fn finish(&self, v: Value, f: &Frame) -> (CellValue, Option<Rc<Array>>) {
        match v {
            Value::Ref(a) if a.range.is_single() => (value_to_cell(&self.value_at((a.sheet, a.range.r1, a.range.c1))), None),
            Value::Ref(a) => (value_to_cell(&self.implicit(&a, f)), None),
            Value::Array(arr) => {
                let first = value_to_cell(arr.data.first().unwrap_or(&Value::Err(ErrKind::Calc)));
                if arr.rows * arr.cols > 1 {
                    (first, Some(arr))
                } else {
                    (first, None)
                }
            }
            other => (value_to_cell(&other), None),
        }
    }

    /// Evaluates a formula's root; a final `+`/`-` whose result is a rounding crumb of its
    /// operands (`=0.3-0.2-0.1`) answers 0, as the spreadsheet does.
    pub fn eval_top(&self, e: &Expr, f: &Frame) -> Value {
        let sum = match e {
            Expr::Bin(op, l, r) => Some((op, l, &[][..], &**r)),
            Expr::Row(first, steps) => match steps.split_last() {
                Some((Step::Bin(op, r), before)) => Some((op, first, before, r)),
                _ => None,
            },
            _ => None,
        };
        if let Some((op @ (BinOp::Add | BinOp::Sub), first, before, r)) = sum {
            let mut a = self.eval(first, f);
            for s in before {
                a = self.step(s, a, f);
            }
            let b = self.eval(r, f);
            let (sa, sb) = (self.scalar(a.clone(), f), self.scalar(b.clone(), f));
            let v = self.binary(*op, a, b);
            if let (Value::Num(x), Ok(x1), Ok(x2)) = (&v, to_num(&sa), to_num(&sb)) {
                if !matches!(sa, Value::Array(_)) && !matches!(sb, Value::Array(_)) && *x != 0.0 && x.abs() < x1.abs().max(x2.abs()) * 2f64.powi(-49) {
                    return Value::Num(0.0);
                }
            }
            return v;
        }
        self.eval(e, f)
    }

    /// The frames of this and of what it calls lie on the stack once for every level of a formula, so
    /// each kind of node has a function of its own.
    pub fn eval(&self, e: &Expr, f: &Frame) -> Value {
        let w = match e {
            Expr::Call(..) => CALL_WEIGHT,
            Expr::CallExpr(..) | Expr::Name { .. } | Expr::Row(..) => 2,
            Expr::Neg(_) | Expr::Plus(_) | Expr::Percent(_) | Expr::At(_) | Expr::Bin(..) | Expr::Range(..) | Expr::Isect(..) | Expr::Array(_) => 1,
            _ => return self.leaf(e, f),
        };
        let Some(before) = self.enter(w) else { return Value::Err(ErrKind::Num) };
        let v = match e {
            Expr::Name { sheet, name } => self.eval_name(sheet.as_deref(), name, f),
            Expr::Call(name, args) => self.call(name, args, f),
            Expr::Bin(op, l, r) => self.operator(*op, l, r, f),
            Expr::Row(first, steps) => self.row(first, steps, f),
            Expr::Plus(x) => self.eval(x, f),
            _ => self.other(e, f),
        };
        self.weight.set(before);
        v
    }

    #[inline(never)]
    fn leaf(&self, e: &Expr, f: &Frame) -> Value {
        match e {
            Expr::Num(n) => Value::Num(*n),
            Expr::Str(s) => Value::Text(s.clone()),
            Expr::Bool(b) => Value::Bool(*b),
            Expr::Err(k) => Value::Err(*k),
            Expr::Missing => Value::Blank,
            Expr::Ref { sheet, range } => match self.sheet_of(sheet, f) {
                Some(s) => Value::Ref(Area { sheet: s, range: *range }),
                None => Value::Err(ErrKind::Ref),
            },
            _ => Value::Err(ErrKind::Ref),
        }
    }

    #[inline(never)]
    fn operator(&self, op: BinOp, l: &Expr, r: &Expr, f: &Frame) -> Value {
        let a = self.eval(l, f);
        let b = self.eval(r, f);
        self.binary(op, a, b)
    }

    /// Operators one after the other, however many, in a loop.
    #[inline(never)]
    fn row(&self, first: &Expr, steps: &[Step], f: &Frame) -> Value {
        let mut v = self.eval(first, f);
        for s in steps {
            v = self.step(s, v, f);
        }
        v
    }

    #[inline(never)]
    fn other(&self, e: &Expr, f: &Frame) -> Value {
        match e {
            Expr::Array(rows) => self.constant(rows, f),
            Expr::Neg(x) => self.negated(x, f),
            Expr::At(x) => self.single(x, f),
            Expr::Percent(x) => self.percent(self.eval(x, f)),
            Expr::Range(l, r) => span(self.eval(l, f), self.eval(r, f)),
            Expr::Isect(l, r) => overlap(self.eval(l, f), self.eval(r, f)),
            Expr::CallExpr(callee, args) => self.call_on(self.eval(callee, f), args, f),
            _ => Value::Err(ErrKind::Value),
        }
    }

    /// One operator (or `%`, or a call on a value) whose left side is worked out.
    fn step(&self, s: &Step, a: Value, f: &Frame) -> Value {
        match s {
            Step::Bin(op, r) => {
                let b = self.eval(r, f);
                self.binary(*op, a, b)
            }
            Step::Percent => self.percent(a),
            Step::Range(r) => span(a, self.eval(r, f)),
            Step::Isect(r) => overlap(a, self.eval(r, f)),
            Step::Call(args) => self.call_on(a, args, f),
        }
    }

    #[inline(never)]
    fn percent(&self, a: Value) -> Value {
        self.lift(vec![a], &|a| match to_num(&a[0]) {
            Ok(n) => Value::Num(n / 100.0),
            Err(e) => Value::Err(e),
        })
    }

    #[inline(never)]
    fn call_on(&self, callee: Value, args: &[Expr], f: &Frame) -> Value {
        let vals: Vec<Value> = args.iter().map(|x| self.eval(x, f)).collect();
        self.call_value(&callee, vals, f)
    }

    #[inline(never)]
    fn constant(&self, rows: &[Vec<Expr>], f: &Frame) -> Value {
        let c = rows.first().map(|x| x.len()).unwrap_or(0);
        let data = rows.iter().flatten().map(|x| self.eval(x, f)).collect();
        Value::Array(Rc::new(Array::new(rows.len(), c, data)))
    }

    #[inline(never)]
    fn negated(&self, x: &Expr, f: &Frame) -> Value {
        let v = self.eval(x, f);
        self.lift(vec![v], &|a| match to_num(&a[0]) {
            Ok(n) => Value::Num(-n),
            Err(e) => Value::Err(e),
        })
    }

    #[inline(never)]
    fn single(&self, x: &Expr, f: &Frame) -> Value {
        match self.eval(x, f) {
            Value::Ref(a) if !a.range.is_single() => self.implicit(&a, f),
            Value::Array(arr) => arr.data.first().cloned().unwrap_or(Value::Err(ErrKind::Calc)),
            v => v,
        }
    }

    fn find_name(&self, sheet: Option<usize>, name: &str, f: &Frame) -> Option<&'a DefinedName> {
        let want = |d: &&DefinedName| d.name.eq_ignore_ascii_case(name);
        match sheet {
            Some(s) => self.names.iter().filter(want).find(|d| d.local_sheet == Some(s)).or_else(|| self.names.iter().filter(want).find(|d| d.local_sheet.is_none())),
            None => self.names.iter().filter(want).find(|d| d.local_sheet == Some(f.sheet)).or_else(|| self.names.iter().filter(want).find(|d| d.local_sheet.is_none())),
        }
    }

    fn name_expr(&self, d: &DefinedName) -> Option<Rc<Expr>> {
        let key = format!("{:?}|{}", d.local_sheet, d.name.to_ascii_uppercase());
        if let Some(e) = self.name_cache.borrow().get(&key) {
            return e.clone();
        }
        let e = parse_formula(&d.value).ok().map(Rc::new);
        self.name_cache.borrow_mut().insert(key, e.clone());
        e
    }

    fn eval_name(&self, sheet: Option<&str>, name: &str, f: &Frame) -> Value {
        if sheet.is_none() {
            if let Some(v) = f.var(name) {
                return v;
            }
        }
        let sheet_ix = match sheet {
            Some(s) => match self.sheet_index(s) {
                Some(i) => Some(i),
                None => return Value::Err(ErrKind::Ref),
            },
            None => None,
        };
        let Some(d) = self.find_name(sheet_ix, name, f) else {
            self.mark_unsupported();
            return Value::Err(ErrKind::Name);
        };
        let Some(e) = self.name_expr(d) else {
            self.mark_unsupported();
            return Value::Err(ErrKind::Name);
        };
        if self.depth.get() > MAX_DEPTH {
            return Value::Err(ErrKind::Name);
        }
        self.depth.set(self.depth.get() + 1);
        let v = self.eval(&e, &Frame { vars: None, ..f.clone() });
        self.depth.set(self.depth.get() - 1);
        v
    }

    fn call(&self, name: &str, args: &[Expr], f: &Frame) -> Value {
        if let Some(v @ Value::Lambda(_)) = f.var(name) {
            self.weight.set(self.weight.get() - CALL_WEIGHT + 2);
            let vals: Vec<Value> = args.iter().map(|a| self.eval(a, f)).collect();
            return self.call_value(&v, vals, f);
        }
        if let Some(v) = super::fns::call(self, name, args, f) {
            return v;
        }
        // A defined name holding a LAMBDA.
        if let Some(d) = self.find_name(None, name, f) {
            if let Some(e) = self.name_expr(d) {
                self.weight.set(self.weight.get() - CALL_WEIGHT + 2);
                let callee = self.eval(&e, &Frame { vars: None, ..f.clone() });
                if matches!(callee, Value::Lambda(_)) {
                    let vals: Vec<Value> = args.iter().map(|a| self.eval(a, f)).collect();
                    return self.call_value(&callee, vals, f);
                }
            }
        }
        self.mark_unsupported();
        Value::Err(ErrKind::Name)
    }

    /// Calls a LAMBDA value with argument values.
    pub fn call_value(&self, callee: &Value, args: Vec<Value>, f: &Frame) -> Value {
        let Value::Lambda(l) = callee else {
            return match callee {
                Value::Err(e) => Value::Err(*e),
                _ => Value::Err(ErrKind::Value),
            };
        };
        if args.len() > l.params.len() {
            return Value::Err(ErrKind::Value);
        }
        if self.depth.get() > MAX_DEPTH {
            return Value::Err(ErrKind::Num);
        }
        let mut scope = l.scope.clone();
        let mut it = args.into_iter();
        for p in &l.params {
            let v = it.next().unwrap_or(Value::Blank);
            scope = Some(Rc::new(Scope { name: p.clone(), value: v, parent: scope }));
        }
        self.depth.set(self.depth.get() + 1);
        let v = self.eval(&l.body, &Frame { vars: scope, ..f.clone() });
        self.depth.set(self.depth.get() - 1);
        v
    }

    /// Implicit intersection: the cell of a one-column range on the formula's row, or of a one-row
    /// range in its column; `#VALUE!` otherwise.
    pub fn implicit(&self, a: &Area, f: &Frame) -> Value {
        let r = a.range;
        if r.is_single() {
            return self.value_at((a.sheet, r.r1, r.c1));
        }
        if r.c1 == r.c2 && f.row >= r.r1 && f.row <= r.r2 {
            return self.value_at((a.sheet, f.row, r.c1));
        }
        if r.r1 == r.r2 && f.col >= r.c1 && f.col <= r.c2 {
            return self.value_at((a.sheet, r.r1, f.col));
        }
        Value::Err(ErrKind::Value)
    }

    /// A value made scalar: a one-cell reference read, a larger one intersected, an array's first
    /// element.
    pub fn scalar(&self, v: Value, f: &Frame) -> Value {
        match v {
            Value::Ref(a) => self.implicit(&a, f),
            Value::Array(arr) => arr.data.first().cloned().unwrap_or(Value::Err(ErrKind::Calc)),
            other => other,
        }
    }

    /// How many rows and columns these values, used side by side, have to be read for. A range that
    /// runs to the edge of the sheet, or has more cells than an array may hold, counts only as far as
    /// its sheet is used (never below one row and column); all the others count whole.
    pub fn reach<'v>(&self, vals: impl Iterator<Item = &'v Value>) -> Reach {
        let mut out = Reach { rows: 1, cols: 1 };
        for v in vals {
            let (rows, cols) = match v {
                Value::Array(a) => (a.rows as u64, a.cols as u64),
                Value::Ref(a) => {
                    let r = a.range;
                    let (mr, mc) = self.extent.get(a.sheet).copied().flatten().unwrap_or((0, 0));
                    let (cut_rows, cut_cols) = cuts(&r);
                    (
                        if cut_rows { (mr.min(r.r2).saturating_sub(r.r1)) as u64 + 1 } else { r.rows() },
                        if cut_cols { (mc.min(r.c2).saturating_sub(r.c1)) as u64 + 1 } else { r.cols() },
                    )
                }
                _ => (1, 1),
            };
            out.rows = out.rows.max(rows);
            out.cols = out.cols.max(cols);
        }
        out
    }

    /// [`Ctx::reach`] for values that must have one shape: references of different sizes are
    /// `#VALUE!`, whatever part of them the sheet uses.
    pub fn reach_same<'v>(&self, vals: impl Iterator<Item = &'v Value> + Clone) -> Result<Reach, ErrKind> {
        let mut size = None;
        for v in vals.clone() {
            if let Value::Ref(a) = v {
                let here = (a.range.rows(), a.range.cols());
                if *size.get_or_insert(here) != here {
                    return Err(ErrKind::Value);
                }
            }
        }
        Ok(self.reach(vals))
    }

    /// Any value as a rectangle of plain values (`#NUM!` when it is too large to hold).
    pub fn array(&self, v: &Value) -> Result<Rc<Array>, ErrKind> {
        self.array_in(v, self.reach(std::iter::once(v)))
    }

    /// [`Ctx::array`] read together with others (see [`Ctx::reach`]).
    pub fn array_in(&self, v: &Value, reach: Reach) -> Result<Rc<Array>, ErrKind> {
        Ok(match v {
            Value::Array(a) => a.clone(),
            Value::Ref(a) => {
                let mut r = a.range;
                let (cut_rows, cut_cols) = cuts(&r);
                if cut_rows {
                    r.r2 = r.r2.min(r.r1.saturating_add((reach.rows - 1).min(MAX_ROWS as u64) as u32));
                }
                if cut_cols {
                    r.c2 = r.c2.min(r.c1.saturating_add((reach.cols - 1).min(MAX_COLS as u64) as u32));
                }
                let cells = (r.rows() * r.cols()) as usize;
                room(cells, 0)?;
                let mut data = Vec::with_capacity(cells);
                let mut text = 0;
                for row in r.r1..=r.r2 {
                    for col in r.c1..=r.c2 {
                        let v = self.value_at((a.sheet, row, col));
                        text += v.text_len();
                        data.push(v);
                    }
                    room(cells, text)?;
                }
                Rc::new(Array::new(r.rows() as usize, r.cols() as usize, data))
            }
            Value::Lambda(_) => Rc::new(Array::scalar(Value::Err(ErrKind::Calc))),
            other => Rc::new(Array::scalar(other.clone())),
        })
    }

    /// Every plain value inside: a reference's stored cells (`false`: from a range), an array's
    /// elements (`false`), or the value itself (`true`: given directly).
    pub fn each(&self, v: &Value, g: &mut dyn FnMut(&Value, bool)) {
        match v {
            Value::Ref(a) => {
                let r = a.range;
                let Some(sh) = self.sheets.get(a.sheet) else { return };
                for (&row, rr) in sh.rows.range(r.r1..=r.r2) {
                    for (&col, _) in rr.cells.range(r.c1..=r.c2) {
                        let x = self.value_at((a.sheet, row, col));
                        g(&x, false);
                    }
                }
            }
            Value::Array(arr) => {
                for x in &arr.data {
                    g(x, false);
                }
            }
            Value::Lambda(_) => g(&Value::Err(ErrKind::Calc), true),
            other => g(other, true),
        }
    }

    /// Applies a scalar function over its arguments; when any is an array or a range of more
    /// than one cell the function runs element by element (broadcasting single rows/columns) and
    /// answers an array.
    pub fn lift(&self, vals: Vec<Value>, func: &dyn Fn(&[Value]) -> Value) -> Value {
        let mut vals = vals;
        let mut ranges = false;
        for v in &mut vals {
            if let Value::Ref(a) = v {
                if a.range.is_single() {
                    *v = self.value_at((a.sheet, a.range.r1, a.range.c1));
                } else {
                    ranges = true;
                }
            }
        }
        if ranges {
            let reach = self.reach(vals.iter());
            for v in &mut vals {
                if let Value::Ref(_) = v {
                    *v = match self.array_in(v, reach) {
                        Ok(a) => Value::Array(a),
                        Err(e) => return Value::Err(e),
                    };
                }
            }
        }
        let (mut rows, mut cols, mut any) = (1usize, 1usize, false);
        for v in &vals {
            if let Value::Array(a) = v {
                any = true;
                rows = rows.max(a.rows);
                cols = cols.max(a.cols);
            }
        }
        if !any {
            return func(&vals);
        }
        let cells = rows.saturating_mul(cols);
        if let Err(e) = room(cells, 0) {
            return Value::Err(e);
        }
        let mut data = Vec::with_capacity(cells);
        let mut text = 0;
        let mut buf = vec![Value::Blank; vals.len()];
        for i in 0..rows {
            for j in 0..cols {
                for (k, v) in vals.iter().enumerate() {
                    buf[k] = match v {
                        Value::Array(a) => a.broadcast(i, j),
                        s => s.clone(),
                    };
                }
                let v = match func(&buf) {
                    Value::Array(a) => a.data.first().cloned().unwrap_or(Value::Err(ErrKind::Calc)),
                    Value::Ref(a) => self.value_at((a.sheet, a.range.r1, a.range.c1)),
                    x => x,
                };
                let more = v.text_len();
                data.push(v);
                if more > 0 {
                    text += more;
                    if let Err(e) = room(cells, text) {
                        return Value::Err(e);
                    }
                }
            }
        }
        Value::Array(Rc::new(Array::new(rows, cols, data)))
    }

    /// A binary operator over two values (arrays element by element).
    pub fn binary(&self, op: BinOp, a: Value, b: Value) -> Value {
        self.lift(vec![a, b], &|v| scalar_bin(op, &v[0], &v[1]))
    }

    // ----- argument helpers for the functions -----

    pub fn ev(&self, e: &Expr, f: &Frame) -> Value {
        self.eval(e, f)
    }

    pub fn ev_s(&self, e: &Expr, f: &Frame) -> Value {
        let v = self.eval(e, f);
        self.scalar(v, f)
    }

    pub fn num(&self, e: &Expr, f: &Frame) -> Result<f64, ErrKind> {
        to_num(&self.ev_s(e, f))
    }

    pub fn num_or(&self, a: &[Expr], i: usize, d: f64, f: &Frame) -> Result<f64, ErrKind> {
        match a.get(i) {
            None => Ok(d),
            Some(e) => self.num(e, f),
        }
    }

    /// A numeric argument whose absence or emptiness both mean the default (the newer functions).
    pub fn num_def(&self, a: &[Expr], i: usize, d: f64, f: &Frame) -> Result<f64, ErrKind> {
        match a.get(i) {
            None | Some(Expr::Missing) => Ok(d),
            Some(e) => self.num(e, f),
        }
    }

    pub fn text(&self, e: &Expr, f: &Frame) -> Result<String, ErrKind> {
        to_text(&self.ev_s(e, f))
    }

    pub fn boolean(&self, e: &Expr, f: &Frame) -> Result<bool, ErrKind> {
        to_bool(&self.ev_s(e, f))
    }

    pub fn bool_or(&self, a: &[Expr], i: usize, d: bool, f: &Frame) -> Result<bool, ErrKind> {
        match a.get(i) {
            None => Ok(d),
            Some(e) => self.boolean(e, f),
        }
    }
}

/// How far ranges are read when they are used side by side (see [`Ctx::reach`]).
#[derive(Debug, Clone, Copy)]
pub struct Reach {
    rows: u64,
    cols: u64,
}

/// Whether a range's rows and columns are read only as far as the sheet is used.
fn cuts(r: &CellRange) -> (bool, bool) {
    let huge = r.rows() * r.cols() > MAX_CELLS as u64;
    (huge || r.r2 == MAX_ROWS - 1, huge || r.c2 == MAX_COLS - 1)
}

/// `a:b`: the smallest range holding both references.
fn span(a: Value, b: Value) -> Value {
    match (a, b) {
        (Value::Ref(a), Value::Ref(b)) if a.sheet == b.sheet => Value::Ref(Area { sheet: a.sheet, range: a.range.union(&b.range) }),
        (Value::Err(e), _) | (_, Value::Err(e)) => Value::Err(e),
        _ => Value::Err(ErrKind::Value),
    }
}

/// `a b`: the cells two references share.
fn overlap(a: Value, b: Value) -> Value {
    match (a, b) {
        (Value::Ref(a), Value::Ref(b)) if a.sheet == b.sheet && a.range.intersects(&b.range) => {
            let (x, y) = (a.range, b.range);
            Value::Ref(Area { sheet: a.sheet, range: CellRange::new(x.r1.max(y.r1), x.c1.max(y.c1), x.r2.min(y.r2), x.c2.min(y.c2)) })
        }
        (Value::Err(e), _) | (_, Value::Err(e)) => Value::Err(e),
        (Value::Ref(_), Value::Ref(_)) => Value::Err(ErrKind::Null),
        _ => Value::Err(ErrKind::Value),
    }
}

/// One binary operator on two plain values.
pub fn scalar_bin(op: BinOp, a: &Value, b: &Value) -> Value {
    let arith = |f: &dyn Fn(f64, f64) -> Result<f64, ErrKind>| -> Value {
        let x = match to_num(a) {
            Ok(x) => x,
            Err(e) => return Value::Err(e),
        };
        let y = match to_num(b) {
            Ok(y) => y,
            Err(e) => return Value::Err(e),
        };
        match f(x, y) {
            Ok(r) if r.is_finite() => Value::Num(r),
            Ok(_) => Value::Err(ErrKind::Num),
            Err(e) => Value::Err(e),
        }
    };
    match op {
        BinOp::Add => arith(&|x, y| Ok(x + y)),
        BinOp::Sub => arith(&|x, y| Ok(x - y)),
        BinOp::Mul => arith(&|x, y| Ok(x * y)),
        BinOp::Div => arith(&|x, y| if y == 0.0 { Err(ErrKind::Div0) } else { Ok(x / y) }),
        BinOp::Pow => arith(&power),
        BinOp::Concat => match (to_text(a), to_text(b)) {
            // Four bytes are the most one character takes.
            (Ok(x), Ok(y)) if x.len() + y.len() > MAX_TEXT && (x.len() + y.len() > 4 * MAX_TEXT || x.chars().count() + y.chars().count() > MAX_TEXT) => Value::Err(ErrKind::Value),
            (Ok(x), Ok(y)) => Value::Text(x + &y),
            (Err(e), _) | (_, Err(e)) => Value::Err(e),
        },
        _ => match compare(a, b) {
            Err(e) => Value::Err(e),
            Ok(o) => Value::Bool(match op {
                BinOp::Eq => o.is_eq(),
                BinOp::Ne => o.is_ne(),
                BinOp::Lt => o.is_lt(),
                BinOp::Le => o.is_le(),
                BinOp::Gt => o.is_gt(),
                _ => o.is_ge(),
            }),
        },
    }
}

/// `x ^ y` with the spreadsheet's errors: 0^0 and roots of negatives are `#NUM!`, 0^-n `#DIV/0!`.
pub fn power(x: f64, y: f64) -> Result<f64, ErrKind> {
    if x == 0.0 && y == 0.0 {
        return Err(ErrKind::Num);
    }
    if x == 0.0 && y < 0.0 {
        return Err(ErrKind::Div0);
    }
    let r = x.powf(y);
    if r.is_nan() {
        Err(ErrKind::Num)
    } else {
        Ok(r)
    }
}
