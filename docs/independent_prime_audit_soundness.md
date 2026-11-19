# Independent-prime audit: soundness statement and protocol

## Scope

This note specifies the mathematical claim supported by the current one-prime audit prototype and the conditions required for a randomized audit. It does **not** claim that a prime pool or an adversarially secure challenge service has already been implemented.

The statement applies to the canonical-input API at (N=8192), with the configured ciphertext modulus

[
Q=421249165630599354127590185589164472945208468246547404789529362433.
]

Inputs (a_i,b_i) are canonical integers in ([0,Q)). The exact negacyclic product is

[
c_k^* = sum_{i+j=k}a_i b_j -
        sum_{i+j=k+N}a_i b_j,
]

where each sum contains at most (N) terms. Hence

[
|c_k^*| le N(Q-1)^2 = B.
]

The verifier accepts a candidate (c) only if every coefficient satisfies (|c_k|le B). If (c
e c^*), at least one coefficient has a nonzero error (d_k=c_k-c_k^*), and

[
0<|d_k|le 2B=2N(Q-1)^2.
]

For the configured parameters,

[
log_2(2N(Q-1)^2) approx 449.99999999285154,
]

so (2N(Q-1)^2 < 2^{450}).

## Lemma: at most seven eligible primes can divide a nonzero error

Let every eligible audit prime be a distinct prime (rge 2^{63}). If (m) distinct eligible primes divide a nonzero integer (d), their product divides (|d|), and therefore

[
2^{63m}le prod_{j=1}^{m}r_jle |d|<2^{450}.
]

For (m=8), the left side is (2^{504}), a contradiction. Thus (mle 7).

The same argument applies to any nonzero coefficient error (d_k) under the bound above. A modular audit can falsely accept an incorrect candidate only if the selected prime divides every coefficient error; in particular it must divide one fixed nonzero error coefficient. Therefore no more than seven primes in a pool of distinct eligible primes can cause false acceptance for a fixed incorrect candidate.

## Theorem: finite-pool false-acceptance bound

Let (mathcal P) be a fixed, public pool of (M) distinct primes satisfying all of the following:

1. (2^{63}le r<2^{64});
2. (requiv 1pmod{2N});
3. (r
otin	exttt{AUX_Q});
4. (r) is prime and is paired with a publicly validated (psi) of exact order (2N) modulo (r).

Fix the input polynomials and the complete candidate coefficient vector before choosing the audit prime. Select one member of (mathcal P) uniformly, independently of that fixed candidate. The modular NTT audit has

[
Pr[	ext{false accept}]le min(1,7/M).
]

This is a worst-case information-theoretic bound for one challenge and one fixed candidate under the stated coefficient bounds. It is not a cryptographic security claim about the BFV scheme.

For example, a pool of (M=2^{20}) distinct primes would give

[
7/2^{20}approx 6.67572	imes10^{-6},
]

approximately one false acceptance in 149,797 independent challenges in the worst case. This is a target/example pool size, **not a claim that such a pool has already been generated or checked into the repository**.

## Required challenge protocol

A sound one-challenge execution must follow this order:

1. Validate the canonical input vectors and compute or receive the candidate vector.
2. Enforce the candidate coefficient bound (|c_k|le B).
3. Bind the exact ordered candidate vector, inputs, and parameter-set identifier to a commitment (for example, a collision-resistant digest of a canonical serialization).
4. Only after that commitment is fixed, obtain an unbiased challenge independent of the candidate.
5. Map the challenge uniformly to one of the (M) pool entries. Use rejection sampling or another method without modulo bias.
6. Run the audit using that prime and its associated exact-order root. Record the commitment, pool-manifest digest, challenge transcript, selected pool index, and audit result.

The candidate may be public before challenge generation; secrecy is not required for this bound. What matters is that it cannot be changed after the challenge is known. The challenge source must not be controlled or predictable by the party choosing the candidate. Aborts, retries, or multiple candidate submissions must be accounted for: for at most (K) fixed-candidate attempts, a simple union bound is (7K/M), capped at 1. Allowing a prover to see the challenge and then replace the candidate invalidates the argument.

A published deterministic seed is useful for reproducibility, but it is not by itself an adversarially unpredictable challenge. A security-oriented deployment needs an agreed post-commit randomness source and an explicit abort/retry policy.

## Pool construction and reproducibility

A pool manifest must be generated deterministically from a fully specified procedure and checked independently before use. At minimum it must record:

- the parameter (N), interval, congruence class, and exclusion set;
- the starting candidate and deterministic scan order (or a precisely specified sampling procedure);
- the primality test and its full-u64 deterministic bases;
- the root-generation procedure and exact-order checks;
- the exact ordered list of ((r,psi)) pairs, pool size (M), and a cryptographic digest of the canonical manifest.

The pool must contain distinct primes; repeated entries must not be counted toward (M). Pool generation and validation are setup costs and should be benchmarked separately from the per-audit operation. The current implementation contains only one experimental ((r,psi)) pair. It therefore demonstrates the independent modular check and its arithmetic tests, but **does not yet instantiate the randomized theorem**.

## Limitations and interpretation

- The theorem concerns detection of an incorrect exact integer negacyclic product under canonical-input and candidate bounds. It does not establish BFV semantic security, proof of correct key generation, or general verifiable FHE.
- The fixed-prime prototype has no nontrivial probability guarantee: a fixed prime may divide a nonzero error.
- The (7/M) result is conditional on uniform post-commit selection from a fixed pool of distinct eligible primes.
- It does not protect against challenge grinding, biased selection, candidate replacement, or unbounded retries.
- The benchmark currently measures validation of the fixed prime/root on every call as well as residue conversion, NTT operations, and comparison. It is an experimental hosted-runner result, not a controlled performance comparison.
- The bound is specific to canonical inputs in ([0,Q)). The signed-input auxiliary-CRT path has a different conservative coefficient bound and must not inherit this theorem without a separate derivation.

## Reproduction

The current arithmetic constants and verifier are in `src/audit.rs`. The theorem's numeric exponent can be independently checked using arbitrary-precision integer arithmetic:

[
2N(Q-1)^2 < 2^{450} < 2^{8cdot63}.
]

The pool-generation and post-commit challenge protocol remain follow-up implementation work; do not describe them as implemented until the manifest and validation tests exist.
