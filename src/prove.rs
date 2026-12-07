//! Raw R1CS proving orchestration using ProveKit's WhirR1CSProver (no Noir).

use ark_bn254::{Bn254, Fr};
use ark_ec::pairing::Pairing;
use ark_std::rand::distributions::{Distribution, Standard};
use eyre::{Result, eyre};
use provekit_common::{
    Base, Ext, FieldHash, ProofField, PublicInputs, PublicInputsHash, R1CS, WhirR1CSProof,
    WhirR1CSScheme, hash_config::HashConfig,
};
use provekit_prover::WhirR1CSProver;
use std::path::Path;
use taceo_circom_types::traits::CircomArkworksPairingBridge;
use whir::{algebra::embedding::Embedding, transcript::ProverState};

/// Load Circom R1CS and witness from paths, convert, and produce a WHIR proof.
///
/// The R1CS file is the compiled Circom R1CS (binary format). The witness file
/// is the full witness (e.g. `.wtns`) for the given circuit input.
#[expect(clippy::type_complexity)]
pub fn prove_circom_r1cs<
    U: ProofField + FieldHash,
    P: Pairing<ScalarField = Base<U>> + CircomArkworksPairingBridge,
>(
    r1cs_path: impl AsRef<Path>,
    witness_path: impl AsRef<Path>,
    hash_config: HashConfig,
) -> Result<(
    R1CS<Base<U>>,
    WhirR1CSScheme<U>,
    WhirR1CSProof,
    PublicInputs<Base<U>>,
)>
where
    Standard: Distribution<Ext<U>> + Distribution<Base<U>>,
{
    let (r1cs, witness) = crate::circom_to_whir::load_and_convert::<P>(r1cs_path, witness_path)?;
    let scheme = crate::build_proof_schema::<U>(&r1cs, hash_config)?;
    let (proof, public_inputs) = prove_raw_r1cs::<U>(&scheme, r1cs.to_owned(), witness)?;
    Ok((r1cs, scheme, proof, public_inputs))
}

/// Compute the witness from circuit inputs, then produce a WHIR proof (BN254 only).
///
/// `graph_path` is the circuit's witness graph and `inputs_path` a Circom input JSON file,
/// see [`crate::witness_extension`].
#[expect(clippy::type_complexity)]
pub fn prove_circom_inputs<U>(
    r1cs_path: impl AsRef<Path>,
    graph_path: impl AsRef<Path>,
    inputs_path: impl AsRef<Path>,
    hash_config: HashConfig,
) -> Result<(R1CS<Fr>, WhirR1CSScheme<U>, WhirR1CSProof, PublicInputs<Fr>)>
where
    U: FieldHash,
    U::Embedding: Embedding<Source = Fr>,
    Standard: Distribution<Ext<U>> + Distribution<Fr>,
{
    let r1cs = crate::circom_to_whir::circom_r1cs_to_provekit::<Bn254>(r1cs_path)?;
    let witness = crate::witness_extension::generate_witness_from_files(graph_path, inputs_path)?;
    crate::circom_to_whir::validate_witness(&r1cs, &witness)?;
    let scheme = crate::build_proof_schema::<U>(&r1cs, hash_config)?;
    let (proof, public_inputs) = prove_raw_r1cs::<U>(&scheme, r1cs.clone(), witness)?;
    Ok((r1cs, scheme, proof, public_inputs))
}

/// Prove a raw R1CS instance with the given full witness (single commitment, no challenges).
///
/// Uses `w1_size = num_witnesses` and `num_challenges = 0` so the entire witness
/// is committed in one round.
/// This function is inspired by: [https://github.com/worldfnd/provekit/blob/main/tooling/provekit-fixtures/src/harness.rs](https://github.com/worldfnd/provekit/blob/main/tooling/provekit-fixtures/src/harness.rs)
pub fn prove_raw_r1cs<P: ProofField + FieldHash>(
    scheme: &WhirR1CSScheme<P>,
    r1cs: R1CS<Base<P>>,
    witness: Vec<Base<P>>,
) -> Result<(WhirR1CSProof, PublicInputs<Base<P>>)>
where
    Standard: Distribution<Ext<P>> + Distribution<Base<P>>,
{
    let num_witnesses = r1cs.num_witnesses();
    let num_constraints = r1cs.num_constraints();

    let public_inputs: PublicInputs<Base<P>> = if r1cs.num_public_inputs == 0 {
        PublicInputs::new()
    } else {
        PublicInputs::from_vec(witness[1..=r1cs.num_public_inputs].to_vec())
    };

    let instance = public_inputs.hash_bytes::<P>(scheme.hash_config);
    let ds = scheme.create_domain_separator().instance(&instance);
    let mut merlin = ProverState::new(&ds, P::transcript_sponge(scheme.hash_config));

    let commitment = scheme
        .commit(
            &mut merlin,
            num_witnesses,
            num_constraints,
            witness.clone(),
            true,
        )
        .map_err(|e| eyre!(e))?;

    let proof = scheme
        .prove_noir(merlin, r1cs, vec![commitment], witness, &public_inputs)
        .map_err(|e| eyre!(e))?;

    Ok((proof, public_inputs))
}
