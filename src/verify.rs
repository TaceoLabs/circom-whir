//! Verify a WHIR proof produced from a raw R1CS.

use ark_std::rand::distributions::{Distribution, Standard};
use eyre::{Result, eyre};
use provekit_common::{Base, Ext, FieldHash, PublicInputs, R1CS, WhirR1CSProof, WhirR1CSScheme};
use provekit_verifier::WhirR1CSVerifier;

/// Verify `proof` against `r1cs` and `public_inputs` using the prover's `scheme`.
pub fn verify_raw_r1cs<U: FieldHash>(
    proof: &WhirR1CSProof,
    public_inputs: &PublicInputs<Base<U>>,
    scheme: &WhirR1CSScheme<U>,
    r1cs: &R1CS<Base<U>>,
) -> Result<()>
where
    Standard: Distribution<Ext<U>>,
{
    scheme
        .verify(proof, public_inputs, r1cs)
        .map_err(|e| eyre!(e))
}
