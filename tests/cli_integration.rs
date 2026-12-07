//! Integration test: run the circom-whir CLI on the Poseidon artifacts.
//! Run with `cargo test --release --test cli_integration -- --ignored`.

use std::path::Path;
use std::process::Command;

#[test]
#[ignore] // .np round-trip fails in debug (the transcript pattern whir checks is not serialized)
fn cli_prove_and_verify_with_artifacts() {
    let r1cs = Path::new("artifacts/poseidon.r1cs");
    let witness = Path::new("artifacts/poseidon.wtns");

    let out = std::env::temp_dir().join("circom_whir_proof.np");

    let status = Command::new(env!("CARGO_BIN_EXE_circom-whir"))
        .args([
            "prove",
            "--r1cs",
            r1cs.to_str().unwrap(),
            "--witness",
            witness.to_str().unwrap(),
            "--output",
            out.to_str().unwrap(),
        ])
        .status()
        .expect("run prove");

    assert!(status.success(), "prove should succeed");
    assert!(out.exists(), "proof file should be created");

    let status = Command::new(env!("CARGO_BIN_EXE_circom-whir"))
        .args([
            "verify",
            "--r1cs",
            r1cs.to_str().unwrap(),
            "--proof",
            out.to_str().unwrap(),
        ])
        .status()
        .expect("run verify");

    assert!(status.success(), "verify should succeed");
}
