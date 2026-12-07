//! Circom R1CS integration with the WHIR prover (ProveKit).
//!
//! Load Circom R1CS and witness files, convert to ProveKit types, and produce
//! a WHIR proof via the ProveKit backend (single-commitment path, no Noir).
//! The witness can also be computed from circuit inputs, see [`witness_extension`].

pub mod circom_to_whir;
pub mod prove;
#[cfg(test)]
mod tests;
pub mod verify;
pub mod witness_extension;

use eyre::{Result, eyre};
use provekit_common::{
    Base, FieldHash, HashConfig, ProofField, R1CS, WhirR1CSScheme, WitnessCommitmentMode,
};

/// Build the single-commitment WHIR scheme (whole witness in w1, no challenge phase).
pub fn build_proof_schema<U: ProofField + FieldHash>(
    r1cs: &R1CS<Base<U>>,
    hash_config: HashConfig,
) -> Result<WhirR1CSScheme<U>> {
    WhirR1CSScheme::new_for_r1cs(
        r1cs,
        r1cs.num_witnesses(),
        0,
        vec![],
        r1cs.num_public_inputs > 0,
        hash_config,
        WitnessCommitmentMode::default(),
    )
    .map_err(|e| eyre!(e))
}
