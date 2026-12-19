//! Concurrency findings re-created from the crate corpus.
//!
//! Rule targets: `rust-lock-order-inversion` (HIGH), `rust-isr-lock-nonmasking`
//! (HIGH), `rust-split-lock-check-then-act` (MEDIUM), `rust-lock-take-restore`
//! (MEDIUM), `rust-mutex-lock-unwrap` (LOW), `rust-atomic-relaxed` (LOW),
//! `rust-blocking-in-async` (LOW).

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

static LOCK_A: Mutex<u32> = Mutex::new(0);
static LOCK_B: Mutex<u32> = Mutex::new(0);
static SLOT: Mutex<Option<u32>> = Mutex::new(None);
static FLAG: AtomicU64 = AtomicU64::new(0);

/// Acquires A then B.
pub fn lock_order_ab() -> u32 {
    let a = LOCK_A.lock().unwrap();
    let b = LOCK_B.lock().unwrap();
    *a + *b
}

/// `rust-lock-order-inversion`: acquires B then A — the opposite order (ABBA).
pub fn lock_order_ba() -> u32 {
    let b = LOCK_B.lock().unwrap();
    let a = LOCK_A.lock().unwrap();
    *a + *b
}

/// `rust-split-lock-check-then-act`: the same lock is acquired twice, so the
/// read-modify-write is not atomic.
pub fn split_section() -> u32 {
    let first = LOCK_A.lock().unwrap();
    let seen = *first;
    drop(first);
    let second = LOCK_A.lock().unwrap();
    let current = *second;
    drop(second);
    seen + current
}

/// `rust-lock-take-restore`: a value is taken and later restored, opening a race
/// window for a concurrent destroyer.
pub fn take_then_restore() -> Option<u32> {
    let taken = SLOT.lock().unwrap().take();
    *SLOT.lock().unwrap() = Some(42);
    taken
}

/// `rust-mutex-lock-unwrap`: unwrapping a poisoned lock panics.
pub fn poisoned_lock() -> u32 {
    *LOCK_A.lock().unwrap()
}

/// `rust-atomic-relaxed`: `Relaxed` gives no happens-before edge for a flag.
pub fn set_flag() {
    FLAG.store(1, Ordering::Relaxed);
}

/// `rust-isr-lock-nonmasking`: an interrupt handler that acquires a non-masking
/// lock; a same-CPU preemption can self-deadlock.
pub fn timer_interrupt_handler() -> u32 {
    let guard = LOCK_B.lock().unwrap();
    *guard
}

/// `rust-blocking-in-async`: a blocking sleep inside an async fn stalls the
/// executor's worker thread.
pub async fn poll_forever() {
    std::thread::sleep(std::time::Duration::from_millis(10));
}
