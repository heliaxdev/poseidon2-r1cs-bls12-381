//! Poseidon2 compression over BLS12-381 Fr.
//!
//! This crate only implements the 2-to-1 compress function.
//! It matches:
//!
//! - [`poseidon2-evm-bls12-381`](https://github.com/heliaxdev/poseidon2-evm-bls12-381)
//! - Gnark's BLS12-381 Poseidon2 with feed-forward output
//!
//! Fixed parameters:
//!
//! - width `t = 2`
//! - full rounds `rF = 8`
//! - partial rounds `rP = 56`
//! - S-box `x -> x^5`
//!
//! Public API:
//!
//! - [`compress`] (native function)
//! - [`gadget::compress_allocated`] (R1CS gadget)

mod constants;
mod constants_data;
pub mod gadget;
mod native;

pub use native::compress;

/// BLS12-381 scalar field element type (`Fr`).
pub use nam_blstrs::Scalar;
