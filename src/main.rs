//! CLI for proving Circom R1CS circuits with the WHIR prover.

use anyhow::Result;
use clap::Parser;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "circom-whir")]
#[command(about = "Prove Circom R1CS circuits with ProveKit's WHIR backend")]
struct Args {
    /// Path to the compiled Circom R1CS file
    #[arg(long, value_name = "FILE")]
    r1cs: PathBuf,

    /// Path to the Circom witness file (e.g. .wtns)
    #[arg(long, value_name = "FILE")]
    witness: PathBuf,

    /// Output path for the proof (.np or .json)
    #[arg(short, long, value_name = "FILE")]
    output: PathBuf,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let proof = circom_whir::prove_circom_r1cs(&args.r1cs, &args.witness)?;
    provekit_common::file::write(&proof, &args.output)?;
    Ok(())
}
