# Paper 1 — contribution and evidence traceability

Status: research-positioning document, 2026-11-18. This matrix is not a novelty determination or an independent mathematical review.

## Traceability matrix

| Candidate claim | Prior-art boundary | Implementation | Current evidence | Assessment and missing evidence |
|---|---|---|---|---|
| Exact signed integer-lift negacyclic multiplication via auxiliary NTT/CRT | NTT, CRT, signed reconstruction, and auxiliary bases are established. BEHZ and HPS already provide full-RNS BFV multiplication paths; this artifact does not reproduce either. | `src/lib.rs`: `poly_negacyclic_mul_auxiliary_crt`; `bfv_tensor_scale_round_auxiliary`. | Runtime check requires auxiliary modulus product > (2N(Q-1)^2). Sparse comparison with integer oracle; dense deterministic N=8192 reconstruction checked against all four ciphertext-modulus NTT lanes; Python reconstruction audit. | Concrete correctness-reference implementation, not a new multiplication algorithm. Strengthen with randomized/adversarial canonical inputs, a second independent exact implementation, and boundary/failure tests. |
| Parameter-specific signed-CRT uniqueness condition | Centered-CRT uniqueness from a product modulus exceeding twice the coefficient bound is standard. | Runtime bound in `poly_negacyclic_mul_auxiliary_crt`; `scripts/verify_auxiliary_crt.py`. | Nine-prime product reported as 477 bits versus 450-bit signed uniqueness threshold; runtime check and Python audit. | Useful auditable engineering condition, not a novel theorem. Add a concise derivation and a test rejecting an insufficient auxiliary product if feasible. |
| BFV tensor multiplication preserving quotient information before scale-and-round | Integer-lift/tensor/scale is textbook BFV and appears in prior BEHZ/HPS work. | `bfv_tensor_scale_round_auxiliary`: four exact products, two middle products added after reconstruction. | N=8192 synthetic phase-identity test exercises tensoring and relinearization. No matched BEHZ/HPS comparison. | Describe narrowly as an exact BigInt/auxiliary-CRT reference path. Not native full-RNS ciphertext arithmetic, a new BFV multiplication method, or a faster implementation. |
| One multiplication plus one relinearization correctness bound | BFV noise analysis is established; this is a parameter- and support-specific instantiation. | `docs/BFV_CORRECTNESS_AUDIT.md`; `scripts/verify_bfv_bound.py`; manuscript equations. | Integer-only script recomputes seven multiplication terms, relinearization residual, aggregate, and decoding inequality. Assumptions are stated. | Potentially useful instance-specific result, conditional on supports, canonical lifts, and key residual model. Script checks arithmetic, not algebraic proof, samplers, or key generation. Independent proof review and realistic noisy-key integration remain necessary. No arbitrary-depth claim. |
| Independent implementation validation | Reproducible tests and differential checks are methodology, not automatically research novelty. | Rust unit tests; Python audit scripts; GitHub Actions. | Run 64 (commit `05efc0f`): eleven Rust library tests passed; formatting passed; IEEEtran PDF compilation and artifact upload passed; Clippy command passed with warnings; benchmark command completed and printed fresh exploratory estimates. The suite includes a deterministic nonzero-sparse-error relinearization phase test. Dense CRT test is deterministic. Toy encryption/decryption uses caller samples. | Supports only this reconstructed artifact and current tests. Add randomized/property tests, independent cross-checks, and retained logs/artifacts if reproducibility is central. |
| Evaluation-key related-secret transcript analysis | A distinct cryptanalytic question; no attack or reduction is claimed. | Manuscript's conditional algebraic transcript section; no toy search scripts or attack implementation are included. Rust accepts caller-supplied key pairs and does not verify their equations. A deterministic arithmetic test now constructs a key with sparse nonzero errors, but does not validate key generation or sampling. | The former toy exhaustive/MITM/selector numerical results have been withdrawn because their scripts and raw records were unavailable. The Rust suite retains an older zero-error phase-identity test with s=1 and separately includes `full_n8192_relinearization_with_nonzero_sparse_key_errors`, using s=1+X^3 and one nonzero sparse error coefficient (magnitude two) per gadget level. The latter is a constructed arithmetic test, not a sampled evaluation-key experiment. | The conditional algebraic model remains in the manuscript; the prior toy search/LLL/selector numerical claims have been removed from validated results. Any future empirical cryptanalysis must be introduced with source, fixed inputs/seeds, raw outputs, and specialist review. |
| Performance | BEHZ/HPS already have published implementations and comparisons; subsequent work continues optimization. | Criterion harness; `docs/benchmark_results_run17.md`. | Run 50 printed fresh hosted-runner estimates, but prior Criterion sample files were unavailable and CPU/memory details were not retained. No matched baseline. | Not a performance contribution. Keep timings preliminary and non-comparative; no superiority/competitiveness claim. |
| Full RNS-BFV implementation | BEHZ and HPS are established full-RNS BFV variants. | Ciphertext arithmetic is BigInt modulo (Q); four ciphertext primes support differential checks; nine auxiliary primes reconstruct exact products. | Manuscript and README disclose architecture. | Not a native four-lane RNS ciphertext implementation; do not present as a new full-RNS BFV variant. |

## Evidence interpretation

1. **Implemented:** auxiliary-lane NTT products, centered CRT reconstruction, canonical-input checks, coefficientwise scale-and-round, and auxiliary-CRT relinearization routines.
2. **Tested:** NTT roundtrips; auxiliary-prime/root conditions; sparse integer-oracle comparison; dense deterministic reconstruction checked modulo all four ciphertext lanes; toy caller-sample encryption/decryption; an N=8192 zero-error phase identity; and a separate N=8192 constructed-key phase test with nonzero sparse evaluation-key errors.
3. **Analytically bounded:** one multiplication plus one relinearization, conditional on stated supports, canonical lifts, and evaluation-key residual model. The script verifies integer arithmetic and the final inequality, not the proof itself.
4. **Not established:** full RNS architecture; production samplers/key generation; realistic noisy evaluation-key integration; concrete security level; arbitrary depth; constant-time behavior; comparative performance; journal-level novelty.
5. **Withdrawn from validated results:** the earlier supplementary exhaustive/MITM candidate searches, adaptive selector measurements, and numerical LLL-row distribution comparison. Their complete scripts and raw records were not recovered.

## Recommended scientific positioning

> A reconstructed, parameter-specific BFV correctness-reference implementation that uses auxiliary NTT/centered-CRT reconstruction to recover exact signed integer negacyclic products, accompanied by executable arithmetic audits and a conditional one-multiplication/one-relinearization correctness bound.

This describes the artifact; it is not a claim that the combination is novel. Before a journal submission decision, obtain (a) independent review of multiplication and noise-bound derivations, (b) a complete reproducible evidence package for any evaluation-key analysis retained, and (c) a clearly articulated methodological benefit over a direct BigInt oracle and existing BFV/RNS implementations.

## Prior-art anchors

- Bajard, Eynard, Hasan, and Zucca, “A Full RNS Variant of FV like Somewhat Homomorphic Encryption Schemes,” SAC 2016 / IACR ePrint 2016/510 (BEHZ).
- Halevi, Polyakov, and Shoup, “An Improved RNS Variant of the BFV Homomorphic Encryption Scheme,” IACR ePrint 2018/117 / SAC 2019 (HPS).
- Al Badawi et al., “Implementation and Performance Evaluation of RNS Variants of the BFV Homomorphic Encryption Scheme,” IEEE Transactions on Emerging Topics in Computing, 9(2), 941–956, 2021, doi:10.1109/TETC.2019.2902799.
- Shen et al., “Leveraging GPU in Homomorphic Encryption: Framework Design and Analysis of BFV Variants,” IEEE Transactions on Computers, 73(12), 2817–2829, 2024, doi:10.1109/TC.2024.3457733.


## Exact information loss of the adjacent-level map

For the map \(T:R_Q^{14}\to R_Q^{13}\), \((Tx)_j=x_{j+1}-Bx_j\), the manuscript now records that T is surjective and \(\ker T=\{(\lambda,B\lambda,\ldots,B^{13}\lambda):\lambda\in R_Q\}\). Thus the difference vector alone omits one ring element from each original 14-component vector. Applied to the public \(a\)- and \(b\)-vectors, the transformed transcript does not recover their level-zero components; retaining \(a_0,b_0\) together with the differences reconstructs the original vectors. The transformed 13 equations cancel the common target but are a projection, not an information-preserving equivalent reformulation of the 14-equation transcript. This algebraic fact does not imply an attack or security loss.


## Augmented adjacent-difference transcript representation

The manuscript now distinguishes the difference-only projection from an information-preserving augmented change of coordinates. For each 14-component public vector, retain its level-zero component and the 13 adjacent differences. The resulting map is represented by a unit lower-triangular matrix over \(R_Q\), has determinant one, and is bijective; the inverse reconstructs each next component recursively. Applied to the error vector under the conditional independent centered-binomial \(\eta=2\) model, the covariance is \(AA^T\), positive definite with determinant one. In the coordinate order \((e_0,z_0,\ldots,z_{12})\), its diagonal is \(1,B^2+1,\ldots,B^2+1\), its first off-diagonal entries are \(-B\), and all other entries vanish. The augmented coordinates remain correlated. This is an exact coordinate change, not additional leakage or an attack result.


## Sampler evidence correction

The current repository scripts do not implement a random secret/error sampler or construct random evaluation-key transcripts. They audit deterministic arithmetic, parameter identities, CRT reconstruction, and integer correctness bounds. Accordingly, the manuscript no longer describes the uniform-on-five-point law as an executed Python sampler. Uniform and centered-binomial error laws are presented only as distinct conditional models. Support-based correctness claims remain conditional on the explicit support assumptions; no production sampler is implemented or statistically audited.


## Exhaustive joint-feasibility toy experiment (2026-11-19)

A new deterministic C++17 experiment, `scripts/exhaustive_joint_error_toy.cpp`, and its protocol/results record, `docs/exhaustive_joint_error_toy.md`, enumerate the complete finite domain for \(N=4,Q=5,M=E=1,h=2\), across all 24 ternary secrets of support two and \(t\in\{2,3,4\}\). For each canonical pair \((c_0,c_1)\) and plaintext vector, the code forms \(w=c_0+c_1s-\Delta m\), obtains the unique centered residue \(e\) when \(\|e\|_\infty\le1\), and derives \(k=(w-e)/Q\). It evaluates the integer objective \(QT=2Q(me)-2r(mw)+t(2ew-e^2)\) using exact negacyclic arithmetic.

The exhaustive maxima are 222, 362, and 366, respectively, versus rectangular bounds 384, 572, and 576. All 759,375,000 tuples and 98,415,000 compatible tuples are counted in each run. GitHub Actions now compiles the C++ program and checks these three maxima and bounds. GitHub Actions run 98 (`44444323249`, commit `b5781aa`) completed successfully, including the exhaustive C++ step and the existing LaTeX/Rust validation workflow.

**Interpretation:** this is reproducible finite-domain evidence that joint feasibility can tighten a rectangular bound in this toy regime. It is not a scalable analytic bound, not a production-parameter result, and not an evaluation of a BFV encryption sampler. It covers only the isolated \(T\) component, not the full multiplication/relinearization error. Therefore it is a research lead and validation artifact, not yet a paper-level novelty claim.


## Support-conditioned polytope bound (2026-11-19)

A second, more general bound is recorded in `docs/joint_pair_polytope_bound.md` and implemented by `scripts/verify_joint_pair_polytope_bound.py`. For two possibly distinct ciphertexts, the scale-and-round cross term is expressed as a bilinear function (F(x,y)) of scalar coefficient triples (x=(m_1,e_1,w_1)), (y=(m_2,e_2,w_2)). Canonical lifts and secret support at most (h) place each triple in the eight-vertex polytope (mathcal P_h). Since (F) is bilinear, the exact maximum of (|F|) over the continuous relaxation (mathcal P_h\timesmathcal P_h) occurs among 64 vertex pairs. This gives (|(QT_{12})|_\infty\le N\Phi_h).

For the paper parameters, the relative reductions against the separate-product rectangular coefficient bound are 24.1801% at (h=2), 0.0176221% at (h=5461), and 0.0117488% at the universal support bound (h=N=8192). The dense-support improvement is very small. The (h=2) and (h=5461) rows are conditional illustrations, not established properties of the implementation's sampler. The method relaxes the congruence and cross-coefficient consistency; it bounds only the cross-ciphertext multiplication-noise component and does not replace the full correctness bound.

The new script performs exact integer vertex evaluations and checks the toy exhaustive maxima against the resulting coefficient bounds. GitHub Actions run 98 passed the exhaustive C++ experiment. Run 104 (commit `06a411c`) includes the new polytope script; its final result was not yet available when this note was updated. These results are a mathematically checkable refinement candidate, not a novelty determination.


## Congruence-aware scalar relaxation for self-multiplication

The supplementary script `scripts/verify_joint_pair_bound.py` computes an exact integer maximum over the necessary one-coefficient domain
\[
\mathcal D_h=\{(m,e,w): |m|\le M,\ |e|\le E,\ w=e+Qk,\ -h(Q-1)-\Delta m\le w\le(h+1)(Q-1)-\Delta m\}.
\]
It applies to the directed summand in the **self-multiplication** expression for (T), not the general two-input term. The optimizer enumerates every integer (m_y), all breakpoints at which the extremal admissible quotient changes as (e_y) varies, the endpoints (e_x=\pm E,m_x=\pm M), and both admissible quotient endpoints. The resulting scalar maximum is exact for this relaxed one-coefficient domain; summing it over (N) terms gives a safe but coefficient-decoupled bound.

For the current parameters, reductions versus the rectangular directed-term bound are 12.5584% at (h=2), 0.00915237% at (h=5461), and 0.00610195% at (h=8192). This script is supplementary and is not yet part of CI. It does not enforce cross-coefficient negacyclic consistency, sampler behavior, or the complete multiplication/relinearization error. It is not a paper-level novelty claim. The more general continuous-polytope bound above is the current candidate for the two-input cross term.


## Direct prior-art comparison for noise-bound refinements

The literature review identified direct antecedents that prevent a broad "new BFV noise bound" claim:

- Kim, Polyakov, and Zucca, *Revisiting Homomorphic Encryption Schemes for Finite Fields*, IACR ePrint 2021/204 / ASIACRYPT 2021, already gives a BFV quotient bound and a detailed multiplication-noise estimate. It uses the ring expansion factor \(\delta_R\), distinguishes the deterministic \(\delta_R=N\) bound from the empirical \(2\sqrt N\) heuristic, and states a quotient estimate under centered representatives.
- Aggarwal, Li, and Swain, IACR ePrint 2025/899 and ACNS Workshops 2025, directly revisit BFV noise bounds and multiplication by changing secret/error sampling spaces.
- Aggarwal and Swain, IEEE Access 14 (2026), 93185–93196, DOI 10.1109/ACCESS.2026.3705488, extends the sampling-space analysis and reports an OpenFHE implementation and modest multiplication-time improvements.

The current polytope bound is a different calculation, but it is still within this established noise-bound research line. It also uses canonical lifts \([0,Q)\), while the 2021 analysis uses centered representatives; direct numerical comparison is invalid until that convention mismatch is resolved. For the universal support bound \(h=N\), the new polytope estimate improves its own rectangular comparator by only 0.01175%. This is too small to support a standalone novelty claim. The toy exhaustive reduction is evidence that correlations can matter in a finite toy model, not a proof of originality or a practical noise-budget improvement.

**Decision:** retain the bound as a secondary, auditable refinement. Do not put it forward as the paper's principal novelty unless a matched-lift, matched-assumption comparison demonstrates a material advantage over the 2021 and 2025/2026 analyses.
