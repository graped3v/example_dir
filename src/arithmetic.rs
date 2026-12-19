//! Arithmetic-safety findings re-created from the crate corpus.
//!
//! Rule targets: `rust-unchecked-arithmetic` (LOW),
//! `rust-silenced-checked-arithmetic` (MEDIUM), `rust-division-by-zero` (LOW),
//! `rust-lossy-int-cast` (LOW), `rust-integer-division-rounding` (LOW),
//! `rust-float-equality` (LOW), `rust-string-slice-panic` (LOW),
//! `rust-unbounded-recursion` (LOW), `rust-tautological-assert` (MEDIUM).

/// `rust-unchecked-arithmetic`: money-like values added without a checked form,
/// so release builds wrap silently on overflow.
pub fn deposit(balance: u64, amount: u64) -> u64 {
    balance + amount
}

/// `rust-silenced-checked-arithmetic`: the overflow error is thrown away with
/// `unwrap_or`, silently replacing it with a default.
pub fn add_fee(total: u64, fee: u64) -> u64 {
    total.checked_add(fee).unwrap_or(0)
}

/// `rust-division-by-zero`: divides by an unguarded divisor.
pub fn average(total: u64, count: u64) -> u64 {
    total / count
}

/// `rust-lossy-int-cast`: `as u8` silently truncates a wide integer.
pub fn to_byte(value: u64) -> u8 {
    value as u8
}

/// `rust-integer-division-rounding`: division before multiplication truncates
/// toward zero, introducing rounding error in financial math.
pub fn scale(value: u64, numerator: u64, denominator: u64) -> u64 {
    value / denominator * numerator
}

/// `rust-float-equality`: comparing floats with `==` is unreliable.
pub fn is_expected_ratio(ratio: f64) -> bool {
    ratio == 0.5
}

/// `rust-string-slice-panic`: byte-slicing a `str` panics on a non-char boundary.
pub fn prefix(s: &str, n: usize) -> &str {
    &s[..n]
}

/// `rust-unbounded-recursion`: a recursive parser with no depth budget.
pub fn parse_expr(input: &str) -> u32 {
    if input.is_empty() {
        return 0;
    }
    parse_expr(&input[1..]) + 1
}

/// `rust-tautological-assert`: verifies nothing (compares a value with itself).
pub fn verify(x: u32) -> bool {
    assert_eq!(x, x);
    true
}
