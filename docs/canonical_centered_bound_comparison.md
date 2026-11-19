# Canonical versus centered quotient bounds at N=8192

## Scope

This note compares the existing canonical-lift correctness bound with the corresponding centered-lift bound under the same BFV phase, message/error supports, multiplication expansion, rounding-residual bound, and relinearization model. The centered calculation is a mathematical comparator; the repository's multiplication implementation continues to use canonical input lifts.

## Quotient bounds

For
[
c_0+c_1s=Delta m+e+Qk,
]
with (|s|_1le N), (|m|_inftyle M), and (|e|_inftyle E), canonical coefficients satisfy (|c_{j,i}|le Q-1). Therefore
[
K_{m can}=
leftlceilrac{(N+1)(Q-1)+Delta M+E}{Q}ightceil.
]

For odd (Q), centered coefficients satisfy (|\widetilde c_{j,i}|le(Q-1)/2), giving
[
K_{m cen}=
leftlceilrac{(N+1)(Q-1)/2+Delta M+E}{Q}ightceil.
]

The input phase residue and its decryption error (e) are unchanged by recentering; the integer quotient changes by
(k_{m cen}=k_{m can}-(\alpha_0+\alpha_1s)).

## Recomputed one-multiplication-plus-relinearization budgets

The seven multiplication-error terms are recomputed with the respective quotient bound. Only the two terms involving (K), namely (r(2NMK)) and (t(2NEK)), change. The plaintext-wrap, scale-rounding, and relinearization terms are held fixed. The same sufficient decoding test
[
tE_{m total}+rM<Q/2
]
is applied to both cases.

| Quantity | Canonical lifts | Centered lifts |
|---|---:|---:|
| (K) | 8194 | 4097 |
| Multiplication error (E_{m mult}) | 299510381928409661 | 149764328384490045 |
| Relinearization error (E_{m ks}) | 15032156160 | 15032156160 |
| Total (E_{m total}) | 299510396960565821 | 149764343416646205 |
| (tE_{m total}+rM) | 19629012885604685408829 | 9815105774496825535037 |
| (Q/2-(tE_{m total}+rM)) | 210624582815299677063795092794582236472604214494260816790079272387 | 210624582815299677063795092794582236472604224308167927897939146179 |

The total error-budget reduction in the centered comparator is approximately 49.99694670487032%.

## Interpretation and limitations

1. This is a like-for-like recomputation of the stated conservative error budget, not a comparison of measured ciphertext outputs.
2. It does not mean the current canonical-lift implementation has an incorrect result. Its existing bound remains positive and sufficient under its assumptions.
3. The centered comparator is not implemented in the Rust path. It must not be described as an experimental result of the current code.
4. The arithmetic advantage comes from the smaller integer representatives and the resulting quotient bound. Centered representatives are established BFV practice, so this observation is not by itself a novelty claim.
5. The canonical and centered tensor-and-scale outputs can differ modulo (Q). A centered implementation would be a distinct representative-level multiplication path and would require its own implementation tests and exact CRT reconstruction checks.
6. Both bounds remain conditional on the same ternary/error support and evaluation-key residual assumptions. Neither proves sampler behavior or cryptographic security.

## Reproduction

Run:

```sh
python3 scripts/compare_canonical_centered_bounds.py
```

The script uses integer arithmetic, asserts the parameter identities, verifies each term and aggregate, and checks the decoding inequality for both conventions.
