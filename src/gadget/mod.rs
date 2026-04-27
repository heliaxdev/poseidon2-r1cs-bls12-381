//! R1CS gadget for Poseidon2 compression over BLS12-381 Fr.
//!
//! Use [`compress_allocated`] to constrain the same computation as
//! [`crate::compress`].

mod arith;
mod compress;
mod round;

/// Constrains Poseidon2 compression for two allocated inputs.
pub use compress::compress_allocated;
