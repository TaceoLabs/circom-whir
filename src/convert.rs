//! Conversion from Circom R1CS and witness (taceo-circom-types) to ProveKit types.

use anyhow::{Context, Result, ensure};
use ark_bn254::{Bn254, Fr};
use provekit_common::{FieldElement, R1CS as ProveKitR1CS};
use std::io::BufReader;
use std::path::Path;
use taceo_circom_types::{R1CS as CircomR1CS, Witness as CircomWitness};

/// Load Circom R1CS from a file and convert to ProveKit R1CS.
///
/// Uses BN254 scalar field. Circom variable index 0 is the constant one (same as ProveKit).
/// Public inputs count is taken from the Circom R1CS metadata (`n_pub_in`).
pub fn circom_r1cs_to_provekit(r1cs_path: impl AsRef<Path>) -> Result<ProveKitR1CS> {
    let file = std::fs::File::open(r1cs_path.as_ref())
        .with_context(|| format!("open R1CS file {}", r1cs_path.as_ref().display()))?;
    let reader = BufReader::new(file);
    let circom: CircomR1CS<Bn254> = CircomR1CS::from_reader(reader).context("parse Circom R1CS")?;
    circom_r1cs_to_provekit_impl(&circom)
}

/// Convert an in-memory Circom R1CS to ProveKit R1CS.
pub fn circom_r1cs_to_provekit_impl(circom: &CircomR1CS<Bn254>) -> Result<ProveKitR1CS> {
    let num_variables = circom.num_variables;
    let num_public_inputs = circom.n_pub_in as usize;

    let mut pk = ProveKitR1CS::new();
    pk.num_public_inputs = num_public_inputs;
    pk.add_witnesses(num_variables);

    for (a_vec, b_vec, c_vec) in &circom.constraints {
        let a_terms: Vec<(FieldElement, usize)> = to_sorted_terms(a_vec)?;
        let b_terms: Vec<(FieldElement, usize)> = to_sorted_terms(b_vec)?;
        let c_terms: Vec<(FieldElement, usize)> = to_sorted_terms(c_vec)?;
        pk.add_constraint(&a_terms, &b_terms, &c_terms);
    }

    Ok(pk)
}

fn to_sorted_terms(vec: &[(usize, Fr)]) -> Result<Vec<(FieldElement, usize)>> {
    let mut terms: Vec<(FieldElement, usize)> =
        vec.iter().map(|(idx, coeff)| (*coeff, *idx)).collect();
    terms.sort_by_key(|(_, idx)| *idx);
    Ok(terms)
}

/// Load Circom witness from a file and convert to a vector of ProveKit field elements.
///
/// Witness layout: index 0 is constant 1, then public inputs, then private (matches ProveKit).
pub fn circom_witness_to_provekit(witness_path: impl AsRef<Path>) -> Result<Vec<FieldElement>> {
    let file = std::fs::File::open(witness_path.as_ref())
        .with_context(|| format!("open witness file {}", witness_path.as_ref().display()))?;
    let reader = BufReader::new(file);
    let wit: CircomWitness<Fr> =
        CircomWitness::from_reader(reader).context("parse Circom witness")?;
    Ok(wit.values.into_iter().collect())
}

/// Load Circom R1CS and witness from paths, convert to ProveKit types, and validate.
///
/// Returns (provekit_r1cs, witness_vec, num_public_inputs).
pub fn load_and_convert(
    r1cs_path: impl AsRef<Path>,
    witness_path: impl AsRef<Path>,
) -> Result<(ProveKitR1CS, Vec<FieldElement>, usize)> {
    let r1cs = circom_r1cs_to_provekit(r1cs_path)?;
    let witness = circom_witness_to_provekit(witness_path)?;
    let num_public_inputs = r1cs.num_public_inputs;

    ensure!(
        witness.len() == r1cs.num_witnesses(),
        "witness length {} does not match R1CS num_witnesses {}",
        witness.len(),
        r1cs.num_witnesses()
    );
    ensure!(
        num_public_inputs <= witness.len(),
        "num_public_inputs {} exceeds witness length {}",
        num_public_inputs,
        witness.len()
    );

    Ok((r1cs, witness, num_public_inputs))
}
