//! CLI for proving and verifying Circom R1CS circuits with the WHIR prover.

use clap::{Parser, Subcommand};
use eyre::{Context, Result, eyre};
use provekit_backend_bn254::Bn254Field;
use provekit_common::{HashConfig, ProvekitProof, file};
use taceo_circom_types::ark_bn254::Bn254;

/// Not stored in the proof file, so prove and verify must agree on it.
const HASH_CONFIG: HashConfig = HashConfig::Poseidon2;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "circom-whir")]
#[command(about = "Prove and verify Circom R1CS circuits with ProveKit's WHIR backend")]
struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Produce a WHIR proof from a Circom R1CS and witness
    Prove {
        /// Path to the compiled Circom R1CS file
        #[arg(long, value_name = "FILE")]
        r1cs: PathBuf,

        /// Path to the Circom witness file (e.g. .wtns)
        #[arg(
            long,
            value_name = "FILE",
            required_unless_present = "graph",
            conflicts_with = "graph"
        )]
        witness: Option<PathBuf>,

        /// Path to the circom-witness-rs graph; computes the witness from --inputs instead
        #[arg(long, value_name = "FILE", requires = "inputs")]
        graph: Option<PathBuf>,

        /// Path to the Circom input JSON file
        #[arg(long, value_name = "FILE", requires = "graph")]
        inputs: Option<PathBuf>,

        /// Output path for the proof (.np or .json)
        #[arg(short, long, value_name = "FILE")]
        output: PathBuf,
    },

    /// Verify a WHIR proof against the same Circom R1CS used to produce it
    Verify {
        /// Path to the compiled Circom R1CS file (same as used for proving)
        #[arg(long, value_name = "FILE")]
        r1cs: PathBuf,

        /// Path to the proof file (.np or .json)
        #[arg(long, value_name = "FILE")]
        proof: PathBuf,
    },
}

fn main() -> Result<()> {
    let args = Args::parse();
    provekit_backend_bn254::register();
    match args.command {
        Command::Prove {
            r1cs,
            witness,
            graph,
            inputs,
            output,
        } => {
            let (_, _, whir_r1cs_proof, public_inputs) = match (witness, graph, inputs) {
                (Some(witness), ..) => circom_whir::prove::prove_circom_r1cs::<Bn254Field, Bn254>(
                    &r1cs,
                    &witness,
                    HASH_CONFIG,
                )?,
                (None, Some(graph), Some(inputs)) => circom_whir::prove::prove_circom_inputs::<
                    Bn254Field,
                >(
                    &r1cs, &graph, &inputs, HASH_CONFIG
                )?,
                _ => unreachable!("enforced by clap"),
            };
            let proof = ProvekitProof::<Bn254Field> {
                public_inputs,
                whir_r1cs_proof,
            };
            file::write(&proof, &output).map_err(|e| eyre!(e))?;
        }
        Command::Verify { r1cs, proof } => {
            let proof: ProvekitProof<Bn254Field> = file::read(&proof)
                .map_err(|e| eyre!(e))
                .context("read proof file")?;
            let r1cs = circom_whir::circom_to_whir::circom_r1cs_to_provekit::<Bn254>(r1cs)?;
            let scheme = circom_whir::build_proof_schema::<Bn254Field>(&r1cs, HASH_CONFIG)?;
            circom_whir::verify::verify_raw_r1cs(
                &proof.whir_r1cs_proof,
                &proof.public_inputs,
                &scheme,
                &r1cs,
            )?;
            println!("Proof is valid");
        }
    }
    Ok(())
}
