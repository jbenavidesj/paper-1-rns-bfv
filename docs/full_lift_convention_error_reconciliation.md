# Full canonical/centered multiplication-bound reconciliation

## 1. Scope and conventions

Let (R=mathbb Z[X]/(X^N+1)), with odd ciphertext modulus (Q), plaintext modulus (t), and
[
Q=tDelta+r,qquad 0le r<t.
]
For a ciphertext component, canonical coefficient lifts lie in ([0,Q-1]). Centered coefficient lifts lie in
([-(Q-1)/2,(Q-1)/2]). The centered lift of a canonical polynomial (c) is
[
c^circ=c-Qalpha_c,
qquad
(alpha_c)_i=lfloor 2c_i/Qfloorin{0,1}.
]

This note derives the one-multiplication error expansion separately for each lift convention. It does not claim that the two integer tensor computations produce the same ciphertext.

## 2. Phase decomposition and quotient bounds

For either convention, write the integer-lift phase as
[
c_0+c_1s=Delta m+e+Qk.
]
The centered phase has
[
c_0^circ+c_1^circ s=Delta m+e+Qk^circ,
quad
k^circ=k-(alpha_{c_0}+alpha_{c_1}s).
]
Thus (m) and (e) are unchanged, but the quotient is not.

Assume \(\|s\|_1\le N\), \(\|m\|_\infty\le M\), and \(\|e\|_\infty\le E\). For canonical lifts, the coefficientwise estimate gives
\[
Q\|k\|_\infty\le (N+1)(Q-1)+\Delta M+E.
\]
Since \(k\) has integer coefficients and the quotient is nonintegral for the configured parameters,
\[
K_{\rm can}=
\left\lfloor\frac{(N+1)(Q-1)+\Delta M+E}{Q}\right\rfloor.
\]
For centered lifts, \(\|\widetilde c_j\|_\infty\le(Q-1)/2\), so
\[
Q\|k^{\rm cen}\|_\infty
\le (N+1)(Q-1)/2+\Delta M+E,
\]
and, again using integrality,
\[
K_{\rm cen}=
\left\lfloor\frac{(N+1)(Q-1)/2+\Delta M+E}{Q}\right\rfloor.
\]
For the parameters in Section 5 these evaluate to \(K_{\rm can}=8193\) and \(K_{\rm cen}=4096\), respectively.
These bounds follow coefficientwise from the negacyclic convolution inequality
(|c_1s|_inftyle|c_1|_infty|s|_1).

## 3. Expansion for either lift convention

Take two ciphertexts with integer-lift phases
[
c_0+c_1s=Delta m_1+e_1+Qk_1,
quad
d_0+d_1s=Delta m_2+e_2+Qk_2.
]
The symbols (c_i,d_i) here must all be interpreted in the same chosen lift convention. Define
[
U_0=c_0d_0,quad U_1=c_0d_1+c_1d_0,quad U_2=c_1d_1,
]
using negacyclic integer multiplication, and
[
v_j=leftlfloorrac{tU_j+lfloor Q/2floor}{Q}ightfloor
quad (j=0,1,2).
]
Set
[
ho_j=v_j-rac{tU_j}{Q}.
]
Since (Q) is odd, this integer rounding rule gives (|ho_j|le1/2).

Let
[
m_1m_2=m_{12}+tH,qquad tDelta=Q-r.
]
Expanding the product of the two phase identities, substituting the three rounded tensor components, and collecting terms gives
[
v_0+v_1s+v_2s^2
=Delta m_{12}+E_{m mult}pmod Q,
]
where the integer-valued aggregate is represented by
[
egin{aligned}
E_{m mult}={}&-rH-rac{Delta r}{Q}m_1m_2
+rac{tDelta}{Q}(m_1e_2+m_2e_1)
+rac{t}{Q}e_1e_2\
&-r(m_1k_2+m_2k_1)
+t(e_1k_2+e_2k_1)
+ho_0+ho_1s+ho_2s^2.
end{aligned}
]
The fractional-looking terms must be interpreted together: the complete expression is an integer polynomial coefficientwise because it equals the difference of integer phase polynomials. The individual rational summands need not be integers.

Crucially, this derivation uses only the phase decomposition and the chosen integer lifts. It is valid for canonical lifts with (K=K_{m can}), and separately for centered lifts with (K=K_{m cen}). It does not assert that the two resulting (v_j) or output phases coincide.

## 4. Why the rounding-residual bound is unchanged

For either lift convention, each coefficientwise rounding residual satisfies
(|ho_j|le1/2). Hence
[
|ho_0+ho_1s+ho_2s^2|_infty
lerac{1+|s|_1+|s^2|_1}{2}
lerac{1+N+N^2}{2},
]
using (|s^2|_1le|s|_1^2le N^2). This part of the conservative bound is convention-independent.

## 5. Recomputed parameter-specific budgets

For
[
N=8192, t=65537, r=2539,quad
Q=421249165630599354127590185589164472945208468246547404789529362433,
]
[
M=32768, E=32770, B=2^{16}, L=14,
]
the quotient bounds are (K_{m can}=8193) and (K_{m cen}=4096).

Only the two quotient-dependent multiplication terms change:
[
r(2NMK),qquad t(2NEK).
]
The plaintext-wrap, message/error cross terms, product-error term, rounding-residual bound, and stated relinearization residual bound are unchanged.

| Quantity | Canonical | Centered |
|---|---:|---:|
| (K) | 8193 | 4096 |
| (E_{m mult}) | 299473831756687933 | 149727778212768317 |
| (E_{m ks}) | 15032156160 | 15032156160 |
| (E_{m total}) | 299473846788844093 | 149727793244924477 |
| (tE_{m total}+rM) | 19626617497000558520893 | 9812710385892698647101 |

Both satisfy (tE_{m total}+rM<Q/2). The centered comparator reduces this conservative aggregate by
[
rac{149746053543919616}{299473846788844093}
approx50.00304873016307%.
]

## 6. Relinearization and implementation boundary

The relinearization bound
[
E_{m ks}le2LN(B-1)
]
is unchanged if the scaled tensor component (v_2) is reduced to its canonical residue modulo (Q) before base-(B) digit decomposition, because the bound assumes only canonical digits (d_jin[0,B)) and the stated evaluation-key residual support. The implementation's auxiliary relinearization API expects canonical residues; a centered-lift multiplication path would therefore need to reduce its scaled components modulo (Q) before calling it.

This note does not implement a centered-lift multiplication path. The centered budget is an independently derived mathematical comparator, not a benchmark or execution result for the current Rust code.

## 7. Interpretation

The arithmetic comparison establishes that the quotient-dependent part of this conservative one-multiplication bound is smaller under centered lifts. It does not establish a new BFV scheme, a new multiplication algorithm, or a novel noise bound relative to the established centered-lift BFV literature. The useful outcome at this stage is a precise reconciliation: the current canonical-lift implementation needs its own canonical-lift correctness analysis; the centered-lift bound cannot simply be copied over without transforming the integer quotient and recomputing the expansion.
