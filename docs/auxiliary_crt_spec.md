# Nine-lane auxiliary NTT/CRT path (reconstructed design)

This nine-prime set is newly constructed for this reconstruction. It is **not** claimed to be the original archive's prime set.

## Parameters

- Ring degree: `N = 8192`, negacyclic modulus `X^N + 1`.
- Ciphertext modulus: the configured 218-bit `Q` in `src/lib.rs`.
- Auxiliary primes: nine distinct 53-bit primes, each congruent to `1 mod 16384`.
- Each `AUX_PSI[i]` has exact multiplicative order `16384` modulo `AUX_Q[i]`.
- The product `P = product(AUX_Q)` has 477 bits.

The exact signed coefficient of a negacyclic product of two canonical `Q)-residue polynomials is bounded in magnitude by `N * (Q - 1)^2`.

The parameter audit establishes `P > 2 * N * (Q - 1)^2`, with `floor(P / (2*N*(Q-1)^2)) = 134217728`. Thus nine-lane CRT uniquely recovers the centered integer coefficient, not merely its residue modulo Q. The implementation then performs the coefficientwise BFV scale-and-round.

## Algorithm

For each auxiliary prime, reduce both input polynomials, apply a negacyclic NTT using the supplied primitive `2N)-th root, multiply pointwise, and apply the inverse transform. Reconstruct each coefficient with incremental CRT and center it in `(-P/2, P/2]`. The path rejects noncanonical input coefficients and checks the CRT product bound at runtime.

The same exact multiplier is used for the 14 gadget-level products in the auxiliary relinearization path. The evaluation-key samples remain caller supplied; this code does not generate a production secret, public key, error, or evaluation key.

## Independent verification performed

`scripts/verify_auxiliary_crt.py` checks primality with deterministic 64-bit Miller-Rabin bases, exact root orders, the CRT product bound, a dense `N=8192` centered-CRT result against all four independent ciphertext-modulus NTT lanes, and a sparse signed-integer negacyclic oracle. These Python checks passed. The Rust unit tests cover the same parameter identities, sparse exact oracle, dense four-lane differential, an `N=8192` tensor/relinearization phase identity, and a separate deterministic nonzero-sparse-error relinearization phase test; GitHub Actions run 50 completed with all eleven unit tests passing.

## Limits

- This is a reconstructed nine-lane design, not recovery of original auxiliary primes or source.
- The dense differential checks congruence against the four ciphertext lanes; the CRT uniqueness proof supplies the integer-lift guarantee.
- A first Criterion baseline is recorded in `docs/benchmark_results_run17.md`; it is not a controlled performance comparison.
- The supplied-sample evaluation-key API is not a production key generator.
- The original zero-error phase-identity test and benchmark use synthetic evaluation-key pairs for secret polynomial 1. A separate test uses a constructed key with secret polynomial (1+X^3) and one nonzero sparse error coefficient of magnitude two per gadget level. These tests verify arithmetic identities and the modeled error contribution, not production key generation, sampler distributions, security, or end-to-end BFV behavior.

The selected auxiliary modulus product is:

`390218568198233152274245720845370720892430084258143172411628187947553246538169836703352966583375412940999650655387470965045348949507279531524097`.

The exact signed uniqueness threshold is:

`2907354882776696883596966030694728135253721473617912222324247176008903581798642421986639041875988919536631715498001484976626285848559616`.
