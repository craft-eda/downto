//! How much of the stack typing uses for each level of an expression, for a
//! test that keeps a margin: a test that types what the limit accepts on a
//! small stack only fails once nothing is left.
use std::cell::Cell;

thread_local! {
    /// The depth and the stack address of the first and of the deepest call.
    static CALLS: Cell<Option<[(u32, usize); 2]>> = const { Cell::new(None) };
}

/// Take note of a call of `check` at this depth.
pub(super) fn note(depth: u32) {
    let here = 0u8;
    let at = (depth, std::ptr::from_ref(&here).addr());
    let calls = match CALLS.get() {
        Some([first, last]) if depth > last.0 => Some([first, at]),
        None => Some([at, at]),
        kept => kept,
    };
    CALLS.set(calls);
}

/// The bytes for each level between the first and the deepest call that this
/// thread made since the last question, and the depth of the deepest.
pub(crate) fn take() -> Option<(usize, u32)> {
    let [first, last] = CALLS.take()?;
    let levels = last.0.checked_sub(first.0).filter(|n| *n > 0)?;
    Some((first.1.abs_diff(last.1) / levels as usize, last.0))
}
