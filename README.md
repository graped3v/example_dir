# crate_test

A deliberately vulnerable Rust crate used to exercise **firoscan** against the
bug classes it reported on real published crates. Each source file re-creates a
handful of those findings so the rule set can be regression-tested without
re-downloading a corpus.

> Every token, key and password here is fabricated and revoked. The unsafe,
> panicky, misconfigured code is intentional — **do not copy any of it.**

## Running the scanner

```sh
# from the crate root
/home/pi/ci/scanner/.venv/bin/firoscan . --format sarif --output /tmp/crate_test.sarif
/home/pi/ci/scanner/.venv/bin/firoscan . --fail-on high      # exits 1 (gate trips)
```

Builds are not required (the rules are source/heuristic based), but the default
`cargo build` is kept clean:

```sh
cargo build                      # compiles (warnings only)
cargo build --features fixtures  # intentionally fails: undeclared imports
```

## Layout / rule map

| File | Rules exercised |
|---|---|
| `src/crypto.rs` | `crypto-weak-hash` (HIGH), `crypto-low-rounds` (HIGH), `crypto-keccak-padding`, `crypto-truncated-digest` |
| `src/crypto_hygiene.rs` | `rust-weak-random`, `rust-non-constant-time-compare`, `rust-hardcoded-nonce` |
| `src/memory.rs` | `rust-uninitialized-memory` (HIGH), `rust-unchecked-alloc` (HIGH), `rust-assume-init`, `rust-transmute`, `rust-set-len`, `rust-from-raw-parts`, `rust-get-unchecked`, `rust-static-mut`, `rust-box-from-raw`, `rust-ptr-read`, `rust-ptr-null` (INFO), `rust-mem-zeroed`, `rust-raw-pointer-arith`, `rust-ptr-copy`, `rust-repr-packed`, `rust-target-feature`, `rust-arch-intrinsic`, `rust-unsafe-send-sync`, `rust-unsafe-without-safety-comment`, `rust-unsafe-fn-no-safety-doc`, `rust-public-unsafe-fn` (INFO), `rust-union` |
| `src/concurrency.rs` | `rust-lock-order-inversion` (HIGH), `rust-isr-lock-nonmasking` (HIGH), `rust-split-lock-check-then-act`, `rust-lock-take-restore`, `rust-mutex-lock-unwrap`, `rust-atomic-relaxed`, `rust-blocking-in-async` |
| `src/panics.rs` | `rust-panic-in-result-fn`, `rust-unwrap-panic` (INFO), `rust-panic-macro`, `rust-todo-unimplemented`, `rust-ignored-result`, `rust-debug-assert` (INFO), `rust-panic-in-drop` |
| `src/ffi.rs` | `rust-extern-c` (INFO), `rust-public-unsafe-fn` (INFO), `rust-unsafe-fn-no-safety-doc`, `rust-unsafe-without-safety-comment` |
| `src/arithmetic.rs` | `rust-unchecked-arithmetic`, `rust-silenced-checked-arithmetic`, `rust-division-by-zero`, `rust-lossy-int-cast`, `rust-integer-division-rounding`, `rust-float-equality`, `rust-string-slice-panic`, `rust-unbounded-recursion`, `rust-tautological-assert` |
| `src/quality.rs` | `rust-unchecked-utf8` (HIGH), `rust-safety-lint-allow` |
| `src/secrets.rs` | `hardcoded-password` (HIGH), `hardcoded-connection-string` (HIGH), `hardcoded-jwt` (HIGH), `hardcoded-aws-access-key` (CRITICAL), `aws-secret-access-key` (CRITICAL), `private-key-material` (CRITICAL), `github-pat` (CRITICAL), `github-fine-grained-pat` (CRITICAL), `gitlab-pat` (CRITICAL), `slack-token` (CRITICAL), `stripe-secret-key` (CRITICAL), `google-api-key` (HIGH), `openai-api-key` (CRITICAL), `twilio-account-sid` (HIGH), `sendgrid-api-key` (HIGH) |
| `src/supply_chain_fixtures.rs` | `crate-undeclared`, `crate-module-as-crate` (feature-gated; scanner reads it anyway) |
| `.env`, `deploy/pipeline.yml` | `platform-secret-env` (HIGH), `vercel-token`, `render-token`, `fly-token` |
| `Cargo.toml` | `rust-overflow-checks-disabled` (`[profile.release] overflow-checks = false`) |

The scanner also derives `effect-*` (unsafe-call, raw-pointer, static-mut, union,
ffi-decl) and `mir-*` (uninit exposure, Send/Sync variance) findings from these
sources.
