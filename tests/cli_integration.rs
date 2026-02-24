//! Integration test: run the circom-whir CLI on artifacts when present.

use std::path::Path;
use std::process::Command;

#[test]
fn cli_produces_proof_with_artifacts() {
    let r1cs = Path::new("artifacts/poseidon.r1cs");
    let witness = Path::new("artifacts/poseidon.wtns");
    if !r1cs.exists() || !witness.exists() {
        eprintln!("Skipping: artifacts/poseidon.r1cs or artifacts/poseidon.wtns not found");
        return;
    }

    let out = std::env::temp_dir().join("circom_whir_proof.np");
    let status = Command::new(env!("CARGO_BIN_EXE_circom-whir"))
        .args([
            "--r1cs",
            r1cs.to_str().unwrap(),
            "--witness",
            witness.to_str().unwrap(),
            "--output",
            out.to_str().unwrap(),
        ])
        .status()
        .expect("run CLI");

    assert!(status.success(), "CLI should succeed");
    assert!(out.exists(), "proof file should be created");
}
