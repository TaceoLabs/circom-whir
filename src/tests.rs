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

#[test]
fn witness_extension_matches_wtns() {
    let witness = crate::witness_extension::generate_witness_from_files(
        artifact("poseidon.graph"),
        artifact("poseidon.json"),
    )
    .expect("witness extension");
    let expected =
        crate::circom_to_whir::circom_witness_to_provekit(artifact("poseidon.wtns")).unwrap();
    assert_eq!(witness, expected);
}

#[test]
fn witness_extension_rejects_bad_inputs() {
    let graph = crate::witness_extension::load_graph(artifact("poseidon.graph")).unwrap();
    for json in [
        r#"{"in": ["0"]}"#,
        r#"{"nope": ["0", "1"]}"#,
        r#"{"in": [0, -1]}"#,
    ] {
        let res = crate::witness_extension::parse_inputs(json)
            .and_then(|inputs| crate::witness_extension::generate_witness(&graph, &inputs));
        assert!(res.is_err(), "{json} should be rejected");
    }
}

#[test]
fn verify_after_prove_from_inputs() {
    provekit_backend_bn254::register();
    let (r1cs, scheme, proof, public_inputs) = crate::prove::prove_circom_inputs::<Bn254Field>(
        artifact("poseidon.r1cs"),
        artifact("poseidon.graph"),
        artifact("poseidon.json"),
        HASH_CONFIG,
    )
    .expect("prove from inputs");
    crate::verify::verify_raw_r1cs::<Bn254Field>(&proof, &public_inputs, &scheme, &r1cs)
        .expect("verify");
}
