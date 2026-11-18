# Reconstruction status (2026-11-18)

## Recovered from surviving artifacts

- Original archive filename and SHA-256 digest are recorded in the surviving manifest, but the original ZIP bytes and full source tree are unavailable.
- Cargo package identity and core dependencies are recorded in the API audit.
- Four ciphertext RNS primes, their negacyclic roots, BFV degree/modulus, gadget base and number of levels are recovered from the manuscript.
- Public-key, encryption and relinearization APIs are caller-sample APIs; production sampling and key generation are not part of the documented crate.

## Newly reconstructed

- Rust arithmetic and API implementation in `src/lib.rs`.
- Scalar AsymRed in `src/asymred.rs`.
- Nine new auxiliary NTT primes and roots, with a signed-CRT exact product path. These are mathematically selected for this reconstruction and are not asserted to match the lost original nine primes.
- N=8192 auxiliary tensor multiplication and auxiliary relinearization.
- Criterion benchmarks and GitHub Actions validation workflow.

## Verification completed in the Python environment

- `scripts/verify_auxiliary_crt.py`: deterministic 64-bit primality, exact root orders, signed CRT bound, dense N=8192 CRT reconstruction checked against all four ciphertext NTT lanes, and sparse signed-integer negacyclic oracle passed.
- The nine-lane CRT modulus product is 477 bits; the signed uniqueness bound is 450 bits; floor of their ratio is 134217728.
- The source/API boundary is checked by `docs/audit_reconstructed_api.py`.
- AsymRed and original parameter audit scripts are retained.

## Rust verification

The reconstructed Rust crate has not yet been verified locally with Cargo. The GitHub Actions workflow is configured to format, compile, run the N=8192 Rust tests, lint, and execute Criterion benchmarks on a Rust runner. Its actual result must be inspected before the manuscript states that Rust execution or performance has been validated.

No security, constant-time, production-readiness, or performance claim follows from this reconstruction.

## Additional mathematical correction

The reconstructed scale-and-round routines use explicit mathematical floor division for negative exact integer lifts. Rust `BigInt` division truncates toward zero; using it directly would be incorrect for negative tensor coefficients. A regression test has been added.
