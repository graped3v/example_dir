//! `crate_test` — a deliberately vulnerable Rust crate.
//!
//! Every module re-created a bug class that `firoscan` reported on real
//! published crates (see the crate README for the rule → file mapping). The
//! code is intentionally unsafe, panicky and misconfigured so the scanner's
//! heuristics fire on it. Do not copy any of it.

#![allow(dead_code)]
#![allow(unused_variables)]

mod arithmetic;
mod concurrency;
mod crypto;
mod crypto_hygiene;
mod ffi;
mod memory;
mod panics;
mod quality;
mod secrets;

#[cfg(feature = "fixtures")]
mod supply_chain_fixtures;

fn main() {
    println!("crate_test weak digest len = {}", crypto::weak_md5_digest(b"x").len());
    println!("crate_test running");
}
