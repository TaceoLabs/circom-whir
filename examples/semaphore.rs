//! Semaphore v4 with tree depth 30: random valid inputs -> witness -> WHIR proof -> verify.
//!
//! Run with `just demo-semaphore`, which first compiles the R1CS (not checked in).

use ark_bn254::{Bn254, Fr};
use ark_ff::{PrimeField, UniformRand};
use circom_whir::{
    build_proof_schema,
    circom_to_whir::{circom_r1cs_to_provekit, validate_witness},
    prove::prove_raw_r1cs,
    verify::verify_raw_r1cs,
    witness_extension::{Inputs, generate_witness, load_graph},
};
use eyre::{Result, ensure};
use provekit_backend_bn254::Bn254Field;
use provekit_common::HashConfig;
use ruint::aliases::U256;
use std::{path::Path, time::Instant};

const DEPTH: usize = 30;

fn to_u256(x: Fr) -> U256 {
    U256::from_limbs(x.into_bigint().0)
}

/// A valid assignment only needs `secret` below the Baby Jubjub subgroup order (~2^251) and
/// a `DEPTH`-bit leaf index: the Merkle root and the nullifier are outputs of the circuit.
fn random_inputs(rng: &mut impl rand::Rng) -> Inputs {
    let mut field = || to_u256(Fr::rand(rng));
    let secret = field() >> 4;
    let siblings = (0..DEPTH).map(|_| field()).collect();
    let (message, scope) = (field(), field());
    let index = U256::from(rng.gen_range(0..1u64 << DEPTH));
    Inputs::from([
        ("secret".into(), vec![secret]),
        ("merkleProofLength".into(), vec![U256::from(DEPTH)]),
        ("merkleProofIndex".into(), vec![index]),
        ("merkleProofSiblings".into(), siblings),
        ("message".into(), vec![message]),
        ("scope".into(), vec![scope]),
    ])
}

fn main() -> Result<()> {
    provekit_backend_bn254::register();
    let artifacts = Path::new(env!("CARGO_MANIFEST_DIR")).join("artifacts");

    let inputs = random_inputs(&mut rand::thread_rng());

    let t = Instant::now();
    let r1cs = circom_r1cs_to_provekit::<Bn254>(artifacts.join("semaphore/semaphore30.r1cs"))?;
    let graph = load_graph(artifacts.join("semaphore/semaphore30.graph"))?;
    println!(
        "setup:   {:?} ({} constraints, {} witnesses, {} public)",
        t.elapsed(),
        r1cs.num_constraints(),
        r1cs.num_witnesses(),
        r1cs.num_public_inputs
    );

    let t = Instant::now();
    let witness = generate_witness(&graph, &inputs)?;
    validate_witness(&r1cs, &witness)?;
    println!("witness: {:?}", t.elapsed());

    let t = Instant::now();
    let scheme = build_proof_schema::<Bn254Field>(&r1cs, HashConfig::Poseidon2)?;
    let (proof, public_inputs) = prove_raw_r1cs(&scheme, r1cs.clone(), witness)?;
    println!("prove:   {:?}", t.elapsed());

    let t = Instant::now();
    verify_raw_r1cs(&proof, &public_inputs, &scheme, &r1cs)?;
    println!("verify:  {:?}", t.elapsed());

    // Public values are [merkleRoot, nullifier, message, scope].
    let [root, nullifier, message, scope] = public_inputs.0[..] else {
        eyre::bail!("unexpected number of public inputs");
    };
    ensure!(to_u256(message) == inputs["message"][0] && to_u256(scope) == inputs["scope"][0]);

    // Cross-check the nullifier with the standalone Poseidon(2) circuit.
    let poseidon = load_graph(artifacts.join("poseidon.graph"))?;
    let preimage = vec![inputs["scope"][0], inputs["secret"][0]];
    let hash = generate_witness(&poseidon, &Inputs::from([("inputs".into(), preimage)]))?[1];
    ensure!(
        hash == nullifier,
        "nullifier is not Poseidon(scope, secret)"
    );

    println!("merkle root: {root}\nnullifier:   {nullifier}");
    Ok(())
}
