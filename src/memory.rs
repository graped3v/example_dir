//! `unsafe`-surface findings re-created from the crate corpus.
//!
//! Rule targets: `rust-uninitialized-memory` (HIGH), `rust-unchecked-alloc`
//! (HIGH), `rust-assume-init`, `rust-transmute`, `rust-set-len`,
//! `rust-from-raw-parts`, `rust-get-unchecked`, `rust-static-mut`,
//! `rust-box-from-raw`, `rust-ptr-read`, `rust-ptr-null` (INFO),
//! `rust-mem-zeroed`, `rust-raw-pointer-arith`, `rust-ptr-copy`,
//! `rust-repr-packed`, `rust-target-feature`, `rust-arch-intrinsic`,
//! `rust-unsafe-send-sync`, `rust-unsafe-without-safety-comment`,
//! `rust-unsafe-fn-no-safety-doc`, `rust-public-unsafe-fn` (INFO), `rust-union`.

use std::alloc::Layout;
use std::mem;
use std::ptr;

/// `rust-repr-packed`: removes field padding; references to fields are UB.
#[repr(packed)]
pub struct PackedHeader {
    tag: u8,
    value: u32,
}

/// `rust-union`: manual layout/tag tracking, easy to misinterpret.
pub union RawValue {
    int: u32,
    float: f32,
}

/// `rust-static-mut`: a mutable static shared across threads without sync.
static mut GLOBAL_COUNTER: u64 = 0;

/// `rust-uninitialized-memory`: reading uninitialized memory is UB.
pub fn uninitialized_read() -> u64 {
    #[allow(deprecated)]
    unsafe {
        std::mem::uninitialized::<u64>()
    }
}

/// `rust-assume-init`: assuming initialization that was never performed.
pub fn assume_initialized() -> [u8; 4] {
    let buf = mem::MaybeUninit::<[u8; 4]>::uninit();
    unsafe { buf.assume_init() }
}

/// `rust-transmute`: reinterpreting bytes without a checked conversion.
pub fn transmute_u32(bytes: [u8; 4]) -> u32 {
    unsafe { mem::transmute::<[u8; 4], u32>(bytes) }
}

/// `rust-set-len`: extending a Vec over uninitialized capacity is UB.
pub fn vec_set_len(n: usize) -> Vec<u8> {
    let mut v: Vec<u8> = Vec::with_capacity(n);
    unsafe {
        v.set_len(n);
    }
    v
}

/// `rust-from-raw-parts`: the pointer/length/alignment contract is unchecked.
pub fn slice_from_raw(data: &[u8]) -> &[u8] {
    unsafe { std::slice::from_raw_parts(data.as_ptr(), data.len()) }
}

/// `rust-get-unchecked`: skips bounds checks.
pub fn unchecked_index(v: &[u8], i: usize) -> u8 {
    unsafe { *v.get_unchecked(i) }
}

/// `rust-static-mut`: mutation of a shared mutable static.
pub fn bump_counter() -> u64 {
    unsafe {
        GLOBAL_COUNTER += 1;
        GLOBAL_COUNTER
    }
}

/// `rust-box-from-raw`: freeing a pointer that must have come from `Box::into_raw`.
pub fn box_roundtrip(value: u32) -> u32 {
    let raw = Box::into_raw(Box::new(value));
    unsafe { *Box::from_raw(raw) }
}

/// `rust-ptr-read`: copies bits out of a location without invalidating the source.
pub fn ptr_read_value(p: *const u64) -> u64 {
    unsafe { ptr::read(p) }
}

/// `rust-unchecked-alloc`: unchecked size/alignment can overflow the layout.
pub fn unchecked_layout(size: usize, align: usize) -> Layout {
    unsafe { Layout::from_size_align_unchecked(size, align) }
}

/// `rust-ptr-null`: creating a null pointer.
pub fn null_pointer() -> *const u8 {
    ptr::null()
}

/// `rust-mem-zeroed`: all-zero bits are not valid for every type.
pub fn zeroed_buffer() -> [u8; 16] {
    unsafe { mem::zeroed::<[u8; 16]>() }
}

/// `rust-raw-pointer-arith`: pointer offset can step out of bounds.
pub fn offset_pointer(base: *const u8, n: isize) -> *const u8 {
    unsafe { base.offset(n) }
}

/// `rust-ptr-copy`: raw memory copy that must respect length, alignment and overlap.
pub fn copy_memory(src: *const u8, dst: *mut u8, n: usize) {
    unsafe { ptr::copy(src, dst, n) }
}

/// `rust-unsafe-send-sync`: hand-asserted thread-safety that the type lacks.
pub struct NotThreadSafe {
    cell: *mut u8,
}

unsafe impl Send for NotThreadSafe {}
unsafe impl Sync for NotThreadSafe {}

/// `rust-public-unsafe-fn` (INFO) + `rust-unsafe-fn-no-safety-doc`: a public
/// `unsafe fn` with no `# Safety` documentation.
pub unsafe fn raw_deref(p: *const u32) -> u32 {
    *p
}

/// `rust-target-feature` + `rust-arch-intrinsic`: CPU features enabled and used
/// without a runtime feature-detection guard. Gated to x86_64 so the crate still
/// builds on other architectures; firoscan reads the source regardless of `cfg`.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
pub unsafe fn avx2_add(a: u64, b: u64) -> u64 {
    a.wrapping_add(b)
}

/// `rust-arch-intrinsic`: an unconditional SIMD intrinsic call.
#[cfg(target_arch = "x86_64")]
pub unsafe fn simd_intrinsic() -> std::arch::x86_64::__m256i {
    std::arch::x86_64::_mm256_set1_epi32(7)
}
