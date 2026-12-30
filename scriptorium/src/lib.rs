//! Scriptorium: our own word processor (Scroll), spreadsheet (Ledger), slides (Stage) and PDF editor
//! (Folio), with an AI chat beside every page. Everything here is ours - Rust's standard library and
//! nothing else. Rust thinks (files, documents, layout, formulas) and hands the host a display list;
//! the host's canvas only paints it. Every action is a command on the bus, and the AI's door
//! (`describe`, `read`, `do`, `shot`) works over the same commands.
//!
//! This crate holds nothing of any host: the MemoryCore Castle and the Alice Keep each reach it through
//! their own thin host edge.

pub mod folio;
pub mod ground;
pub mod ledger;
pub mod scroll;
pub mod stage;

/// Runs a test on a thread with the 2 MiB stack a host opens documents on: a walk that goes too deep
/// ends the whole process there, however large the test runner's own stack is.
#[cfg(test)]
pub(crate) fn small_stack<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    let t = std::thread::Builder::new().stack_size(2 * 1024 * 1024).spawn(f).expect("a thread");
    match t.join() {
        Ok(v) => v,
        Err(e) => std::panic::resume_unwind(e),
    }
}
