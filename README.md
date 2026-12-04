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
- An experimental 14-level evaluation-key generator using rejection-sampled uniform masks and CBD-eta2 errors for a caller-supplied ternary secret; this is not complete BFV key generation.
- Scalar AsymRed routines and independent audit scripts.

## Repository provenance

**Important:** this is a reconstruction, not a recovered copy of the original project archive. The Rust library, auxiliary-prime set, roots, tests, and benchmark harness were reconstructed or newly authored for this validation effort. The auxiliary primes and roots are newly selected reconstruction parameters, not parameters recovered from an original source tree. Consult `ORIGINAL_ARCHIVE_PROVENANCE.txt`, `README_RECONSTRUCTION.md`, and `docs/RECONSTRUCTION_STATUS.md`.

## Validation status

The historical baseline validation in GitHub Actions [run 64](https://github.com/jbenavidesj/paper-1-rns-bfv/actions/runs/44436174308) completed successfully for commit `05efc0f71b4d6c87cc4136a4dd893e1da0935603`:
- `cargo fmt --all`: passed.
- `cargo test --release --lib`: 11 passed, 0 failed.
- `cargo clippy --all-targets --all-features`: command passed with lint warnings; not warning-free.
- IEEEtran LaTeX compilation: passed; the PDF and `.log` were uploaded as the `paper1-ieeetran-build` workflow artifact.
- Criterion benchmark commands for the N=8192 arithmetic kernels and scalar AsymRed: completed and printed fresh estimates. Prior Criterion baseline sample files were unavailable, so these are exploratory rather than comparative.

The current PR branch also passed GitHub Actions [run 324](https://github.com/jbenavidesj/paper-1-rns-bfv/actions/runs/47199955189) at commit `138718c815b7b1606b227b22ef123d5e52e2206a`. This run includes the current Rust formatting, tests, lint, independent Python audits, IEEEtran compilation, and N=8192/AsymRed benchmark steps. It is a CI pass, not a cryptographic security assessment.

The independent Python audits also passed in run 64, including parameter/root checks, deterministic arithmetic checks, 800,000 AsymRed reference comparisons, and N=8192 centered-CRT reconstruction checks.

## Preliminary benchmark status

Run 64 printed fresh Criterion estimates (AsymRed 4.8426–4.8613 ns; auxiliary-CRT negacyclic multiplication 76.162–76.260 ms; tensor scale-and-round 312.06–317.15 ms; relinearization 2.0397–2.1027 s). Its logs report that prior baseline sample files were unavailable. These single-session hosted-runner estimates are exploratory, not a controlled comparison; the runner's CPU model and memory configuration were not retained. Neither these estimates nor the earlier run-17 record establishes performance superiority over BEHZ, HPS, or another implementation.

## Important limitations

- The original source archive was not recovered; this package is not byte-identical to it.
- The `eval_key` module now provides rejection-sampled uniform coefficients, a CBD-eta2 error sampler, and a 14-level evaluation-key generator for the configured ciphertext modulus. Its convenience entry point uses `OsRng`; the lower-level API accepts a caller-provided RNG implementing `RngCore + CryptoRng`. The secret polynomial is supplied by the caller and is required to be ternary (coefficients in {-1, 0, 1}), which is the precondition for the documented key-switching error bound; non-ternary inputs are rejected. Secret-key generation is not implemented.
- The generic public-key and encryption routines continue to accept caller-supplied samples. The new evaluation-key routines do not turn the reconstructed harness into a production BFV implementation.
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

The current successful CI run is [run 64](https://github.com/jbenavidesj/paper-1-rns-bfv/actions/runs/44436174308); historical run-17 measurements remain documented in `docs/benchmark_results_run17.md`.

## Relationship to the doctoral research project

This repository is maintained as a **complementary publication**. It does **not** form part of the central body of publications for the doctoral dissertation and should not be interpreted as the doctoral project's main research repository.

The central doctoral research project, *A Unified Lattice-Based Framework for Post-Quantum Cryptography and Privacy-Preserving Machine Learning*, is maintained separately at:

[https://github.com/jbenavidesj/lattice-fhe-ppml](https://github.com/jbenavidesj/lattice-fhe-ppml)

The two repositories have separate GitHub identities and purposes. This Paper 1 repository documents its own reconstructed experimental artifact and validation materials.

## Intended use

This repository is an experimental research artifact for correctness auditing and reproducibility. It is not a production cryptographic library and should not be used to protect sensitive data.

## License

No license has been assigned yet. All rights remain with their respective rights holders.
