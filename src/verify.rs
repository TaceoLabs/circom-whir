//! Verify a WHIR proof produced from a Circom R1CS using the same scheme as the prover.

use anyhow::{Context, Result};
use provekit_common::{NoirProof, R1CS, WhirR1CSScheme, file};
use provekit_r1cs_compiler::WhirR1CSSchemeBuilder;
use provekit_verifier::WhirR1CSVerifier;
use std::path::Path;

/// Load proof and Circom R1CS, build the WHIR scheme (same params as prover), and verify.
///
/// The R1CS must be the same file used to produce the proof. Verification uses
/// the single-commitment scheme (num_challenges = 0).
pub fn verify_circom_proof(
    r1cs_path: impl AsRef<Path>,
    proof_path: impl AsRef<Path>,
) -> Result<()> {
    provekit_common::register_ntt();

    let proof: NoirProof = file::read(proof_path.as_ref()).context("read proof file")?;
    let r1cs: R1CS = crate::circom_r1cs_to_provekit(r1cs_path).context("load and convert R1CS")?;

    let num_witnesses = r1cs.num_witnesses();
    let num_public_inputs = r1cs.num_public_inputs;
    let scheme = WhirR1CSScheme::new_for_r1cs(&r1cs, num_witnesses, 0, num_public_inputs > 0);

    scheme
        .verify(&proof.whir_r1cs_proof, &proof.public_inputs, &r1cs)
        .context("WHIR verify")?;

    Ok(())
}
