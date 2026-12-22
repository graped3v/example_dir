//! Panic / error-handling findings re-created from the crate corpus.
//!
//! Rule targets: `rust-unwrap-panic` (INFO), `rust-panic-macro` (LOW),
//! `rust-todo-unimplemented` (MEDIUM), `rust-ignored-result` (MEDIUM),
//! `rust-debug-assert` (INFO), `rust-panic-in-drop` (MEDIUM),
//! `rust-panic-in-result-fn` (MEDIUM).

/// `rust-panic-in-result-fn` + `rust-unwrap-panic`: a `Result`-returning
/// function that unwraps (defeating the error-handling contract).
pub fn parse_config(text: &str) -> Result<u32, std::num::ParseIntError> {
    let value = text.parse::<u32>().unwrap();
    Ok(value)
}

/// `rust-debug-assert`: compiled out of release builds, so it is not a real
/// bounds check.
pub fn checked_index(v: &[u8], i: usize) -> u8 {
    debug_assert!(i < v.len());
    v[i]
}

/// `rust-todo-unimplemented`: unfinished code that panics at runtime.
pub fn unfinished(value: u32) -> u32 {
    todo!()
}

/// `rust-panic-macro`: a `panic!` reachable from input aborts the task.
pub fn really_fail(x: u32) -> u32 {
    if x == 0 {
        panic!("zero is not allowed");
    }
    x
}

/// `rust-ignored-result`: a fallible call whose `Result` is discarded.
pub fn write_twice() {
    let _ = std::fs::write("/tmp/crate_test_a", b"x");
    let _ = std::fs::write("/tmp/crate_test_b", b"y");
}

/// `rust-panic-in-drop`: a panic inside `Drop` aborts the whole process.
pub struct Guard(pub u32);

impl Drop for Guard {
    fn drop(&mut self) {
        if self.0 == 0 {
            panic!("guard dropped with a zero value");
        }
        let _ = self.0.checked_add(1).unwrap();
    }
}
