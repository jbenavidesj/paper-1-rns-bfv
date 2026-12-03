# Full canonical/centered multiplication-bound reconciliation

## 1. Scope and conventions

Let \(R=\mathbb Z[X]/(X^N+1)\), with odd ciphertext modulus \(Q\), plaintext modulus \(t\), and
\[
Q=t\Delta+r,\qquad 0\le r<t.
\]
Canonical coefficient lifts lie in \([0,Q-1]\). Centered coefficient lifts lie in
\([-(Q-1)/2,(Q-1)/2]\). For a canonical polynomial \(c\), define its centered lift by
\[
c^\circ=c-Q\alpha_c,\qquad
(\alpha_c)_i=\left\lfloor\frac{2c_i}{Q}\right\rfloor\in\{0,1\}.
\]

This note derives the one-multiplication error expansion separately for each lift convention. It does not claim that the two integer tensor computations produce the same ciphertext.

## 2. Phase decomposition and quotient bounds

For either convention, write the integer-lift phase as
\[
c_0+c_1s=\Delta m+e+Qk.
\]
The centered phase is
\[
c_0^\circ+c_1^\circ s=\Delta m+e+Qk^\circ,\qquad
k^\circ=k-(\alpha_{c_0}+\alpha_{c_1}s).
\]
Thus \(m\) and \(e\) are unchanged, but the integer quotient is not.

Assume \(\|s\|_1\le N\), \(\|m\|_\infty\le M\), and
\(\|e\|_\infty\le E\). For canonical lifts,
\[
Q\|k\|_\infty\le (N+1)(Q-1)+\Delta M+E.
\]
Since the coefficients of \(k\) are integers,
\[
K_{\rm can}=
\left\lfloor
\frac{(N+1)(Q-1)+\Delta M+E}{Q}
\right\rfloor.
\]
For centered lifts, \(\|c_j^\circ\|_\infty\le(Q-1)/2\), so
\[
Q\|k^\circ\|_\infty\le (N+1)(Q-1)/2+\Delta M+E,
\]
and integrality gives
\[
K_{\rm cen}=
\left\lfloor
\frac{(N+1)(Q-1)/2+\Delta M+E}{Q}
\right\rfloor.
\]
For the configured parameters these evaluate to \(8193\) and \(4096\), respectively. Both divisions have nonzero remainders; the floor is therefore the tightest integer upper bound, whereas the previous ceilings were safe but one unit looser.

## 3. Expansion for either lift convention

Take two ciphertexts with integer-lift phases
\[
c_0+c_1s=\Delta m_1+e_1+Qk_1,\qquad
d_0+d_1s=\Delta m_2+e_2+Qk_2.
\]
The symbols \(c_i,d_i\) must all be interpreted in the same chosen lift convention. Define
\[
U_0=c_0d_0,\quad U_1=c_0d_1+c_1d_0,\quad U_2=c_1d_1,
\]
using negacyclic integer multiplication, and
\[
v_j=\left\lfloor\frac{tU_j+\lfloor Q/2\rfloor}{Q}\right\rfloor,
\qquad j=0,1,2.
\]
Set
\[
\rho_j=v_j-\frac{tU_j}{Q}.
\]
Since \(Q\) is odd, this integer rounding rule gives \(|\rho_j|\le1/2\).

Let
\[
m_1m_2=m_{12}+tH,\qquad t\Delta=Q-r.
\]
Expanding the product of the two phase identities, substituting the three rounded tensor components, and collecting terms gives
\[
v_0+v_1s+v_2s^2
=\Delta m_{12}+E_{\rm mult}\pmod Q,
\]
where the integer-valued aggregate is represented by
\[
\begin{aligned}
E_{\rm mult}={}&-rH-\frac{\Delta r}{Q}m_1m_2
+\frac{t\Delta}{Q}(m_1e_2+m_2e_1)
+\frac{t}{Q}e_1e_2\\
&-r(m_1k_2+m_2k_1)
+t(e_1k_2+e_2k_1)
+\rho_0+\rho_1s+\rho_2s^2.
\end{aligned}
\]
The fractional-looking terms must be interpreted together: the complete expression is an integer polynomial coefficientwise because it equals the difference of integer phase polynomials. The individual rational summands need not be integers.

This derivation uses only the phase decomposition and the chosen integer lifts. It is valid for canonical lifts with \(K=K_{\rm can}\), and separately for centered lifts with \(K=K_{\rm cen}\). It does not assert that the two resulting \(v_j\) or output phases coincide.

## 4. Rounding-residual bound

For either lift convention, each coefficientwise rounding residual satisfies
\(|\rho_j|\le1/2\). Hence
\[
\|\rho_0+\rho_1s+\rho_2s^2\|_\infty
\le\frac{1+\|s\|_1+\|s^2\|_1}{2}
\le\frac{1+N+N^2}{2},
\]
using \(\|s^2\|_1\le\|s\|_1^2\le N^2\). This part of the conservative bound is convention-independent.

## 5. Recomputed parameter-specific budgets

For
\[
N=8192,\quad t=65537,\quad r=2539,\quad
Q=421249165630599354127590185589164472945208468246547404789529362433,
\]
and
\[
M=32768,\quad E=32770,\quad B=2^{16},\quad L=14,
\]
the quotient bounds are \(K_{\rm can}=8193\) and \(K_{\rm cen}=4096\).

Only the two quotient-dependent multiplication terms change:
\[
r(2NMK),\qquad t(2NEK).
\]
The plaintext-wrap, message/error cross terms, product-error term, rounding-residual bound, and stated relinearization residual bound are unchanged.

| Quantity | Canonical | Centered |
|---|---:|---:|
| \(K\) | 8193 | 4096 |
| \(E_{\rm mult}\) | 299473831756687933 | 149727778212768317 |
| \(E_{\rm ks}\) | 15032156160 | 15032156160 |
| \(E_{\rm total}\) | 299473846788844093 | 149727793244924477 |
| \(tE_{\rm total}+rM\) | 19626617497000558520893 | 9812710385892698647101 |

Both satisfy \(tE_{\rm total}+rM<Q/2\). The centered comparator reduces this conservative aggregate by
\[
\frac{149746053543919616}{299473846788844093}
\approx50.00304873016307\%.
\]

## 6. Relinearization and implementation boundary

The relinearization bound
\[
E_{\rm ks}\le2LN(B-1)
\]
is unchanged if the scaled tensor component \(v_2\) is reduced to its canonical residue modulo \(Q\) before base-\(B\) digit decomposition, because the bound assumes only canonical digits \(d_j\in[0,B)\) and the stated evaluation-key residual support. The implementation's auxiliary relinearization API expects canonical residues; a centered-lift multiplication path would therefore need to reduce its scaled components modulo \(Q\) before calling it.

The Rust source includes `poly_negacyclic_mul_auxiliary_crt_signed` and `bfv_tensor_scale_round_auxiliary_signed`, which perform exact auxiliary-CRT multiplication and tensor-and-scale arithmetic on signed integer lifts. They are diagnostic/reference entry points, not a complete alternative BFV encryption/evaluation workflow. Accordingly, the centered budget here is an independently derived mathematical comparator, not a bound for the primary canonical-input path and not a benchmark or end-to-end experimental result.

## 7. Interpretation and limitations

The arithmetic comparison establishes that the quotient-dependent part of this conservative one-multiplication bound is smaller under centered lifts. It does not establish a new BFV scheme, a new multiplication algorithm, or a novel noise bound relative to established centered-lift BFV literature.

The primary Rust BFV multiplication path validates and uses canonical coefficient representatives, so the canonical bound is the applicable analysis for that path. Separate signed-lift auxiliary-CRT and tensor-and-scale diagnostic/reference functions are present, but they do not constitute a complete centered-representative BFV workflow. The centered bound therefore remains a mathematical comparator for the primary path; it should not be presented as an end-to-end implementation result.

Both budgets remain conditional on the stated coefficient supports, ternary secret/randomness, and evaluation-key residual model. They do not establish sampler distributions, production key generation, constant-time behavior, cryptographic security, or correctness for arbitrary multiplicative depth.
