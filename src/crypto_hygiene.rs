//! Cryptography-hygiene findings re-created from the crate corpus.
//!
//! Rule targets: `rust-weak-random` (MEDIUM),
//! `rust-non-constant-time-compare` (LOW), `rust-hardcoded-nonce` (MEDIUM).

/// A non-cryptographic PRNG stand-in, mirroring crates that reached for
/// `SmallRng`/`seed_from_u64` to generate keys and nonces.
pub struct SmallRng {
    state: u64,
}

impl SmallRng {
    /// `rust-weak-random`: a predictable seed, not OS entropy.
    pub fn seed_from_u64(seed: u64) -> Self {
        Self { state: seed }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self
            .state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.state
    }
}

/// `rust-weak-random`: key material drawn from the weak PRNG above.
pub fn generate_session_key() -> u64 {
    let mut rng = SmallRng::seed_from_u64(0xDEAD_BEEF_DEAD_BEEF);
    rng.next_u64()
}

/// `rust-non-constant-time-compare`: a secret compared with `==`, which leaks
/// information through timing.
pub fn verify_mac(hmac_computed: u64, hmac_expected: u64) -> bool {
    hmac_computed == hmac_expected
}

/// `rust-hardcoded-nonce`: a fixed nonce/IV literal reused for every message.
pub fn hardcoded_nonce() -> [u8; 12] {
    let nonce = [0u8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1];
    nonce
}
