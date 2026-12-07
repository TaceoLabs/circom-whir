# circom-whir

Integrates the WHIR proof system (via [ProveKit](https://github.com/worldfnd/provekit), pinned to a `main` commit) with Circom circuits: load Circom R1CS and witness, convert to ProveKit types, and produce a WHIR proof using a single-commitment path (no challenges).

## Build and run the CLI

**Prove** (R1CS + witness → proof):

```bash
cargo build --release
cargo run --release -- prove --r1cs circuit.r1cs --witness witness.wtns -o proof.np
```

**Verify** (same R1CS + proof → valid/invalid):

```bash
cargo run --release -- verify --r1cs circuit.r1cs --proof proof.np
```

Inputs: compiled Circom R1CS (binary) and full witness (e.g. `.wtns`). Output: proof file (use `.np` for ProveKit binary format or `.json` for JSON). Use the same R1CS file for both proving and verifying. The CLI is fixed to BN254 with the Poseidon2 hash configuration; the library API is generic over field and hash.

## Witness extension

Instead of a precomputed `.wtns`, the witness can be computed from the circuit inputs with [circom-witness-rs](https://github.com/philsippl/circom-witness-rs) (BN254 only):

```bash
cargo run --release -- prove --r1cs circuit.r1cs --graph circuit.graph --inputs input.json -o proof.np
```

`input.json` is a regular Circom input file. `circuit.graph` is the circuit's witness graph, built once with `circom-witness-graph-builder` from the circom-witness-rs repository (a separate GPL-3.0 tool pinned to Circom 2.2.2, not a dependency of this crate):

```bash
# in a checkout of circom-witness-rs v0.5.1; trailing arguments are include paths
cargo run --release -p circom-witness-graph-builder -- circuit.circom circuit.graph path/to/circomlib/circuits
```

The graph must be built with the same optimization level as the R1CS (`--O2` is the default for both, pass `--O1` otherwise). `artifacts/poseidon.graph` and `artifacts/poseidon.r1cs` were built this way from `artifacts/poseidon_main.circom`.

`just demo-poseidon` runs this flow on the Poseidon artifacts.

In the library, see `witness_extension` and `prove::prove_circom_inputs`.

## Example: Semaphore

`examples/semaphore.rs` runs the whole flow for the Semaphore v4 circuit with tree depth 30 (8891 constraints): it samples a random valid input assignment, computes the witness, proves and verifies.

```bash
just demo-semaphore
```

The circuit sources and the witness graph are in `artifacts/semaphore/`. The R1CS (3.9 MB) is not checked in; the recipe first compiles it with `circom` (2.2.2, to match the graph) against circomlib v2.0.5, which it clones into `target/`.

## Tests

The tests use the compiled Poseidon artifacts in `artifacts/`.

```bash
cargo test --release --all-features
just unit-tests   # lib tests only
just all-rust-tests
```
