use bellpepper_core::num::AllocatedNum;
use nam_bellperson::{ConstraintSystem, SynthesisError};
use nam_blstrs::Scalar;

pub(crate) fn add_const<CS: ConstraintSystem<Scalar>>(
    mut cs: CS,
    x: &AllocatedNum<Scalar>,
    c: Scalar,
) -> Result<AllocatedNum<Scalar>, SynthesisError> {
    let out = AllocatedNum::alloc(cs.namespace(|| "x_plus_c"), || {
        let mut v = x.get_value().ok_or(SynthesisError::AssignmentMissing)?;
        v += c;
        Ok(v)
    })?;

    cs.enforce(
        || "enforce x + c",
        |lc| lc + x.get_variable() + (c, CS::one()),
        |lc| lc + CS::one(),
        |lc| lc + out.get_variable(),
    );

    Ok(out)
}

pub(crate) fn add_allocated<CS: ConstraintSystem<Scalar>>(
    mut cs: CS,
    a: &AllocatedNum<Scalar>,
    b: &AllocatedNum<Scalar>,
) -> Result<AllocatedNum<Scalar>, SynthesisError> {
    let out = AllocatedNum::alloc(cs.namespace(|| "a_plus_b"), || {
        let mut v = a.get_value().ok_or(SynthesisError::AssignmentMissing)?;
        v += b.get_value().ok_or(SynthesisError::AssignmentMissing)?;
        Ok(v)
    })?;

    cs.enforce(
        || "enforce a + b",
        |lc| lc + a.get_variable() + b.get_variable(),
        |lc| lc + CS::one(),
        |lc| lc + out.get_variable(),
    );

    Ok(out)
}

pub(crate) fn sbox_quintic<CS: ConstraintSystem<Scalar>>(
    mut cs: CS,
    x: &AllocatedNum<Scalar>,
) -> Result<AllocatedNum<Scalar>, SynthesisError> {
    let x2 = x.square(cs.namespace(|| "x2"))?;
    let x4 = x2.square(cs.namespace(|| "x4"))?;
    x4.mul(cs.namespace(|| "x5"), x)
}
