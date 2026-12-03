# Paper 1 — independent BFV correctness-bound audit

## Scope

This note documents an independent integer-arithmetic reconstruction of the conservative coefficientwise error budget for one BFV multiplication followed by relinearization. It is an audit artifact, not a claim that a production error sampler was audited or that the implementation is secure.

Run:

```bash
python3 scripts/verify_bfv_bound.py
```

The script uses exact integer division (floor for the integer quotient bound and ceiling where a term requires an upper rounding) and assertions for the parameter identities, each term, the aggregate, and the sufficient decoding inequality.

## Parameters

[
N=8192,quad t=65537,quad r=2539,quad Q=421249165630599354127590185589164472945208468246547404789529362433.
]

[
Q=tDelta+r,quad Delta=lfloor Q/tfloor.
]

The coefficient bounds are (M=32768), (E=4N+2=32770), and the tightened canonical quotient bound (K=8193). Gadget parameters are (B=2^{16}), (L=14). The phase-error bound (E) is conditional on the stated ternary and error-support assumptions; the script does not establish those assumptions experimentally.

## Quotient bound

For canonical lifts (c_0,c_1in[0,Q)), (|s|_1le N), and

[
c_0+c_1s=Delta m+e+Qk,
]

we use

[
K=leftlceilrac{(Q-1)(N+1)+Delta M+E}{Q}ightceil=8194.
]

## Multiplication terms

Let

[
H_{max}=leftlceilrac{NM^2+M}{t}ightceil=134215681,
quad P_{max}=NM^2,
]

[
C_{max}=2NME,qquad F_{max}=NE^2.
]

The independently reconstructed terms are:

| Term | Bound |
|---|---:|
| (rH_{max}) | 340,773,614,059 |
| (lceilDelta rP_{max}/Qceil) | 340,773,611,600 |
| (lceil tDelta C_{max}/Qceil) | 17,593,259,786,240 |
| (lceil tF_{max}/Qceil) | 1 |
| (r(2NMK)) | 11,168,003,206,938,624 |
| (t(2NEK)) | 288,287,553,709,178,880 |
| (lceil(1+N+N^2)/2ceil) | 33,558,529 |

Thus

[
E_{m mult}le299473831756687933.
]

The relinearization residual bound is

[
E_{m ks}le L N(B-1)2=15032156160.
]

Therefore

[
oxed{E_{m total}le299473846788844093.}
]

## Decoding check

The decryption routine reduces the phase to its canonical residue modulo Q. This representative choice preserves the decoded plaintext: replacing an integer phase representative z by z-kQ changes tz/Q by the integer kt, which disappears after reduction modulo t. The nearest-integer argument therefore also applies when the centered integer lift of the phase is negative.

The sufficient inequality checked by the script is

[
tE_{m total}+rM<Q/2.
]

Its left-hand side is

[
19626617497000558520893,
]

which is strictly below (Q/2). The script's exact integer margin is positive.

More explicitly, the exact doubled margin is

[
Q-2(tE_{\\rm total}+rM)
=421249165630599354127590185589164472945208428993312410788412320647>0.
]

Equivalently, the distance from the left-hand side to (Q/2) is

[
Q/2-(tE_{\\rm total}+rM)
=210624582815299677063795092794582236472604214496656205394206160323>0.
]

## Superseded manuscript figure

An earlier manuscript draft reported (576663427140731372). The independent reconstruction in this audit does not reproduce that number; it yields (299510396960565821). The earlier figure also satisfies the decoding inequality, but its derivation was not recovered. The manuscript should therefore use the explicitly reproducible bound above, not attribute the earlier figure to this script.

## Limitations

- The bound is conditional on the stated coefficient supports, ternary secret/randomness, canonical-lift convention, and relinearization-residual model.
- The script verifies conservative arithmetic bounds, not cryptographic security.
- It does not establish sampler distributions, production key generation, or constant-time behavior.
- The claim is limited to the analyzed multiplication and relinearization step; it is not a general multiplicative-depth guarantee.


## Derivation details for the support parameters

The phase-error and quotient parameters used by the script follow from the
caller-sample API, rather than from an implemented sampler. With
\(b=e_{\rm pk}-as\) and
\(c_0=bu+e_1+\Delta m,\ c_1=au+e_2\), the phase is

\[
c_0+c_1s\equiv\Delta m+e_{\rm pk}u+e_1+e_2s\pmod Q.
\]

If \(s,u\) are ternary and all three error polynomials have coefficients in
\([-2,2]\), then
\(\|e_{\rm pk}u\|_\infty\le2N\),
\(\|e_1\|_\infty\le2\), and
\(\|e_2s\|_\infty\le2N\). Thus
\(E=4N+2=32770\). This is a conditional support bound; the Rust API neither
samples nor validates these inputs.

For canonical \(c_0,c_1\in[0,Q)\), the integer quotient in
\(c_0+c_1s=\Delta m+e+Qk\) satisfies

\[
Q\|k\|_\infty
\le (N+1)(Q-1)+\Delta M+E,
\]
so
\[
K=\left\lceil
\frac{(N+1)(Q-1)+\Delta M+E}{Q}
\right\rceil=8194.
\]

For \(P=m_1m_2=m_{12}+tH\), the bounds
\(\|P\|_\infty\le NM^2\) and
\(\|m_{12}\|_\infty\le M\) imply
\[
\|H\|_\infty\le
\left\lceil\frac{NM^2+M}{t}\right\rceil=134215681.
\]

## Multiplication-bound term derivation

The exact phase expansion in the manuscript gives seven contributions. Put
\(P_{\max}=NM^2\), \(C_{\max}=2NME\), and \(F_{\max}=NE^2\). The first four
bounds follow respectively from the plaintext-wrap bound, the product
coefficient bound, and the negacyclic convolution inequality:

\[
rH_{\max},\quad
\left\lceil\frac{\Delta rP_{\max}}Q\right\rceil,\quad
\left\lceil\frac{t\Delta C_{\max}}Q\right\rceil,\quad
\left\lceil\frac{tF_{\max}}Q\right\rceil.
\]

The quotient/noise cross terms satisfy

\[
\|m_1k_2+m_2k_1\|_\infty\le2NMK,\qquad
\|e_1k_2+e_2k_1\|_\infty\le2NEK.
\]

Finally, because each of the three scale-and-round residuals has
coefficient magnitude at most \(1/2\),

\[
\|\rho_0+\rho_1s+\rho_2s^2\|_\infty
\le\frac{1+\|s\|_1+\|s^2\|_1}{2}
\le\frac{1+N+N^2}{2}.
\]

For the configured parameters, the seven integer ceilings are
340773614059, 340773611600, 17593259786240, 1,
11168003206938624, 288287553709178880, and 33558529. Their sum is
299473831756687933. The script checks these integer values and their sum;
the algebraic expansion and norm inequalities are the mathematical
justification, not the script alone.

For relinearization, if
\(b_j+a_js=B^js^2+\epsilon_j\), \(\|\epsilon_j\|_\infty\le2\), and each
base-\(B\) digit has coefficients in \([0,B)\), then
\[
\left\|\sum_{j=0}^{L-1}d_j\epsilon_j\right\|_\infty
\le2LN(B-1)=15032156160.
\]
The Rust routine does not check the evaluation-key relation. In addition to
the earlier zero-residual test with \(s=1\), the test
\texttt{full\_n8192\_relinearization\_with\_nonzero\_sparse\_key\_errors}
constructs a deterministic key transcript with \(s=1+X^3\), dense gadget
digits, and one nonzero sparse error coefficient of magnitude two at each
level. It verifies the phase against the explicitly accumulated error
contribution and checks the centered accumulated error against the stated
conservative bound. This is a constructed arithmetic test, not production
key generation, a sampled noisy-key distribution, or a sampler audit.

The aggregate is
\[
E_{\rm total}=299510381928409661+15032156160
=299510396960565821,
\]
and the sufficient decoding test is
\[
tE_{\rm total}+rM
=19626617497000558520893<Q/2.
\]
This is a one-multiplication/one-relinearization result under the explicit
support and canonical-lift assumptions. It does not establish arbitrary
depth, production sampling, or security.
