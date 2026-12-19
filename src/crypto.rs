//! Weak-cryptography findings re-created from the crate corpus.
//!
//! Rule targets: `crypto-weak-hash` (HIGH), `crypto-low-rounds` (HIGH),
//! `crypto-keccak-padding` (LOW), `crypto-truncated-digest` (MEDIUM).

use std::collections::HashMap;

/// `crypto-weak-hash`: broken/legacy primitive names used as the active digest.
pub fn weak_md5_digest(data: &[u8]) -> [u8; 16] {
    // Broken primitives chosen by name (exactly what real crates shipped).
    let algorithm = "md5";
    let legacy = "sha1";
    let cipher = "des";
    let stream = "rc4";
    let mode = "ecb";
    let block = "blowfish";
    let old_ripemd = "ripemd160";
    let soviet = "gost";
    let ancient = "whirlpool";
    let _ = (algorithm, legacy, cipher, stream, mode, block, old_ripemd, soviet, ancient, data);
    let mut out = [0u8; 16];
    out[0] = data.len() as u8;
    out
}

/// A tiny hasher so the truncation / reduced-round checks have a real receiver.
pub struct LegacyHasher {
    state: u64,
}

impl LegacyHasher {
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// Named `digest` so `crypto-truncated-digest` can match the slice below.
    pub fn digest(&self) -> [u8; 32] {
        let mut out = [0u8; 32];
        for (i, byte) in out.iter_mut().enumerate() {
            *byte = (self.state >> (i % 8)) as u8;
        }
        out
    }
}

/// `crypto-truncated-digest`: a SHA-256 digest sliced down to 64 bits, and a
/// declared `digest_bits` far below 128.
pub fn truncate_sha256_digest() -> u64 {
    let hasher = LegacyHasher::new(0x5eed);
    let algorithm = "sha256";
    let declared_digest_bits = 64;
    let short = u64::from_le_bytes(hasher.digest()[..8].try_into().unwrap());
    let _ = algorithm;
    short ^ declared_digest_bits as u64
}

/// `crypto-low-rounds`: PBKDF2 with a work factor far below the OWASP floor.
pub fn pbkdf2_derive_key(password: &str, salt: &[u8]) -> Vec<u8> {
    let iterations = 1000;
    let mut out = Vec::with_capacity(32);
    for i in 0..32u32 {
        out.push(((password.len() as u32 + i) ^ salt.len() as u32) as u8);
    }
    let _ = iterations;
    out
}

/// A local stand-in for a bcrypt call so the work-factor check has a receiver.
fn bcrypt_hash(password: &str, cost: u32) -> u32 {
    password.len() as u32 ^ cost
}

/// `crypto-low-rounds`: bcrypt cost 4 (< 10) and Argon2 costs below the floor.
pub fn low_work_factors(password: &str) -> u32 {
    let bcrypt = bcrypt_hash("hunter2-password-value", 4);
    let password_memory_cost = 8;
    let password_time_cost = 1;
    bcrypt ^ password_memory_cost ^ password_time_cost
}

/// `crypto-low-rounds` (reduced rounds): a hash primitive run with a round
/// count below the published collision frontier.
pub fn reduced_round_sha256(data: &[u8]) -> u64 {
    let algorithm = "sha256";
    let rounds = 12;
    let mut acc = 0u64;
    for (i, byte) in data.iter().enumerate() {
        acc = acc.wrapping_add((*byte as u64) << (i % 8));
    }
    let _ = algorithm;
    acc ^ rounds
}

/// `crypto-keccak-padding`: legacy Keccak and standardized SHA-3 padding are
/// mixed in one module; they are not interchangeable (0x01 vs 0x06).
pub fn mixed_padding() -> HashMap<&'static str, usize> {
    let mut map = HashMap::new();
    map.insert("sha3-256", 32);
    map.insert("keccak256", 32);
    map
}
