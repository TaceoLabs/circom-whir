use provekit_backend_bn254::Bn254Field;
use provekit_common::HashConfig;
use std::path::PathBuf;
use taceo_circom_types::ark_bn254::Bn254;

const HASH_CONFIG: HashConfig = HashConfig::Poseidon2;

fn artifact(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("artifacts")
        .join(name)
}

#[test]
fn load_and_convert_missing_r1cs_fails() {
    let err =
        crate::circom_to_whir::load_and_convert::<Bn254>("nonexistent.r1cs", "nonexistent.wtns")
            .unwrap_err();
    assert!(err.to_string().contains("open R1CS"));
}

#[test]
fn prove_circom_r1cs_with_artifacts() {
    provekit_backend_bn254::register();
    let (_, _, _, public_inputs) = crate::prove::prove_circom_r1cs::<Bn254Field, Bn254>(
        artifact("poseidon.r1cs"),
        artifact("poseidon.wtns"),
        HASH_CONFIG,
    )
    .expect("prove with artifacts");
    // Poseidon(2) without public inputs: only the hash output is public
    assert_eq!(public_inputs.0.len(), 1);
}

#[test]
fn verify_after_prove_with_artifacts() {
    provekit_backend_bn254::register();
    let (r1cs, scheme, proof, public_inputs) =
        crate::prove::prove_circom_r1cs::<Bn254Field, Bn254>(
            artifact("poseidon.r1cs"),
            artifact("poseidon.wtns"),
            HASH_CONFIG,
        )
        .expect("prove");
    crate::verify::verify_raw_r1cs::<Bn254Field>(&proof, &public_inputs, &scheme, &r1cs)
        .expect("verify");
}
