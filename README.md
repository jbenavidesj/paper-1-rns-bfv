# Paper 1 — RNS-BFV Experimental Implementation

**Working title:** *An Experimental RNS-BFV Implementation with Exact Integer-Lift Multiplication and Reproducible Correctness Audits*

This repository contains a reconstructed experimental Rust validation harness and independent Python audit scripts supporting the technical investigation described in Paper 1.

## Research objective

The project investigates an exact integer-lift reference path for selected operations in an RNS-BFV homomorphic-encryption prototype. It makes arithmetic assumptions, parameter constraints, and correctness checks explicit and reproducible.

## Scope

- Polynomial arithmetic for a parameter set targeting N = 8192.
- Four ciphertext-modulus residue lanes.
- A nine-prime auxiliary NTT/CRT reconstruction path.
- Exact integer-lift multiplication and scale-and-round reference routines.
- An experimental auxiliary-CRT relinearization path.
- Scalar AsymRed routines and independent audit scripts.

## Repository provenance

**Important:** this is a reconstruction, not a recovered copy of the original project archive. The Rust library, auxiliary-prime set, roots, tests, and benchmark harness were reconstructed or newly authored for this validation effort. The auxiliary primes and roots are newly selected reconstruction parameters, not parameters recovered from an original source tree. Consult `ORIGINAL_ARCHIVE_PROVENANCE.txt`, `README_RECONSTRUCTION.md`, and `docs/RECONSTRUCTION_STATUS.md`.

## Validation status

GitHub Actions run 38 completed successfully for the manuscript and correctness-bound update:
- `cargo fmt --all`: passed.
- `cargo test --release --lib`: 10 passed, 0 failed.
- `cargo clippy --all-targets --all-features`: command passed with lint warnings; not warning-free.
- Criterion benchmarks for the N=8192 arithmetic kernels and scalar AsymRed: completed.

The independent Python audits recorded in the reconstruction package also passed in run 38, including parameter/root checks, deterministic arithmetic checks, 800,000 AsymRed reference comparisons, and N=8192 centered-CRT reconstruction checks.

## Preliminary benchmark status

The first Criterion baseline (run 17) is recorded in `docs/benchmark_results_run17.md`; run 38 also completed the benchmark command, but no new benchmark measurements are claimed in this manuscript revision. It comes from a hosted Ubuntu 26.04.1 runner whose CPU model and memory configuration were not retained. These figures are preliminary execution measurements, not a controlled comparison with BEHZ, HPS, or another implementation. They do not establish performance superiority.

## Important limitations

- The original source archive was not recovered; this package is not byte-identical to it.
- Sampling is caller supplied. The crate does not implement a production RNG, CBD sampler, or production key generation.
- The tests include a toy caller-sample BFV encrypt/decrypt roundtrip and an N=8192 arithmetic/relinearization phase identity; they are not an end-to-end production BFV evaluation.
- No constant-time, side-channel resistance, security level, or production-readiness claim is made.
- The artifact does not, by itself, establish novelty over existing BFV/RNS multiplication and relinearization methods. Comparison with BEHZ, HPS, and relevant implementation literature remains necessary.

## Reproducing the checks

From the repository root, after installing a current stable Rust toolchain and Python 3:

```bash
python docs/verify_reconstruction_parameters.py
python docs/audit_reconstructed_api.py
python scripts/verify_auxiliary_crt.py
cargo fmt --all -- --check
cargo test --release --lib
cargo clippy --all-targets --all-features
cargo bench --bench bfv_n8192 --bench asymred
```

The recorded successful CI run is linked in `docs/benchmark_results_run17.md`.

## Intended use

This repository is an experimental research artifact for correctness auditing and reproducibility. It is not a production cryptographic library and should not be used to protect sensitive data.

## License

No license has been assigned yet. All rights remain with their respective rights holders.
