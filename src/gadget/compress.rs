use bellpepper_core::num::AllocatedNum;
use ff::Field;
use nam_bellperson::{ConstraintSystem, SynthesisError};
use nam_blstrs::Scalar;

use crate::constants::{ROUND_CONSTANTS, ROUND_CONSTANTS_LEN, ROUNDS_F, ROUNDS_P};
use crate::gadget::arith::{add_const, alloc_linear_combination, sbox_quintic};
use crate::gadget::round::{matmul_external, matmul_internal};

/// Constrains `compress(left, right)` over BLS12-381 Fr.
///
/// Fixed parameters:
///
/// - `t = 2`
/// - `rF = 8` (4 full rounds, then 56 partial rounds, then 4 full rounds)
/// - `rP = 56`
/// - S-box `x -> x^5`
///
/// Output is feed-forward: `state[1] + right`.
///
/// Returns the constrained output value.
///
/// # Errors
///
/// Returns [`SynthesisError`] if a witness value is missing or a constraint
/// allocation fails.
#[inline]
pub fn compress_allocated<CS: ConstraintSystem<Scalar>>(
    cs: CS,
    left: &AllocatedNum<Scalar>,
    right: &AllocatedNum<Scalar>,
) -> Result<AllocatedNum<Scalar>, SynthesisError> {
    ROUND_CONSTANTS.with(|constants| compress_allocated_inner(cs, left, right, constants))
}

fn compress_allocated_inner<CS: ConstraintSystem<Scalar>>(
    mut cs: CS,
    left: &AllocatedNum<Scalar>,
    right: &AllocatedNum<Scalar>,
    constants: &[Scalar; ROUND_CONSTANTS_LEN],
) -> Result<AllocatedNum<Scalar>, SynthesisError> {
    let rf_half = ROUNDS_F / 2;
    let mut offset = 0usize;

    let (mut s0, mut s1) = matmul_external(cs.namespace(|| "initial_external"), left, right)?;

    for r in 0..rf_half {
        s0 = add_const(
            cs.namespace(|| format!("full_{r}_rk0")),
            &s0,
            constants[offset],
        )?;
        s1 = add_const(
            cs.namespace(|| format!("full_{r}_rk1")),
            &s1,
            constants[offset + 1],
        )?;
        offset += 2;

        s0 = sbox_quintic(cs.namespace(|| format!("full_{r}_sbox0")), &s0)?;
        s1 = sbox_quintic(cs.namespace(|| format!("full_{r}_sbox1")), &s1)?;

        (s0, s1) = matmul_external(cs.namespace(|| format!("full_{r}_external")), &s0, &s1)?;
    }

    for r in 0..ROUNDS_P {
        s0 = add_const(
            cs.namespace(|| format!("partial_{r}_rk")),
            &s0,
            constants[offset],
        )?;
        offset += 1;

        s0 = sbox_quintic(cs.namespace(|| format!("partial_{r}_sbox0")), &s0)?;

        (s0, s1) = matmul_internal(cs.namespace(|| format!("partial_{r}_internal")), &s0, &s1)?;
    }

    for r in rf_half + ROUNDS_P..ROUNDS_F + ROUNDS_P {
        s0 = add_const(
            cs.namespace(|| format!("full_{r}_rk0")),
            &s0,
            constants[offset],
        )?;
        s1 = add_const(
            cs.namespace(|| format!("full_{r}_rk1")),
            &s1,
            constants[offset + 1],
        )?;
        offset += 2;

        s0 = sbox_quintic(cs.namespace(|| format!("full_{r}_sbox0")), &s0)?;
        s1 = sbox_quintic(cs.namespace(|| format!("full_{r}_sbox1")), &s1)?;

        (s0, s1) = matmul_external(cs.namespace(|| format!("full_{r}_external")), &s0, &s1)?;
    }

    debug_assert_eq!(offset, constants.len());
    alloc_linear_combination(
        cs.namespace(|| "feed_forward"),
        Scalar::ZERO,
        &[(Scalar::ONE, &s1), (Scalar::ONE, right)],
    )
}
