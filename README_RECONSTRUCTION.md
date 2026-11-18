# Paper 1 — reconstructed Rust reference harness

This is a **new reconstruction**, not a byte-identical recovery of `paper1_rust_harness_eta2_aligned.zip`. The original archive's recorded SHA-256 is preserved in `ORIGINAL_ARCHIVE_PROVENANCE.txt`; its bytes were not available.

## What is included

- `src/lib.rs`: caller-sample BFV key/encryption/decryption APIs, exact integer-lift tensor path, NTT routines, nine-lane auxiliary CRT multiplication, and auxiliary CRT relinearization.
- `src/asymred.rs`: scalar AsymRed implementation reconstructed from the surviving proof.
- `docs/auxiliary_crt_spec.md`: exactness argument and newly selected auxiliary prime/root set.
- `scripts/verify_auxiliary_crt.py`: independent Python parameter and N=8192 CRT differential audit.
- `benches/`: Criterion benchmarks for N=8192 multiplication, tensoring, relinearization, and AsymRed.
- `.github/workflows/rust.yml`: Rust CI workflow for formatting, tests, lint, and benchmark execution.

## Auxiliary nine-lane design

The nine auxiliary primes and roots are newly constructed, not recovered from the lost archive. Their product is 477 bits and exceeds the signed coefficient reconstruction bound `2*N*(Q-1)^2` by a factor whose integer floor is 134217728. The independent Python audit verifies all nine primes and root orders, a dense N=8192 reconstruction against all four ciphertext-modulus NTT lanes, and a sparse signed-integer oracle.

## Validation status

The Python parameter, API-contract, AsymRed and auxiliary CRT audits passed in the reconstruction environment. The Rust crate has not yet been locally compiled or executed with Cargo. GitHub Actions is configured to perform that step; its logs must be checked before claiming successful Rust execution or benchmark results.

Sampling remains caller-supplied. The crate does not implement a production RNG, centered-binomial sampler, production key generator, or security proof.
