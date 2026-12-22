//! Quality / verification-smell findings re-created from the crate corpus.
//!
//! Rule targets: `rust-unchecked-utf8` (HIGH), `rust-safety-lint-allow` (LOW).

/// `rust-unchecked-utf8`: trusting the caller's bytes as valid UTF-8; invalid
/// input is undefined behavior.
pub unsafe fn bytes_to_str_unchecked(bytes: &[u8]) -> &str {
    std::str::from_utf8_unchecked(bytes)
}

/// `rust-safety-lint-allow`: silencing the integer-arithmetic lint instead of
/// fixing the wrapping arithmetic.
#[allow(clippy::integer_arithmetic)]
pub fn add_raw(a: u64, b: u64) -> u64 {
    a + b
}

/// `rust-safety-lint-allow`: silencing the unaligned-references lint.
#[allow(unaligned_references)]
pub fn read_packed_pointer(p: *const u32) -> u32 {
    unsafe { *p }
}
