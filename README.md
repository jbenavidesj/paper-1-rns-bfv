# Paper 1 — RNS-BFV Experimental Implementation

**Working title:** *An Experimental RNS-BFV Implementation with Exact Integer-Lift Multiplication and Reproducible Correctness Audits*

This repository contains a reconstructed experimental Rust validation harness and independent Python audit scripts supporting the technical investigation described in Paper 1.

## Research objective

The project investigates an exact integer-lift reference path for selected operations in an RNS-BFV homomorphic-encryption prototype. It is intended to make arithmetic assumptions, parameter constraints, and correctness checks explicit and reproducible.

## Scope

- Polynomial arithmetic for a parameter set targeting N = 8192.
- Four ciphertext-modulus residue lanes.
- A nine-prime auxiliary NTT/CRT reconstruction path.
- Exact integer-lift multiplication and scale-and-round reference routines.
- An experimental auxiliary-CRT relinearization path.
- Scalar AsymRed routines and independent audit scripts.

## Repository provenance

**Important:** this is a reconstruction, not a recovered copy of the original project archive. The Rust library, auxiliary-prime set, roots, tests, and benchmark harness were reconstructed or newly authored for this validation effort. The auxiliary primes and roots must therefore be treated as newly selected reconstruction parameters, not as parameters recovered from an original source tree.

The reconstruction package includes provenance notes, parameter specifications, audit scripts, and file checksums. Consult ORIGINAL_ARCHIVE_PROVENANCE.txt, README_RECONSTRUCTION.md, and docs/RECONSTRUCTION_STATUS.md.

## Validation status

The independent Python checks recorded in the reconstruction package have been executed and passed, including parameter/root checks, deterministic arithmetic checks, AsymRed comparisons, and N=8192 centered-CRT reconstruction checks.

**Rust execution is not yet verified.** The Rust code has not yet been compiled or tested by a Rust toolchain in the local reconstruction environment. GitHub Actions validation and Criterion benchmark results must be obtained before any claim of successful Rust execution or performance is made.

No benchmark figures, security level, production-readiness claim, or concrete Ring-LWE security claim is asserted here.

## Reproducing the checks

From the repository root, after installing a current stable Rust toolchain and Python 3:

```bash
python docs/verify_reconstruction_parameters.py
python docs/audit_reconstructed_api.py
python scripts/verify_auxiliary_crt.py
cargo test --release --lib
cargo clippy --all-targets --all-features
cargo bench --bench bfv_n8192 --bench asymred
```

The Rust commands are intended validation steps; they are not reported as passed until their actual logs are available.

## Intended use

This repository is an experimental research artifact for correctness auditing and reproducibility. It is not a production cryptographic library and should not be used to protect sensitive data.

## Research status

The implementation and validation artifact support ongoing assessment of the paper's technical contribution. They do not, by themselves, establish novelty over existing BFV/RNS multiplication and relinearization methods. That question requires a careful comparison with prior work, including BEHZ and HPS.

## License

No license has been assigned yet. All rights remain with their respective rights holders.
