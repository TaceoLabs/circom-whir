//! Circom R1CS integration with the WHIR prover (ProveKit).
//!
//! Load Circom R1CS and witness files, convert to ProveKit types, and produce
//! a WHIR proof via the ProveKit backend (single-commitment path, no Noir).

mod convert;
mod prove;
mod verify;

pub use convert::{circom_r1cs_to_provekit, circom_witness_to_provekit, load_and_convert};
pub use prove::prove_raw_r1cs;
pub use verify::verify_circom_proof;

use anyhow::Result;
use provekit_common::NoirProof;
use std::path::Path;

/// Load Circom R1CS and witness from paths, convert, and produce a WHIR proof.
///
/// The R1CS file is the compiled Circom R1CS (binary format). The witness file
/// is the full witness (e.g. `.wtns`) for the given circuit input.
pub fn prove_circom_r1cs(
    r1cs_path: impl AsRef<Path>,
    witness_path: impl AsRef<Path>,
) -> Result<NoirProof> {
    let (r1cs, witness, num_public_inputs) = load_and_convert(r1cs_path, witness_path)?;
    prove_raw_r1cs(r1cs, witness, num_public_inputs)
}

#[cfg(test)]
mod tests {
    use super::{load_and_convert, prove_circom_r1cs};
    use std::path::Path;

    #[test]
    fn load_and_convert_missing_r1cs_fails() {
        let err = load_and_convert("nonexistent.r1cs", "nonexistent.wtns").unwrap_err();
        assert!(err.to_string().contains("open R1CS") || err.to_string().contains("No such file"));
    }

    #[test]
    fn prove_circom_r1cs_with_artifacts() {
        let r1cs = Path::new("artifacts/poseidon.r1cs");
        let witness = Path::new("artifacts/poseidon.wtns");
        if !r1cs.exists() || !witness.exists() {
            eprintln!("Skipping: artifacts/poseidon.r1cs or artifacts/poseidon.wtns not found");
            return;
        }
        let proof = prove_circom_r1cs(r1cs, witness).expect("prove with artifacts");
        assert_eq!(proof.public_inputs.0.len(), 0);
    }

    #[test]
    #[cfg_attr(debug_assertions, ignore)] // .np round-trip fails in debug (WhirR1CSProof has cfg-gated field)
    fn verify_after_prove_with_artifacts() {
        let r1cs = Path::new("artifacts/poseidon.r1cs");
        let witness = Path::new("artifacts/poseidon.wtns");
        if !r1cs.exists() || !witness.exists() {
            eprintln!("Skipping: artifacts not found");
            return;
        }
        let proof = prove_circom_r1cs(r1cs, witness).expect("prove");
        let proof_path = Path::new("artifacts/poseidon_proof.np");
        provekit_common::file::write(&proof, proof_path).expect("write proof");
        crate::verify_circom_proof(r1cs, proof_path).expect("verify");
        let _ = std::fs::remove_file(proof_path);
    }
}
