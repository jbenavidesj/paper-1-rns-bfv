# Paper 1 — reconstructed Rust reference harness

This is a **new reconstruction**, not a byte-identical recovery of `paper1_rust_harness_eta2_aligned.zip`. The original archive's recorded SHA-256 is preserved in `ORIGINAL_ARCHIVE_PROVENANCE.txt`; its bytes were not available.

## What is included

- `src/lib.rs`: caller-sample BFV key/encryption/decryption APIs, exact integer-lift tensor path, NTT routines, nine-lane auxiliary CRT multiplication, and auxiliary CRT relinearization.
- `src/asymred.rs`: scalar AsymRed implementation reconstructed from the surviving proof.
- `docs/auxiliary_crt_spec.md`: exactness argument and newly selected auxiliary prime/root set.
- `scripts/verify_auxiliary_crt.py`: independent Python parameter and N=8192 CRT differential audit.
- `scripts/verify_bfv_bound.py` and `docs/BFV_CORRECTNESS_AUDIT.md`: integer-only one-multiplication correctness-bound audit.
- `benches/`: Criterion benchmarks for N=8192 multiplication, tensoring, relinearization, and AsymRed.
- `.github/workflows/rust.yml`: Rust CI workflow for formatting, tests, lint, and benchmark execution.

## Auxiliary nine-lane design

The nine auxiliary primes and roots are newly constructed, not recovered from the lost archive. Their product is 477 bits and exceeds the signed coefficient reconstruction bound `2*N*(Q-1)^2` by a factor whose integer floor is 134217728. The independent Python audit verifies all nine primes and root orders, a dense N=8192 reconstruction against all four ciphertext-modulus NTT lanes, and a sparse signed-integer oracle.

## Validation status

GitHub Actions run 17 completed successfully:
- `cargo fmt --all`: passed.
- `cargo test --release --lib`: 10 passed, 0 failed.
- `cargo clippy --all-targets --all-features`: command passed with lint warnings; not warning-free.
- Criterion benchmarks for the N=8192 arithmetic kernels and scalar AsymRed completed.

The Python parameter, API-contract, AsymRed and auxiliary CRT audits also passed in the reconstruction environment. See `docs/benchmark_results_run17.md` and `docs/RECONSTRUCTION_STATUS.md` for precise scope and limitations.

Sampling remains caller-supplied. The crate does not implement a production RNG, centered-binomial sampler, production key generator, or security proof. The N=8192 relinearization test checks a synthetic evaluation-key phase identity with secret polynomial 1 and zero evaluation-key error; it is not a realistic noisy-key generation or end-to-end BFV evaluation.

The Criterion relinearization benchmark uses a similarly synthetic, deterministic evaluation key satisfying the exact gadget relation for secret 1. Its time is an arithmetic-kernel baseline, not an estimate for production key generation or a realistic encrypted workload.

## Reproducibility and limits

The hosted runner's CPU model and memory were not retained, and no controlled comparison against BEHZ, HPS, or another library has been performed. The benchmark figures are preliminary and must not be used to claim performance superiority.

No constant-time, side-channel resistance, security level, or production-readiness claim is made. This artifact does not, by itself, establish novelty over existing BFV/RNS multiplication and relinearization methods.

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


## Current validation update — GitHub Actions run 50

Run 50 completed successfully on commit `58eae5b50bfedc1b53c65001cf1209d087070cb4`:

- `cargo fmt --all`: passed.
- `cargo test --release --lib`: 11 passed, 0 failed, including a deterministic (N=8192) relinearization phase test with nonzero sparse evaluation-key errors.
- `cargo clippy --all-targets --all-features`: completed with lint warnings.
- Criterion benchmark command: completed and printed fresh estimates; prior baseline sample files were unavailable, so the estimates are exploratory and non-comparative.
- The nonzero-error test uses a constructed deterministic key. It does not validate production key generation, sampler distributions, or an end-to-end noisy BFV workload.

Run 50: https://github.com/jbenavidesj/paper-1-rns-bfv/actions/runs/44431606184
