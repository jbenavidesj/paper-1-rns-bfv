# Research direction: adversarially conditioned BFV correctness certificates

Status: hypothesis and experiment protocol, not a novelty claim.

## Motivation

The current implementation has an auditable worst-case coefficient bound for one multiplication and one relinearization. The support-conditioned scalar-polytope refinement is mathematically valid, but at the universal support bound h=N it improves its rectangular comparator by only about 0.01175%. It is not a persuasive principal contribution.

A recent direct antecedent changes the research question: Choe, Kang, and Stehlé, *New IND-CPA-D Attacks on BFV and BGV* (2026), show that adaptive ciphertext selection can skew quotient and embedding behavior so that heuristic average-case noise estimates fail during BFV ciphertext-ciphertext multiplication. Their analysis explicitly distinguishes heuristic estimates from worst-case bounds and recommends worst-case noise analysis as a countermeasure. This work is an attack paper; the present project must not claim to reproduce or improve its attacks.

## Candidate question

Can an exact integer-lift BFV implementation produce a reproducible, input-conditioned correctness certificate for each multiplication node in an adaptively selected ciphertext circuit, using the actual quotient and canonical-embedding structure of the supplied ciphertexts, while remaining sound for the exact integer arithmetic?

The candidate output is a certificate, not a new BFV scheme:
- exact quotient/noise decomposition for each input ciphertext;
- a sound upper bound for the multiplication error before and after scale-and-round;
- a certified decoding-margin result for the resulting node;
- explicit reporting of whether the bound is coefficient-worst-case, embedding-conditioned, or probabilistic.

## Mathematical observation to test

For R=Z[X]/(X^N+1), let omega_j=exp((2j+1)pi i/N), j=0,...,N-1. For an integer polynomial f of degree <N, inverse negacyclic Fourier inversion gives

  f_k = (1/N) sum_j f(omega_j) omega_j^{-k}.

Consequently,

  ||f||_infinity <= max_j |f(omega_j)|,

and for products,

  max_j |(fg)(omega_j)| <=
      (max_j |f(omega_j)|)(max_j |g(omega_j)|).

This suggests an embedding-conditioned product bound that can be much tighter than N||f||_infinity||g||_infinity for structured inputs. It does not guarantee a gain: adversarially selected inputs may maximize one or more root evaluations. The certificate must therefore compute or rigorously enclose all relevant root evaluations, not assume random-like behavior.

For BFV multiplication, the exact phase expansion already contains terms involving message, error, quotient, and scale-rounding residuals. The experiment must preserve their dependencies and use the same integer-lift convention as the implementation. It must not replace the exact quotient by an independent random variable.

## Experiment sequence

1. **Small exact oracle.** For small power-of-two N and toy moduli, enumerate valid ciphertext/message/error/quotient tuples. Include ordinary and deliberately root-skewed coefficient patterns. Compute the exact multiplication phase and decryption result.
2. **Certified embedding enclosure.** Implement interval enclosures for all N complex roots of X^N+1. Verify that the maximum certified rootwise product bound encloses every exact coefficient of the corresponding negacyclic product. Include directed-rounding/error accounting; floating-point point estimates alone are not certificates.
3. **Adversarial stress family.** Construct valid synthetic ciphertexts with fixed known secret and phase relation, varying only the public ciphertext component and the quotient it induces. Test repeated squaring and distinct-input multiplication separately. Do not describe synthetic inputs as honestly sampled encryptions.
4. **N=8192 exact arithmetic.** Cross-check selected adversarial instances against the existing auxiliary NTT/CRT integer-lift implementation. Keep the production canonical path unchanged.
5. **Matched baselines.** Compare (a) the existing coefficient worst-case bound, (b) the current support-conditioned polytope bound, and (c) the proposed certified embedding-conditioned bound on exactly the same inputs and assumptions. Report tightness, runtime, memory, and certificate failures.
6. **Circuit-level composition.** Propagate certified bounds node by node for a fixed circuit. A certificate must reject a node when its conservative bound reaches the decoding threshold; it must never label a probabilistic estimate as a proof.

## Falsification / stop criteria

Stop this line as a novelty candidate if:
- the embedding certificate reduces to the generic N factor for adversarial instances;
- all apparent gains depend on floating-point estimates without rigorous enclosures;
- the bound is simply a restatement of a known canonical-embedding norm inequality without a new dependency-preserving construction;
- it cannot be compared fairly with the 2021 BFV quotient/noise analysis and the 2026 adaptive-skewing analysis;
- the gains are negligible or the certificate costs more than the intended use justifies.

## Prior-art boundary

- Kim, Polyakov, and Zucca, *Revisiting Homomorphic Encryption Schemes for Finite Fields*, ASIACRYPT 2021, already analyze BFV multiplication noise and quotient bounds, including deterministic and heuristic ring-expansion factors.
- Choe, Kang, and Stehlé, *New IND-CPA-D Attacks on BFV and BGV*, full version 2026, demonstrate adaptive ciphertext-skewing attacks against heuristic BFV noise estimates and recommend worst-case noise analysis.
- Existing BFV/RNS multiplication and noise analyses remain prior art. A tighter bound alone is not novel unless its assumptions, dependency model, certificate construction, and practical benefit are materially distinct.

## Current decision

The canonical-versus-centered comparison and the support-conditioned polytope bound remain supplementary analyses. The proposed adversarially conditioned certificate is a research hypothesis. No novelty, security improvement, or journal suitability is established until the experiments and prior-art comparison are complete.
