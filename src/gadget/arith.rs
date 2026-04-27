use bellpepper_core::num::AllocatedNum;
use nam_bellperson::{ConstraintSystem, SynthesisError};
use nam_blstrs::Scalar;

pub(crate) fn alloc_linear_combination<CS: ConstraintSystem<Scalar>>(
    mut cs: CS,
    constant: Scalar,
    terms: &[(Scalar, &AllocatedNum<Scalar>)],
) -> Result<AllocatedNum<Scalar>, SynthesisError> {
    let out = AllocatedNum::alloc(cs.namespace(|| "linear_combination"), || {
        let mut value = constant;
        for (coeff, term) in terms {
            let mut contribution = term.get_value().ok_or(SynthesisError::AssignmentMissing)?;
            contribution *= coeff;
            value += contribution;
        }
        Ok(value)
    })?;

    cs.enforce(
        || "enforce linear combination",
        |lc| {
            let mut lc = lc + (constant, CS::one());
            for (coeff, term) in terms {
                lc = lc + (*coeff, term.get_variable());
            }
            lc
        },
        |lc| lc + CS::one(),
        |lc| lc + out.get_variable(),
    );

    Ok(out)
}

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

pub(crate) fn sbox_quintic<CS: ConstraintSystem<Scalar>>(
    mut cs: CS,
    x: &AllocatedNum<Scalar>,
) -> Result<AllocatedNum<Scalar>, SynthesisError> {
    let x2 = x.square(cs.namespace(|| "x2"))?;
    let x4 = x2.square(cs.namespace(|| "x4"))?;
    x4.mul(cs.namespace(|| "x5"), x)
}
