use bellpepper_core::num::AllocatedNum;
use nam_bellperson::{ConstraintSystem, SynthesisError};
use nam_blstrs::Scalar;

use crate::gadget::arith::add_allocated;

pub(crate) fn matmul_external<CS: ConstraintSystem<Scalar>>(
    mut cs: CS,
    s0: &AllocatedNum<Scalar>,
    s1: &AllocatedNum<Scalar>,
) -> Result<(AllocatedNum<Scalar>, AllocatedNum<Scalar>), SynthesisError> {
    let sum = add_allocated(cs.namespace(|| "sum"), s0, s1)?;
    let n0 = add_allocated(cs.namespace(|| "n0"), s0, &sum)?;
    let n1 = add_allocated(cs.namespace(|| "n1"), s1, &sum)?;
    Ok((n0, n1))
}

pub(crate) fn matmul_internal<CS: ConstraintSystem<Scalar>>(
    mut cs: CS,
    s0: &AllocatedNum<Scalar>,
    s1: &AllocatedNum<Scalar>,
) -> Result<(AllocatedNum<Scalar>, AllocatedNum<Scalar>), SynthesisError> {
    let sum = add_allocated(cs.namespace(|| "sum"), s0, s1)?;
    let n0 = add_allocated(cs.namespace(|| "n0"), s0, &sum)?;
    let s1_double = add_allocated(cs.namespace(|| "s1_double"), s1, s1)?;
    let n1 = add_allocated(cs.namespace(|| "n1"), &s1_double, &sum)?;
    Ok((n0, n1))
}
