//! Supply-chain findings that can only be expressed with undeclared or
//! hallucinated imports, so they live behind the `fixtures` feature and are
//! excluded from the default build. firoscan reads the source regardless of
//! `cfg`, so it still reports them.
//!
//! Rule targets: `crate-undeclared` (MEDIUM), `crate-module-as-crate` (MEDIUM).

use base64::Engine;
use fs::File;
use serde_json::Value;

/// `crate-undeclared`: `serde_json`/`base64` are referenced but not declared in
/// Cargo.toml. `crate-module-as-crate`: `fs` is a std module, not a crate.
pub fn hallucinated_dependencies(value: Value) -> String {
    let _engine = base64::engine::general_purpose::STANDARD;
    let _file = File::open("/etc/hostname");
    value.to_string()
}
