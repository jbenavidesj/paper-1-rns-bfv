# Independent-prime audit: soundness statement and protocol

## 1. Scope and notation

Fix \(N=8192=2^{13}\) and

\[
Q=421249165630599354127590185589164472945208468246547404789529362433.
\]

The input coefficients are canonical representatives \(a_i,b_i\in\{0,\ldots,Q-1\}\). For \(0\le k<N\), define

\[
c_k^\ast =
\sum_{\substack{0\le i,j<N\\i+j=k}}a_i b_j
-
\sum_{\substack{0\le i,j<N\\i+j=k+N}}a_i b_j.
\]

The two sums contain \(k+1\) and \(N-1-k\) terms, respectively, hence exactly \(N\) terms in total. Therefore

\[
|c_k^\ast|\le N(Q-1)^2=:B.
\]

The verifier requires \(|c_k|\le B\) for every candidate coefficient. These input and candidate bounds are hypotheses of the result.

## 2. Modular audit

Let \(r\) be prime, \(r\equiv1\pmod{2N}\), and let \(\psi\in\mathbb F_r\) have order exactly \(2N\). Since \(N=2^{13}\), the checks

\[
\psi^N\equiv-1\pmod r,\qquad \psi^{2N}\equiv1\pmod r
\]

imply exact order \(2N\): the order divides \(2^{14}\) but does not divide \(2^{13}\).

The negacyclic NTT computes multiplication in \(\mathbb F_r[X]/(X^N+1)\). Thus the inverse transform of the pointwise product equals the exact negacyclic product reduced modulo \(r\). The audit accepts exactly when

\[
c_k\equiv c_k^\ast\pmod r\quad\text{for every }k.
\]

Primality is essential to the field argument; checking the root order alone does not establish primality.

## 3. Error bound

If \(c\ne c^\ast\), there is an index \(k_0\) with nonzero integer error \(d_{k_0}=c_{k_0}-c_{k_0}^\ast\). Since both candidate and exact coefficients have absolute value at most \(B\),

\[
0<|d_{k_0}|\le2B=2N(Q-1)^2.
\]

For the configured parameters, exact integer arithmetic gives

\[
2N(Q-1)^2<2^{450}.
\]

## 4. Lemma: at most seven eligible primes divide a nonzero error

**Lemma.** If \(d\ne0\) and \(|d|<2^{450}\), at most seven distinct primes \(r\ge2^{63}\) divide \(d\).

**Proof.** If \(m\) distinct such primes divide \(d\), their product divides \(|d|\), so

\[
2^{63m}\le\prod_{j=1}^{m}r_j\le|d|<2^{450}.
\]

For \(m\ge8\), \(2^{63m}\ge2^{504}>2^{450}\), a contradiction. Hence \(m\le7\). \(\square\)

Apply this lemma to the fixed nonzero coefficient error \(d_{k_0}\).

## 5. Theorem: finite-pool false-acceptance bound

**Theorem.** Let \(\mathcal P\) be a fixed pool of \(M\ge1\) distinct primes. Each \(r\in\mathcal P\) satisfies \(2^{63}\le r<2^{64}\), \(r\equiv1\pmod{2N}\), is prime, is not in the producer's auxiliary-prime set AUX_Q, and is paired with a root \(\psi_r\) of exact order \(2N\) modulo \(r\).

Fix canonical inputs and a complete candidate satisfying \(|c_k|\le B\), before sampling. Select \(r\) uniformly from \(\mathcal P\), independently of those fixed values, and run the modular audit. If the candidate is incorrect, then

\[
\Pr[\text{false acceptance}]\le\min(1,7/M).
\]

**Proof.** Choose \(k_0\) with \(d_{k_0}\ne0\). Acceptance implies \(r\mid d_{k_0}\). By the lemma, at most seven pool primes divide this error. Uniform selection among \(M\) distinct primes gives probability at most \(7/M\), and probability is at most one. \(\square\)

This is a worst-case information-theoretic bound for one uniform challenge and one candidate fixed independently of it. It is not a claim about BFV semantic security, key generation, or general verifiable FHE.

For a hypothetical pool of \(M=2^{20}\),

\[
7/2^{20}=6.67572021484375\times10^{-6}\approx1/149796.57.
\]

This is an illustrative target, not a claim that such a pool exists in the repository.

## 6. Protocol conditions

To realize the theorem, a protocol must:

1. validate input and candidate dimensions and canonical input ranges;
2. enforce \(|c_k|\le B\);
3. bind the exact ordered inputs, candidate, and parameter identifier to a binding commitment;
4. obtain the challenge only after that commitment is fixed;
5. select uniformly from the fixed pool using rejection sampling or another unbiased mapping;
6. record the commitment, pool-manifest digest, challenge transcript, selected index, and audit result.

The commitment need not hide the candidate; it must prevent replacement after the challenge. If a digest is used, the protocol relies on its binding property. The arithmetic theorem assumes the candidate is fixed.

The challenge must be independent of, and not manipulable by, the candidate-producing party. A public deterministic seed aids reproducibility but does not alone provide an unpredictable post-commit challenge.

For at most \(K\) attempts, provided each attempt fixes its candidate before a fresh independent uniform challenge, the union bound is

\[
\Pr[\text{any false acceptance}]\le\min(1,7K/M).
\]

This does not cover challenge grinding, biased selection, candidate replacement after challenge disclosure, or unbounded retries. Abort and retry policy must be specified.

## 7. Pool construction and reproducibility

A deterministic pool manifest should record \(N\), the interval, congruence class and exclusions; the starting candidate and scan order; the primality test and deterministic full-\(u64\) bases; root-generation and exact-order checks; the ordered \((r,\psi_r)\) list; \(M\); and a digest of a canonical manifest serialization.

Only distinct primes count toward \(M\). Pool generation and validation are setup costs and should be benchmarked separately.

The current prototype contains a reproducible seed prime/root pair and implements bounded deterministic generation and validation of ordered prime pools, SHA-256 binding of the statement and pool, unbiased rejection sampling backed by the operating-system CSPRNG, and transcript serialization/replay verification. Tests exercise small pools (including a three-prime end-to-end flow); they do not establish availability or validation of a very large pool such as $M=2^{20}$. The implementation is a local reference flow, not a distributed protocol: a deployment must ensure the verifier controls challenge generation and that the producer cannot influence or replace the candidate after commitment.

## 8. Limitations

- The theorem concerns incorrect exact integer negacyclic products under the stated canonical-input and candidate bounds.
- It does not establish BFV semantic security, key-generation correctness, or general verifiable-FHE security.
- A single fixed prime has no nontrivial probability guarantee; it may divide a nonzero error.
- The \(7/M\) bound requires uniform post-commit selection from a fixed pool of \(M\) distinct eligible primes.
- The theorem does not cover challenge grinding, biased selection, candidate replacement, or unbounded retries.
- The current benchmark includes prime/root validation, residue conversion, NTT operations, and comparison; it is an experimental hosted-runner measurement, not a controlled performance comparison.
- The signed-input auxiliary-CRT path has a different conservative coefficient bound and requires a separate derivation.

## 9. Reproduction checklist

Independently verify: (1) the exact integer inequality \(2N(Q-1)^2<2^{450}\); (2) primality and exact root order for every pool entry; (3) distinctness and exclusion of AUX_Q; (4) modular NTT results against an exact integer oracle; (5) rejection of corrupted candidates; and, once implemented, (6) unbiased challenge mapping and post-commit ordering.

The repository now implements canonical pool-manifest hashing, bounded deterministic pool generation and validation, OS-CSPRNG-backed unbiased selection, and transcript replay checks, with end-to-end tests over small pools. These local tests do not independently validate a large pool (such as $M=2^{20}$), establish a distributed commit--challenge chronology, or prove that a remote prover cannot replace a candidate. Accordingly, describe the theorem as conditional on an externally enforced post-commit challenge protocol and describe the code as a local reference implementation, not a deployed verifiable-computation protocol.
