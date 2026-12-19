//! FFI-surface findings re-created from the crate corpus.
//!
//! Rule targets: `rust-extern-c` (INFO), `rust-public-unsafe-fn` (INFO),
//! `rust-unsafe-fn-no-safety-doc` (LOW),
//! `rust-unsafe-without-safety-comment` (LOW).

#[link(name = "c")]
extern "C" {
    fn c_memcpy(dst: *mut u8, src: *const u8, n: usize) -> *mut u8;
    fn c_strlen(s: *const u8) -> usize;
}

/// A public `unsafe fn` crossing the FFI boundary with no `# Safety` section.
pub unsafe fn call_c_memcpy(dst: *mut u8, src: *const u8, n: usize) -> *mut u8 {
    c_memcpy(dst, src, n)
}

/// Another undocumented public unsafe function.
pub unsafe fn call_c_strlen(s: *const u8) -> usize {
    c_strlen(s)
}
