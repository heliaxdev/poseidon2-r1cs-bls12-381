use std::fs;

use bellpepper_core::Circuit;
use bellpepper_core::num::AllocatedNum;
use bellpepper_core::test_cs::TestConstraintSystem;
use nam_bellperson::{ConstraintSystem, SynthesisError};
use nam_blstrs::Scalar;
use num_bigint::BigUint;
use poseidon2_r1cs_bls12_381::compress;
use poseidon2_r1cs_bls12_381::gadget::compress_allocated;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Vector {
    left_input_dec: String,
    right_input_dec: String,
    left_mod_dec: String,
    right_mod_dec: String,
    output_dec: String,
}

#[derive(Debug, Deserialize)]
struct Artifact {
    vectors: Vec<Vector>,
}

fn parse_decimal_to_scalar(s: &str) -> Scalar {
    let n = BigUint::parse_bytes(s.as_bytes(), 10).expect("valid decimal bigint");
    let mut be = n.to_bytes_be();
    if be.len() > 32 {
        let start = be.len() - 32;
        be = be[start..].to_vec();
    }
    let mut padded = [0u8; 32];
    let start = 32 - be.len();
    padded[start..].copy_from_slice(&be);
    Option::<Scalar>::from(Scalar::from_bytes_be(&padded))
        .expect("value must be canonical field element")
}

#[derive(Clone, Debug)]
struct TestCompressCircuit {
    left: Option<Scalar>,
    right: Option<Scalar>,
    expected_output: Option<Scalar>,
}

impl Circuit<Scalar> for TestCompressCircuit {
    fn synthesize<CS: ConstraintSystem<Scalar>>(self, cs: &mut CS) -> Result<(), SynthesisError> {
        let left = AllocatedNum::alloc(cs.namespace(|| "left"), || {
            self.left.ok_or(SynthesisError::AssignmentMissing)
        })?;
        let right = AllocatedNum::alloc(cs.namespace(|| "right"), || {
            self.right.ok_or(SynthesisError::AssignmentMissing)
        })?;

        let out = compress_allocated(cs.namespace(|| "poseidon2_compress"), &left, &right)?;

        if let Some(expected) = self.expected_output {
            let expected_num =
                AllocatedNum::alloc_input(cs.namespace(|| "expected_output"), || Ok(expected))?;

            cs.enforce(
                || "enforce output equality",
                |lc| lc + out.get_variable(),
                |lc| lc + CS::one(),
                |lc| lc + expected_num.get_variable(),
            );
        }

        Ok(())
    }
}

#[test]
fn test_native_compress_matches_vectors() {
    let data = fs::read_to_string("tests/vectors.json").expect("read tests/vectors.json");
    let artifact: Artifact = serde_json::from_str(&data).expect("parse vectors.json");

    for v in artifact.vectors {
        let left = parse_decimal_to_scalar(&v.left_mod_dec);
        let right = parse_decimal_to_scalar(&v.right_mod_dec);
        let expected = parse_decimal_to_scalar(&v.output_dec);

        let got = compress(left, right);
        assert_eq!(
            expected, got,
            "native mismatch for inputs left={} right={}",
            v.left_input_dec, v.right_input_dec
        );
    }
}

#[test]
fn test_r1cs_compress_matches_vectors() {
    let data = fs::read_to_string("tests/vectors.json").expect("read tests/vectors.json");
    let artifact: Artifact = serde_json::from_str(&data).expect("parse vectors.json");

    let mut expected_constraints: Option<usize> = None;

    for v in artifact.vectors {
        let left = parse_decimal_to_scalar(&v.left_mod_dec);
        let right = parse_decimal_to_scalar(&v.right_mod_dec);
        let expected = parse_decimal_to_scalar(&v.output_dec);

        let circuit = TestCompressCircuit {
            left: Some(left),
            right: Some(right),
            expected_output: Some(expected),
        };

        let mut cs = TestConstraintSystem::<Scalar>::new();
        circuit.synthesize(&mut cs).expect("synthesis must succeed");

        assert!(
            cs.is_satisfied(),
            "unsatisfied for left={} right={} at {:?}",
            v.left_input_dec,
            v.right_input_dec,
            cs.which_is_unsatisfied()
        );

        let count = cs.num_constraints();
        if let Some(prev) = expected_constraints {
            assert_eq!(prev, count, "constraint count changed across vectors");
        } else {
            expected_constraints = Some(count);
        }
    }
}

#[test]
fn test_r1cs_rejects_wrong_output() {
    let left = Scalar::from(7u64);
    let right = Scalar::from(11u64);
    let wrong = Scalar::from(13u64);

    let circuit = TestCompressCircuit {
        left: Some(left),
        right: Some(right),
        expected_output: Some(wrong),
    };

    let mut cs = TestConstraintSystem::<Scalar>::new();
    circuit.synthesize(&mut cs).expect("synthesis must succeed");
    assert!(
        !cs.is_satisfied(),
        "circuit should reject wrong expected output"
    );
}

#[test]
fn test_r1cs_constraint_count_single_instance() {
    let left = Scalar::from(0u64);
    let right = Scalar::from(0u64);
    let expected = compress(left, right);

    let circuit = TestCompressCircuit {
        left: Some(left),
        right: Some(right),
        expected_output: Some(expected),
    };

    let mut cs = TestConstraintSystem::<Scalar>::new();
    circuit.synthesize(&mut cs).expect("synthesis must succeed");
    assert!(cs.is_satisfied(), "circuit should be satisfied");
    // 419 (poseidon2 compress) + 1 (equality constraint)
    assert_eq!(cs.num_constraints(), 420, "unexpected constraint count");
}
