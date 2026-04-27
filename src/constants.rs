use std::cell::LazyCell;

use ff::Field;
use nam_blstrs::Scalar;

use crate::constants_data::ROUND_CONSTANTS_U64_LE;

pub(crate) const WIDTH: usize = 2;
pub(crate) const ROUNDS_F: usize = 8;
pub(crate) const ROUNDS_P: usize = 56;
pub(crate) const ROUND_CONSTANTS_LEN: usize = 72;

thread_local! {
    pub(crate) static ROUND_CONSTANTS: LazyCell<Box<[Scalar; ROUND_CONSTANTS_LEN]>> = LazyCell::new(|| {
        Box::new(core::array::from_fn(|i| {
            Option::<Scalar>::from(Scalar::from_u64s_le(&ROUND_CONSTANTS_U64_LE[i]))
                .expect("embedded round constant must be canonical")
        }))
    });
}

pub(crate) fn add_round_key_full(
    state: &mut [Scalar; WIDTH],
    constants: &[Scalar],
    offset: &mut usize,
) {
    state[0] += constants[*offset];
    state[1] += constants[*offset + 1];
    *offset += 2;
}

pub(crate) fn add_round_key_partial(
    state: &mut [Scalar; WIDTH],
    constants: &[Scalar],
    offset: &mut usize,
) {
    state[0] += constants[*offset];
    *offset += 1;
}

pub(crate) fn sbox_quintic(x: &mut Scalar) {
    let x2 = x.square();
    let x4 = x2.square();
    *x *= x4;
}

pub(crate) fn matmul_external(state: &mut [Scalar; WIDTH]) {
    let sum = state[0] + state[1];
    state[0] += sum;
    state[1] += sum;
}

pub(crate) fn matmul_internal(state: &mut [Scalar; WIDTH]) {
    let sum = state[0] + state[1];
    state[0] += sum;
    state[1] = state[1].double() + sum;
}
