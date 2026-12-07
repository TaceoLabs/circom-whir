# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Overview

`circom-whir` is a Rust crate by TaceoLabs that integrates the WHIR proof system with Circom circuits. The repository is in early development.

## Commands

This project uses [`just`](https://github.com/casey/just) as a task runner. Run `just` to see all available commands.

```bash
just unit-tests        # Run lib tests only (release profile, all features)
just all-rust-tests    # Run all tests across the workspace
just lint              # Run fmt check, clippy, and doc build
just check-pr          # Full pre-PR check: lint + all tests
```

Direct cargo equivalents:
```bash
cargo test --release --workspace --all-features --all-targets   # all tests
cargo fmt --all                                                   # format code
cargo clippy --workspace --all-features --tests --examples --benches --bins -- -D warnings
cargo doc --workspace --no-deps --document-private-items         # build docs
```

To run a single test:
```bash
cargo test --release --all-features <test_name>
```

## Architecture

### Repository structure
- **`/`** — Crate root (Rust 2024 edition, MSRV 1.90)
- **ProveKit** — Git dependency pinned to a `worldfnd/provekit` `main` commit (with the matching `worldfnd/whir` rev); needs the nightly in `rust-toolchain.toml`
- **Witness extension** — `src/witness_extension.rs` computes the witness from inputs with `circom-witness-rs`; `*.graph` artifacts are built outside this repo with its GPL graph builder (see README)

### Profiles
- `ci-dev` — Used in CI for PRs: `opt-level=1`, no incremental compilation
- `profiling` — Inherits from `bench` with debug symbols and thin LTO

### Tooling
- **`cargo-deny`** (`deny.toml`) — Dependency auditing for licenses, advisories, and duplicate crates. Allowed licenses are MIT, Apache-2.0, BSD-2/3-Clause, ISC, MPL-2.0, and a few others. Git sources are only allowed from the `TaceoLabs` and `worldfnd` GitHub orgs.
- **`release-plz`** (`release-plz.toml`) — Automated changelog generation and releases. Commit messages follow conventional commits (`feat:`, `fix:`, `refactor:`, `perf:`, etc.).
- **CI** — GitHub Actions workflows run linting (`rust_lint.yml`) and tests (`rust_test.yml`) on push to `main` and all PRs. Tests use the `ci-dev` profile.

### Clippy enforcement
Clippy runs with `-D warnings` in both CI and the `just lint` command — all warnings must be fixed.

### Docs
`RUSTDOCFLAGS='-D warnings'` is set during doc builds, so documentation warnings are treated as errors.
