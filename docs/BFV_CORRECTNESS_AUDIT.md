# Paper 1 — independent BFV correctness-bound audit

## Scope

This note records an independent integer-arithmetic reconstruction of the coefficientwise error budget for one BFV multiplication followed by relinearization. It is an audit artifact, not a production implementation or a cryptographic-security claim.

Run:

```bash
python3 scripts/verify_bfv_bound.py
```

The script checks the parameter identities, the integer quotient bound, each multiplication term, the aggregate, and the sufficient decoding inequality. Quotient bounds use the floor because the quotient coefficients are integers; ceilings are retained for the other conservative upper bounds.

## Parameters and assumptions

\[
N=8192,\quad t=65537,\quad r=2539,\quad
Q=421249165630599354127590185589164472945208468246547404789529362433.
\]
\[
Q=t\Delta+r,\qquad \Delta=\lfloor Q/t\rfloor.
\]

The coefficient bounds are \(M=32768\) and \(E=4N+2=32770\). The gadget parameters are \(B=2^{16}\) and \(L=14\). The public-key/encryption phase-error bound \(E\) is conditional on ternary secret/randomness and error-polynomial coefficients in \([-2,2]\). The generic public-key and encryption APIs accept caller-supplied samples and do not sample or validate those public-key assumptions. Separately, the experimental evaluation-key module samples its own CBD-\(\eta=2\) error polynomials for a caller-supplied ternary secret.

## Tightened canonical quotient bound

For canonical lifts \(c_0,c_1\in[0,Q)\), \(\|s\|_1\le N\), and
\[
c_0+c_1s=\Delta m+e+Qk,
\]
we have
\[
Q\|k\|_\infty\le (N+1)(Q-1)+\Delta M+E.
\]
Since each coefficient of \(k\) is an integer,
\[
K=\left\lfloor
\frac{(N+1)(Q-1)+\Delta M+E}{Q}
\right\rfloor=8193.
\]
The division has a nonzero remainder, so this floor is the tightest integer upper bound. The previous ceiling value \(8194\) was safe but one unit looser. The Rust path validates canonical coefficients; this is the applicable bound for that path.

## Multiplication terms

Let
\[
H_{\max}=\left\lceil\frac{NM^2+M}{t}\right\rceil=134215681,\quad
P_{\max}=NM^2,
\]
\[
C_{\max}=2NME,\qquad F_{\max}=NE^2.
\]

The independently reconstructed terms are:

| Term | Bound |
|---|---:|
| \(rH_{\max}\) | 340,773,614,059 |
| \(\lceil\Delta rP_{\max}/Q\rceil\) | 340,773,611,600 |
| \(\lceil t\Delta C_{\max}/Q\rceil\) | 17,593,259,786,240 |
| \(\lceil tF_{\max}/Q\rceil\) | 1 |
| \(r(2NMK)\) | 11,168,003,206,938,624 |
| \(t(2NEK)\) | 288,287,553,709,178,880 |
| \(\lceil(1+N+N^2)/2\rceil\) | 33,558,529 |

Thus
\[
E_{\rm mult}\le299473831756687933.
\]

The relinearization residual bound is
\[
E_{\rm ks}\le 2LN(B-1)=15032156160.
\]

Therefore
\[
\boxed{E_{\rm total}\le299473846788844093.}
\]

## Decoding check

The sufficient inequality is
\[
tE_{\rm total}+rM<Q/2.
\]
Its left-hand side is
\[
19626617497000558520893.
\]
Equivalently, the exact doubled margin is
\[
Q-2(tE_{\rm total}+rM)
=421249165630599354127590185589164472945208428993312410788412320647>0.
\]
Thus the sufficient decoding inequality holds with a strictly positive margin.

An earlier manuscript draft reported \(576663427140731372\). The independent reconstruction does not reproduce that figure; the tightened, explicitly reproducible bound is \(299473846788844093\). The earlier figure's derivation was not recovered and should not be attributed to this audit script.

## Derivation details and limitations

With \(b=e_{\rm pk}-as\), \(c_0=bu+e_1+\Delta m\), and \(c_1=au+e_2\), the phase is
\[
c_0+c_1s\equiv\Delta m+e_{\rm pk}u+e_1+e_2s\pmod Q.
\]
If \(s,u\) are ternary and the three error polynomials have coefficients in \([-2,2]\), then
\(\|e_{\rm pk}u\|_\infty\le2N\), \(\|e_1\|_\infty\le2\), and
\(\|e_2s\|_\infty\le2N\), giving \(E=4N+2=32770\). This is a conditional support bound, not evidence of an implemented sampler.

For \(P=m_1m_2=m_{12}+tH\), the bounds
\(\|P\|_\infty\le NM^2\) and \(\|m_{12}\|_\infty\le M\) imply
\[
\|H\|_\infty\le\left\lceil\frac{NM^2+M}{t}\right\rceil=134215681.
\]
The quotient/noise cross terms satisfy
\[
\|m_1k_2+m_2k_1\|_\infty\le2NMK,\qquad
\|e_1k_2+e_2k_1\|_\infty\le2NEK.
\]
The three scale-and-round residuals contribute at most
\[
\frac{1+\|s\|_1+\|s^2\|_1}{2}\le\frac{1+N+N^2}{2}.
\]
The relinearization estimate assumes
\(b_j+a_js=B^js^2+\epsilon_j\), \(\|\epsilon_j\|_\infty\le2\), and base-\(B\) digit coefficients in \([0,B)\), yielding
\[
\left\|\sum_{j=0}^{L-1}d_j\epsilon_j\right\|_\infty
\le2LN(B-1)=15032156160.
\]
The relinearization routine checks dimensions, canonical coefficient ranges, and gadget-decomposition exhaustion, but it does not independently verify the evaluation-key relation. The separate audit helper reconstructs the centered residual for a supplied secret, and tests check that generated-key residuals lie in the CBD-\(\eta=2\) support. Full relinearization tests also exercise generated evaluation keys with deterministic test RNGs; these are implementation tests, not production key generation, an entropy-quality assessment, or a sampler side-channel audit.

The bound is conditional on the stated coefficient supports, ternary secret/randomness, canonical-lift convention, and relinearization-residual model. The evaluation-key sampler's deterministic tests establish its finite CBD mapping and exercise sampled outputs, but do not establish production entropy quality, statistical independence under an arbitrary caller-supplied RNG, side-channel behavior, a complete key-generation pipeline, cryptographic security, or arbitrary multiplicative depth. The generic public-key/encryption sampling assumptions remain external to this implementation. The claim is limited to the analyzed multiplication and relinearization step.
