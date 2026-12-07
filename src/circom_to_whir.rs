//! Conversion from Circom R1CS and witness (taceo-circom-types) to ProveKit types.

use ark_ec::pairing::Pairing;
use ark_ff::PrimeField;
use eyre::{Context, Result, ensure};
use provekit_common::R1CS as ProveKitR1CS;
use std::io::BufReader;
use std::path::Path;
use taceo_circom_types::{
    R1CS as CircomR1CS, Witness as CircomWitness, traits::CircomArkworksPairingBridge,
};

/// Load Circom R1CS from a file and convert to ProveKit R1CS.
///
/// Uses BN254 scalar field. Circom variable index 0 is the constant one (same as ProveKit).
/// Public inputs count is taken from the Circom R1CS metadata (`n_pub_in`).
pub fn circom_r1cs_to_provekit<P: Pairing + CircomArkworksPairingBridge>(
    r1cs_path: impl AsRef<Path>,
) -> Result<ProveKitR1CS<P::ScalarField>> {
    let file = std::fs::File::open(r1cs_path.as_ref())
        .with_context(|| format!("open R1CS file {}", r1cs_path.as_ref().display()))?;
    let reader = BufReader::new(file);
    let circom: CircomR1CS<P> =
        CircomR1CS::<P>::from_reader(reader).context("parse Circom R1CS")?;
    circom_r1cs_to_provekit_impl(&circom)
}

/// Convert an in-memory Circom R1CS to ProveKit R1CS.
pub fn circom_r1cs_to_provekit_impl<P: Pairing>(
    circom: &CircomR1CS<P>,
) -> Result<ProveKitR1CS<P::ScalarField>> {
    let num_variables = circom.num_variables;
    let num_public_inputs = (circom.n_pub_in + circom.n_pub_out) as usize; // Does *not* include the public constant 0

    let mut pk = ProveKitR1CS::new();
    pk.num_public_inputs = num_public_inputs;
    pk.add_witnesses(num_variables);

    for (a_vec, b_vec, c_vec) in &circom.constraints {
        let a_terms: Vec<(P::ScalarField, usize)> = to_sorted_terms(a_vec)?;
        let b_terms: Vec<(P::ScalarField, usize)> = to_sorted_terms(b_vec)?;
        let c_terms: Vec<(P::ScalarField, usize)> = to_sorted_terms(c_vec)?;
        pk.add_constraint(&a_terms, &b_terms, &c_terms);
    }

    Ok(pk)
}

fn to_sorted_terms<F: PrimeField>(vec: &[(usize, F)]) -> Result<Vec<(F, usize)>> {
    let mut terms: Vec<(F, usize)> = vec.iter().map(|(idx, coeff)| (*coeff, *idx)).collect();
    terms.sort_by_key(|(_, idx)| *idx);
    Ok(terms)
}

/// Load Circom witness from a file and convert to a vector of ProveKit field elements.
///
/// Witness layout: index 0 is constant 1, then public inputs, then private (matches ProveKit).
pub fn circom_witness_to_provekit<F: PrimeField>(witness_path: impl AsRef<Path>) -> Result<Vec<F>> {
    let file = std::fs::File::open(witness_path.as_ref())
        .with_context(|| format!("open witness file {}", witness_path.as_ref().display()))?;
    let reader = BufReader::new(file);
    let wit: CircomWitness<F> =
        CircomWitness::from_reader(reader).context("parse Circom witness")?;
    Ok(wit.values)
}

/// Load Circom R1CS and witness from paths, convert to ProveKit types, and validate.
#[expect(clippy::type_complexity)]
pub fn load_and_convert<P: Pairing + CircomArkworksPairingBridge>(
    r1cs_path: impl AsRef<Path>,
    witness_path: impl AsRef<Path>,
) -> Result<(ProveKitR1CS<P::ScalarField>, Vec<P::ScalarField>)> {
    let r1cs = circom_r1cs_to_provekit::<P>(r1cs_path)?;
    let witness = circom_witness_to_provekit(witness_path)?;

    validate_witness(&r1cs, &witness)?;

    Ok((r1cs, witness))
}

/// Check that `witness` has the shape `r1cs` expects.
pub fn validate_witness<F: PrimeField>(r1cs: &ProveKitR1CS<F>, witness: &[F]) -> Result<()> {
    ensure!(
        witness.len() == r1cs.num_witnesses(),
        "witness length {} does not match R1CS num_witnesses {}",
        witness.len(),
        r1cs.num_witnesses()
    );
    ensure!(
        r1cs.num_public_inputs < witness.len(),
        "num_public_inputs {} exceeds witness length {}",
        r1cs.num_public_inputs,
        witness.len()
    );
    Ok(())
}
