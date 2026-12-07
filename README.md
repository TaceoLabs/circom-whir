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

## Tests

The tests use the compiled Poseidon artifacts in `artifacts/`.

```bash
cargo test --release --all-features
just unit-tests   # lib tests only
just all-rust-tests
```
