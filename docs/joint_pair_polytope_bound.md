# A support-conditioned polytope bound for BFV multiplication noise

## Scope

This note derives a deterministic coefficientwise upper bound for the multiplication-noise cross term for **two possibly distinct ciphertexts**. It uses only the support-conditioned interval for the integer-lift quotient representative. It is a bound on one component of the BFV multiplication error, not on the full error after plaintext wrap, scale rounding, and relinearization.

The calculation is parameter-specific and should not be described as a new BFV multiplication algorithm or as a cryptographic security result. Its novelty relative to existing BFV noise analyses remains to be assessed against the literature.

## Scalar constraints from canonical ciphertext components

Let
\[
c_0+c_1s=\Delta m+e+Qk,\qquad w:=e+Qk=c_0+c_1s-\Delta m,
\]
where each coefficient of \(c_0,c_1\) is represented canonically in \([0,Q)\), \(\|m\|_\infty\le M\), and \(\|e\|_\infty\le E\).

If the ternary secret has support at most \(h\), each coefficient of \(c_1s\) is a signed sum of at most \(h\) canonical coefficients. Thus, coefficientwise,
\[
-h(Q-1)\le(c_1s)_i\le h(Q-1).
\]
Conditioning on the message coefficient gives the necessary interval
\[
-h(Q-1)-\Delta m_i\le w_i\le(h+1)(Q-1)-\Delta m_i.
\]

Define the continuous relaxation
\[
\mathcal P_h=\left\{(m,e,w)\in\mathbb R^3:
\begin{array}{l}
-M\le m\le M,\quad -E\le e\le E,\\
-h(Q-1)-\Delta m\le w\le(h+1)(Q-1)-\Delta m
\end{array}\right\}.
\]
Every coefficient triple from a ciphertext satisfying the stated support and norm assumptions belongs to \(\mathcal P_h\). The set also drops the integrality and congruence condition \(w-e\in Q\mathbb Z\), so it is a relaxation and its maxima are safe upper bounds.

The polytope has eight vertices:
\[
m\in\{-M,M\},\quad e\in\{-E,E\},\quad
w\in\{-h(Q-1)-\Delta m,\ (h+1)(Q-1)-\Delta m\}.
\]

## Two-input multiplication term

For two ciphertext phases with triples \((m_1,e_1,w_1)\) and \((m_2,e_2,w_2)\), the cross-ciphertext part of the scale-and-round multiplication error can be written
\[
T_{12}=m_1e_2+m_2e_1
-\frac rQ(m_1w_2+m_2w_1)
+\frac tQ(e_1w_2+e_2w_1-e_1e_2),
\]
where \(Q=t\Delta+r\).

For one pair of polynomial coefficients, define the integer numerator
\[
\begin{aligned}
F(x,y)={}&Q(m_xe_y+m_ye_x)-r(m_xw_y+m_yw_x)\\
&+t(e_xw_y+e_yw_x-e_xe_y),
\end{aligned}
\]
with \(x=(m_x,e_x,w_x)\), \(y=(m_y,e_y,w_y)\).

Let
\[
\Phi_h:=\max_{x,y\in\mathcal P_h}|F(x,y)|.
\]
Because \(F\) is bilinear in \(x\) and \(y\), for fixed \(y\) the maximum of \(|F|\) over \(x\in\mathcal P_h\) is attained at a vertex; applying the same argument to \(y\) shows that the maximum over \(\mathcal P_h\times\mathcal P_h\) is attained at one of the 64 vertex pairs. Therefore \(\Phi_h\) is computed exactly by 64 integer evaluations.

For the negacyclic polynomial product, each output coefficient is a signed sum of \(N\) such pair contributions. Hence
\[
\boxed{\|(QT_{12})\|_\infty\le N\Phi_h.}
\]
This is a deterministic bound for the cross-ciphertext multiplication-noise component under the stated support and norm assumptions.

## Rectangular comparator

Writing
\[
W_h=(h+1)(Q-1)+\Delta M,
\]
the usual separate-product estimate gives
\[
\begin{aligned}
|F(x,y)|\le{}&
2QME+2rMW_h+t(2EW_h+E^2)\\
=:{}&R_h.
\end{aligned}
\]
Thus the conventional coefficientwise comparator is \(NR_h\), while the polytope bound is \(N\Phi_h\). The difference comes from preserving the shared constraints on \(m,e,w\) within each operand rather than maximizing every product term independently.

## Exact parameter evaluation

Parameters:
\[
\begin{aligned}
N&=8192,&Q&=421249165630599354127590185589164472945208468246547404789529362433,\\
t&=65537,&\Delta&=6427654082893622749402477769644086133713909215352356757091862,\\
r&=2539,&M&=32768,&E&=32770.
\end{aligned}
\]

The eight-vertex-pair calculation gives:

| Support bound \(h\) | \(\Phi_h\) | Rectangular \(R_h\) | Relative reduction |
|---:|---:|---:|---:|
| 2 | 5.6734972196544725 × 10^{66} | 7.4828590374464591 × 10^{66} | 24.1801% |
| 5461 | 1.0265774263196584 × 10^{67} | 1.0267583625014376 × 10^{67} | 0.0176221% |
| 8192 | 1.5398643871528328 × 10^{67} | 1.5400453233346120 × 10^{67} | 0.0117488% |

The corresponding coefficientwise bounds are \(N\Phi_h\) and \(NR_h\). The script prints their exact integer values and a maximizing vertex pair. The \(h=8192\) row is the universal support bound when no stronger deterministic support guarantee is available. The smaller values of \(h\) are conditional illustrations; they must not be attributed to the implementation's sampler without separate sampler evidence.

## Reproduction and verification

Run:
\[
\texttt{python scripts/verify\_joint\_pair\_polytope\_bound.py}
\]
The script uses integer arithmetic for all 64 vertex evaluations and checks the expected exact maxima. It also checks that the exhaustive \(N=4,Q=5\) toy maxima (222, 362, 366) lie below the corresponding polytope coefficient bounds (288, 492, 496).

## Interpretation

- This establishes a valid, scalable **support-conditioned upper bound for the cross-ciphertext term**; its computation requires only 64 vertex evaluations, independent of \(N\).
- For a support bound \(h=8192\), the improvement over the rectangular comparator is only about 0.01175%. For \(h=5461\), it is about 0.01762%. These small reductions are unlikely to materially change the paper's aggregate correctness margin.
- The 24.18% reduction at \(h=2\) is conditional on an extremely sparse secret and is not a claim about the current sampler.
- The bound relaxes the congruence \(w-e\in Q\mathbb Z\) and ignores cross-coefficient consistency. A stronger integer certificate may be possible, but is not established here.
- The result covers only the cross-ciphertext multiplication-noise component. It does not replace the complete correctness analysis or establish a new BFV scheme.

Accordingly, this is a mathematically checkable refinement candidate and a basis for literature comparison, not yet a claim of journal-level novelty.


## Prior-art boundary (mandatory before any novelty claim)

Three closely related sources must be treated as direct prior art:

1. Kim, Polyakov, and Zucca, *Revisiting Homomorphic Encryption Schemes for Finite Fields*, IACR ePrint 2021/204 / ASIACRYPT 2021. Their BFV multiplication analysis already derives a quotient bound for the integer-lift term and a full multiplication-noise estimate. They define a ring expansion factor \(\delta_R\) with \(\|ab\|_\infty\le\delta_R\|a\|_\infty\|b\|_\infty\), state the deterministic \(\delta_R=N\) bound, and discuss \(2\sqrt N\) as a closer-to-observed heuristic. Their quotient estimate is \((\delta_R B_{\rm key}+3)/2\) under their centered-representative convention and assumptions. This is directly relevant to our support-conditioned interval and quotient analysis.
2. Aggarwal, Li, and Swain, *Improved Noise Bound in BFV Homomorphic Encryption and Its Application to Multiplication*, IACR ePrint 2025/899, later published as an ACNS Workshops 2025 paper. It changes the secret/error sampling spaces and applies the modified noise analysis to Kim et al.'s multiplication method.
3. Aggarwal and Swain, *Reducing Noise Growth in BFV Homomorphic Encryption: An Improved Sampling Approach for Privacy Preserving Computation*, IEEE Access 14 (2026), 93185–93196, DOI 10.1109/ACCESS.2026.3705488. It develops the sampling-space approach further and reports an OpenFHE evaluation with up to 6.03% lower multiplication execution time.

The present polytope calculation is not the same sampling contribution: it keeps the existing ciphertext/message/error model and maximizes the bilinear two-input summand over a support-conditioned continuous polytope. However, the underlying idea of tightening BFV multiplication noise bounds is already established, and the 2021 paper already treats quotient bounds and multiplication noise. Also, Kim et al.'s cited analysis uses centered representatives, whereas this implementation's audit contract uses canonical lifts in \([0,Q)\); these lift conventions must be reconciled before claiming a strictly stronger result.

**Current assessment:** the polytope inequality is mathematically valid under its stated canonical-lift assumptions, but its gain at the universal dense-support bound \(h=N\) is only 0.01175%. It is therefore not presently a persuasive standalone novelty claim. Keep it as a supplementary deterministic refinement until a matched-assumption comparison against the cited analyses demonstrates a material advantage. The toy exhaustive result is validation of the relaxation on a finite instance, not evidence of novelty.
