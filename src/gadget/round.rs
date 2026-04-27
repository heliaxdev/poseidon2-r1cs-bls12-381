use bellpepper_core::num::AllocatedNum;
use ff::Field;
use nam_bellperson::{ConstraintSystem, SynthesisError};
use nam_blstrs::Scalar;

use crate::gadget::arith::alloc_linear_combination;

pub(crate) fn matmul_external<CS: ConstraintSystem<Scalar>>(
    mut cs: CS,
    s0: &AllocatedNum<Scalar>,
    s1: &AllocatedNum<Scalar>,
) -> Result<(AllocatedNum<Scalar>, AllocatedNum<Scalar>), SynthesisError> {
    let n0 = alloc_linear_combination(
        cs.namespace(|| "n0"),
        Scalar::ZERO,
        &[(Scalar::from(2u64), s0), (Scalar::ONE, s1)],
    )?;
    let n1 = alloc_linear_combination(
        cs.namespace(|| "n1"),
        Scalar::ZERO,
        &[(Scalar::ONE, s0), (Scalar::from(2u64), s1)],
    )?;
    Ok((n0, n1))
}

pub(crate) fn matmul_internal<CS: ConstraintSystem<Scalar>>(
    mut cs: CS,
    s0: &AllocatedNum<Scalar>,
    s1: &AllocatedNum<Scalar>,
) -> Result<(AllocatedNum<Scalar>, AllocatedNum<Scalar>), SynthesisError> {
    let n0 = alloc_linear_combination(
        cs.namespace(|| "n0"),
        Scalar::ZERO,
        &[(Scalar::from(2u64), s0), (Scalar::ONE, s1)],
    )?;
    let n1 = alloc_linear_combination(
        cs.namespace(|| "n1"),
        Scalar::ZERO,
        &[(Scalar::ONE, s0), (Scalar::from(3u64), s1)],
    )?;
    Ok((n0, n1))
}
