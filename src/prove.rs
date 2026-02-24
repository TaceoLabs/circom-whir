//! Raw R1CS proving orchestration using ProveKit's WhirR1CSProver (no Noir).

use anyhow::{Context, Result};
use provekit_common::{NoirProof, PublicInputs, R1CS, TranscriptSponge, WhirR1CSScheme};
use provekit_prover::WhirR1CSProver;
use provekit_r1cs_compiler::WhirR1CSSchemeBuilder;
use whir::transcript::{ProverState, codecs::Empty};

/// Prove a raw R1CS instance with the given full witness (single commitment, no challenges).
///
/// Uses `w1_size = num_witnesses` and `num_challenges = 0` so the entire witness
/// is committed in one round.
pub fn prove_raw_r1cs(
    r1cs: R1CS,
    witness: Vec<provekit_common::FieldElement>,
    num_public_inputs: usize,
) -> Result<NoirProof> {
    provekit_common::register_ntt();

    let num_witnesses = r1cs.num_witnesses();
    let num_constraints = r1cs.num_constraints();

    let scheme = WhirR1CSScheme::new_for_r1cs(&r1cs, num_witnesses, 0, num_public_inputs > 0);

    let ds = scheme.create_domain_separator().instance(&Empty);
    let mut merlin = ProverState::new(&ds, TranscriptSponge::default());

    let w1 = witness[..scheme.w1_size].to_vec();
    let commitment_1 = scheme
        .commit(&mut merlin, num_witnesses, num_constraints, w1, true)
        .context("commit w1")?;

    let public_inputs = if num_public_inputs == 0 {
        PublicInputs::new()
    } else {
        PublicInputs::from_vec(witness[1..=num_public_inputs].to_vec())
    };

    let whir_r1cs_proof = scheme
        .prove(merlin, r1cs, vec![commitment_1], witness, &public_inputs)
        .context("WHIR prove")?;

    Ok(NoirProof {
        public_inputs,
        whir_r1cs_proof,
    })
}
