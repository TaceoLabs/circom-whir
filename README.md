# circom-whir

Prove Circom circuits with the [WHIR](https://github.com/WizardOfMenlo/whir) proof system, using [ProveKit](https://github.com/worldfnd/provekit) as the prover backend.

The crate converts a Circom R1CS and witness into ProveKit types and produces a WHIR proof over the raw R1CS (single commitment, no challenge phase, no Noir). The witness is either read from a `.wtns` file or computed from the circuit inputs with [circom-witness-rs](https://github.com/philsippl/circom-witness-rs).

```
input.json ──(witness graph)──▶ witness ──┐
                                          ├──▶ WHIR proof ──▶ verify
witness.wtns ─────────────────────────────┘        ▲             ▲
circuit.r1cs ──────────────────────────────────────┴─────────────┘
```

## Disclaimer

This repository is experimental. The code has not been audited, and it builds on unreleased, pinned commits of its proving backend. No guarantees are made about its security, correctness or stability; it is provided as is, without warranty of any kind. Do not use it in production.

## Requirements

- The nightly toolchain from `rust-toolchain.toml` (installed automatically by `rustup`). ProveKit is a git dependency pinned to a `main` commit and needs it.
- [`just`](https://github.com/casey/just) for the recipes below (optional).
- `circom` 2.2.2, only for `just demo-semaphore`.

## Quick start

```bash
just demo-poseidon    # Poseidon(2): inputs -> witness -> proof -> verify, via the CLI
just demo-semaphore   # Semaphore v4, depth 30: the same flow, via the library
```

## CLI

Prove from a precomputed witness, or from circuit inputs:

```bash
cargo run --release -- prove --r1cs circuit.r1cs --witness witness.wtns -o proof.np
cargo run --release -- prove --r1cs circuit.r1cs --graph circuit.graph --inputs input.json -o proof.np
```

Verify against the same R1CS:

```bash
cargo run --release -- verify --r1cs circuit.r1cs --proof proof.np
```

- `circuit.r1cs` is the compiled Circom R1CS (binary format), `witness.wtns` the full witness.
- `circuit.graph` and `input.json` are described under [Witness extension](#witness-extension).
- The proof is written in ProveKit's binary format for a `.np` extension and as JSON for `.json`.
- The CLI is fixed to BN254 with the Poseidon2 hash configuration. The proof file does not record the hash configuration.
- Reading a `.np` proof back only works in release builds, which is why the CLI integration test is `#[ignore]`d by default.

## Library

The API is generic over ProveKit's proof field and hash configuration:

```rust
use circom_whir::{prove::prove_circom_r1cs, verify::verify_raw_r1cs};
use provekit_backend_bn254::Bn254Field;
use provekit_common::HashConfig;
use taceo_circom_types::ark_bn254::Bn254;

provekit_backend_bn254::register(); // once, before proving or verifying

let (r1cs, scheme, proof, public_inputs) =
    prove_circom_r1cs::<Bn254Field, Bn254>("circuit.r1cs", "witness.wtns", HashConfig::Poseidon2)?;
verify_raw_r1cs::<Bn254Field>(&proof, &public_inputs, &scheme, &r1cs)?;
```

| Module | Purpose |
|---|---|
| `circom_to_whir` | Load Circom R1CS and `.wtns` files and convert them to ProveKit types |
| `witness_extension` | Compute the witness from circuit inputs (BN254 only) |
| `prove` | `prove_circom_r1cs` (from `.wtns`), `prove_circom_inputs` (from inputs), `prove_raw_r1cs` (in-memory) |
| `verify` | `verify_raw_r1cs` |

The public values of a proof are the circuit's public outputs followed by its public inputs, in Circom's witness order.

## Witness extension

`witness_extension` computes the full witness from circuit inputs with circom-witness-rs. It needs two files:

- `input.json`: a regular Circom input file (signal name to value; decimal strings or numbers, arrays may be nested).
- `circuit.graph`: the circuit's witness graph. It is built once with `circom-witness-graph-builder` from the circom-witness-rs repository. That tool is GPL-3.0 and embeds the Circom 2.2.2 compiler, so it is not a dependency of this crate:

```bash
# in a checkout of circom-witness-rs v0.5.1; trailing arguments are include paths
cargo run --release -p circom-witness-graph-builder -- circuit.circom circuit.graph path/to/circomlib/circuits
```

The graph and the R1CS must come from the same circuit, Circom version and optimization level (`--O2` is the default for both tools, pass `--O1` to both otherwise). Otherwise the witness layout does not match the R1CS.

## Artifacts

| Path | Contents |
|---|---|
| `artifacts/poseidon_main.circom` | `Poseidon(2)` from circomlib v2.0.5 |
| `artifacts/poseidon.{r1cs,graph}` | Compiled from it with Circom 2.2.2 (O2) |
| `artifacts/poseidon.{json,wtns}` | Inputs `[0, 1]` and the matching witness |
| `artifacts/semaphore/` | Semaphore v4 sources, the depth-30 main file and its witness graph; see its README for provenance |

`artifacts/semaphore/semaphore30.r1cs` (3.9 MB) is not checked in. `just semaphore-r1cs` compiles it with `circom` against circomlib v2.0.5, which it clones into `target/circomlib`; `just demo-semaphore` does this automatically.

## Example: Semaphore

`examples/semaphore.rs` runs the whole flow for Semaphore v4 with tree depth 30 (8891 constraints, 4 public values): it samples a random valid input assignment, computes the witness, proves, verifies, and cross-checks the nullifier against the standalone Poseidon circuit.

The Merkle root is an output of the circuit, so the random siblings define the tree: the example does not prove membership in an existing group.

## Development

```bash
just unit-tests       # lib tests (release)
just all-rust-tests   # all tests
just lint             # fmt, clippy, docs
just check-pr         # lint + all tests
cargo test --release --test cli_integration -- --ignored   # CLI round-trip
```

The tests use the Poseidon artifacts in `artifacts/`.
