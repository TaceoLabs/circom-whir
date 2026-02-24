//! CLI for proving and verifying Circom R1CS circuits with the WHIR prover.

use anyhow::Result;
use clap::{Parser, Subcommand};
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
        #[arg(long, value_name = "FILE")]
        witness: PathBuf,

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
    match args.command {
        Command::Prove {
            r1cs,
            witness,
            output,
        } => {
            let proof = circom_whir::prove_circom_r1cs(&r1cs, &witness)?;
            provekit_common::file::write(&proof, &output)?;
        }
        Command::Verify { r1cs, proof } => {
            circom_whir::verify_circom_proof(&r1cs, &proof)?;
            println!("Proof is valid");
        }
    }
    Ok(())
}
