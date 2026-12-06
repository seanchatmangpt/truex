//! Receipt-truth gate (the truex isomorphism gate) — delegated implementation.
//!
//! The linter implementation lives in the pure, host-independent
//! `truex-kernel-gate` crate (carved out of this file so Interior A can absorb
//! it with no host dependency — E5 step 4, first half). This module re-exports
//! the whole gate surface so `truex_kernel::receipt::*` keeps its historical
//! path for every consumer (e.g. truex-kernel-cli): one implementation, one
//! path.
//!
//! The former in-file test suite moved with the implementation into
//! `truex-kernel-gate/src/lib.rs` (`mod tests`), including the two E5-quoted
//! refusal literals ("Isomorphic expected vs. observed trace clone detected",
//! "Fixture mutation detected: observed events are isomorphic near-clone of
//! expected events") and their positive twins.

pub use truex_kernel_gate::*;
