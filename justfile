[private]
default:
    @just --justfile {{ justfile() }} --list --list-heading $'Project commands:\n'

[group('test')]
unit-tests:
    cargo test --release --all-features --lib

[group('test')]
all-rust-tests:
    cargo test --release --workspace --all-features --all-targets

[group('ci')]
check-pr: lint all-rust-tests

[group('ci')]
lint:
    cargo fmt --all -- --check
    cargo clippy --workspace --all-features --tests --examples --benches --bins -q -- -D warnings
    RUSTDOCFLAGS='-D warnings' cargo doc --workspace -q --no-deps --document-private-items

# Prove and verify Poseidon(2), computing the witness from artifacts/poseidon.json
[group('demo')]
demo-poseidon:
    cargo run --release -- prove --r1cs artifacts/poseidon.r1cs --graph artifacts/poseidon.graph --inputs artifacts/poseidon.json -o target/poseidon_proof.np
    cargo run --release -- verify --r1cs artifacts/poseidon.r1cs --proof target/poseidon_proof.np

# Semaphore (depth 30): random inputs -> witness -> proof -> verify
[group('demo')]
demo-semaphore: semaphore-r1cs
    cargo run --release --example semaphore

# Compile the Semaphore R1CS (not checked in); needs circom 2.2.2 to match the checked-in graph
[group('demo')]
semaphore-r1cs: circomlib
    [ -f artifacts/semaphore/semaphore30.r1cs ] || circom artifacts/semaphore/semaphore30.circom -l target/circomlib/circuits --r1cs --O2 -o artifacts/semaphore

[private]
circomlib:
    [ -d target/circomlib ] || git clone -q --depth 1 --branch v2.0.5 https://github.com/iden3/circomlib target/circomlib
