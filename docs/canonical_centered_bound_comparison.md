# Canonical versus centered quotient bounds at N=8192

## Scope

This note compares the integer quotient bounds for canonical and centered representatives under the same BFV phase, message/error supports, multiplication expansion, rounding-residual bound, and relinearization model. The primary Rust BFV tensor-and-scale path validates and uses canonical input lifts. The source also exposes `bfv_tensor_scale_round_auxiliary_signed` and the lower-level signed auxiliary-CRT multiplier as diagnostic/reference routines for signed integer lifts. These routines do not replace the canonical BFV API or establish a complete centered-representative encryption/evaluation workflow. The centered bound is a separate mathematical comparator and is not a bound for the primary canonical-input path.

## Quotient bounds

For
\[
c_0+c_1s=\Delta m+e+Qk,
\]
with \(\|s\|_1\le N\), \(\|m\|_\infty\le M\), and
\(\|e\|_\infty\le E\), canonical coefficients satisfy
\(|c_{j,i}|\le Q-1\). Therefore
\[
K_{\rm can}=
\left\lfloor
\frac{(N+1)(Q-1)+\Delta M+E}{Q}
\right\rfloor=8193.
\]

For odd \(Q\), centered coefficients satisfy
\(|\widetilde c_{j,i}|\le(Q-1)/2\), giving
\[
K_{\rm cen}=
\left\lfloor
\frac{(N+1)(Q-1)/2+\Delta M+E}{Q}
\right\rfloor=4096.
\]

Both divisions have nonzero remainders. The floor, rather than the ceiling, is the tightest integer upper bound because each quotient coefficient is integral. Recentring leaves the input phase residue and its decryption error unchanged; the integer quotient changes by
\(k_{\rm cen}=k_{\rm can}-(\alpha_0+\alpha_1s)\).

## Recomputed one-multiplication-plus-relinearization budgets

Only the two quotient-dependent multiplication terms,
\(r(2NMK)\) and \(t(2NEK)\), change. The plaintext-wrap, scale-rounding, and relinearization terms are held fixed.

| Quantity | Canonical lifts | Centered comparator |
|---|---:|---:|
| Integer quotient bound \(K\) | 8193 | 4096 |
| Multiplication error \(E_{\rm mult}\) | 299473831756687933 | 149727778212768317 |
| Relinearization error \(E_{\rm ks}\) | 15032156160 | 15032156160 |
| Total \(E_{\rm total}\) | 299473846788844093 | 149727793244924477 |
| \(tE_{\rm total}+rM\) | 19626617497000558520893 | 9812710385892698647101 |
| \(Q-2(tE_{\rm total}+rM)\) | 421249165630599354127590185589164472945208428993312410788412320647 | 421249165630599354127590185589164472945208448621126633004132068231 |

Both doubled margins are strictly positive, so both budgets satisfy
\[
tE_{\rm total}+rM<Q/2.
\]
The centered comparator reduces this conservative total error budget by approximately 50.00304873016307% relative to the tightened canonical bound.

## Interpretation and limitations

1. This is a like-for-like recomputation of analytical bounds, not a comparison of measured ciphertext outputs.
2. The canonical result \(K=8193\) is the applicable bound for the current Rust path, which validates canonical coefficients.
3. The centered result \(K=4096\) is not the bound for the primary canonical-input BFV path. A signed-lift tensor-and-scale diagnostic/reference routine exists in Rust, but it is not integrated as a complete alternative BFV workflow and its existence alone does not validate an end-to-end centered convention.
4. The arithmetic difference follows from the smaller centered representatives and resulting quotient bound. Centered representatives are established BFV practice; this observation alone is not a novelty claim.
5. Canonical and centered tensor-and-scale outputs can differ modulo \(Q\). A centered implementation would be a distinct representative-level multiplication path and would require its own implementation tests and exact CRT reconstruction checks.
6. Both bounds remain conditional on the same ternary/error support and evaluation-key residual assumptions. Neither proves sampler behavior, production key generation, constant-time behavior, or cryptographic security.

## Reproduction

Run:

```sh
python3 scripts/compare_canonical_centered_bounds.py
```

The script uses exact integer arithmetic, asserts the parameter identities, verifies the integer quotient bounds and each error term, and checks the sufficient decoding inequality for both conventions.
