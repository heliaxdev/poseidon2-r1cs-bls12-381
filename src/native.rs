use nam_blstrs::Scalar;

use crate::constants::{
    ROUND_CONSTANTS, ROUNDS_F, ROUNDS_P, WIDTH, add_round_key_full, add_round_key_partial,
    matmul_external, matmul_internal, sbox_quintic,
};

/// Native Poseidon2 compression over BLS12-381 Fr.
///
/// Uses the same fixed parameters as the gadget API:
///
/// - `t = 2`
/// - `rF = 8`
/// - `rP = 56`
/// - S-box `x -> x^5`
///
/// Output is feed-forward: `state[1] + right`.
pub fn compress(left: Scalar, right: Scalar) -> Scalar {
    ROUND_CONSTANTS.with(|constants| {
        let rf_half = ROUNDS_F / 2;
        let mut offset = 0usize;

        let mut state = [left, right];
        let original_right = right;

        matmul_external(&mut state);

        for _ in 0..rf_half {
            add_round_key_full(&mut state, constants.as_slice(), &mut offset);
            sbox_quintic(&mut state[0]);
            sbox_quintic(&mut state[1]);
            matmul_external(&mut state);
        }

        for _ in 0..ROUNDS_P {
            add_round_key_partial(&mut state, constants.as_slice(), &mut offset);
            sbox_quintic(&mut state[0]);
            matmul_internal(&mut state);
        }

        for _ in rf_half + ROUNDS_P..ROUNDS_F + ROUNDS_P {
            add_round_key_full(&mut state, constants.as_slice(), &mut offset);
            sbox_quintic(&mut state[0]);
            sbox_quintic(&mut state[1]);
            matmul_external(&mut state);
        }

        debug_assert_eq!(offset, constants.len());
        debug_assert_eq!(WIDTH, 2);

        state[1] + original_right
    })
}
