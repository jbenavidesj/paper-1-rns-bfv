# Paper 1 — independent BFV correctness-bound audit

## Scope

This note documents an independent integer-arithmetic reconstruction of the conservative coefficientwise error budget for one BFV multiplication followed by relinearization. It is an audit artifact, not a claim that a production error sampler was audited or that the implementation is secure.

Run:

```bash
python3 scripts/verify_bfv_bound.py
```

The script uses integer-only ceiling division and assertions for the parameter identities, each term, the aggregate, and the sufficient decoding inequality.

## Parameters

[
N=8192,quad t=65537,quad r=2539,quad Q=421249165630599354127590185589164472945208468246547404789529362433.
]

[
Q=tDelta+r,quad Delta=lfloor Q/tfloor.
]

The coefficient bounds are (M=32768), (E=4N+2=32770), and (K=8194). Gadget parameters are (B=2^{16}), (L=14). The phase-error bound (E) is conditional on the stated ternary and error-support assumptions; the script does not establish those assumptions experimentally.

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
| (r(2NMK)) | 11,169,366,322,184,192 |
| (t(2NEK)) | 288,322,740,765,655,040 |
| (lceil(1+N+N^2)/2ceil) | 33,558,529 |

Thus

[
E_{m mult}le299510381928409661.
]

The relinearization residual bound is

[
E_{m ks}le L N(B-1)2=15032156160.
]

Therefore

[
oxed{E_{m total}le299510396960565821.}
]

## Decoding check

The sufficient inequality checked by the script is

[
tE_{m total}+rM<Q/2.
]

Its left-hand side is

[
19629012885604685408829,
]

which is strictly below (Q/2). The script's exact integer margin is positive.

## Superseded manuscript figure

An earlier manuscript draft reported (576663427140731372). The independent reconstruction in this audit does not reproduce that number; it yields (299510396960565821). The earlier figure also satisfies the decoding inequality, but its derivation was not recovered. The manuscript should therefore use the explicitly reproducible bound above, not attribute the earlier figure to this script.

## Limitations

- The bound is conditional on the stated coefficient supports, ternary secret/randomness, canonical-lift convention, and relinearization-residual model.
- The script verifies conservative arithmetic bounds, not cryptographic security.
- It does not establish sampler distributions, production key generation, or constant-time behavior.
- The claim is limited to the analyzed multiplication and relinearization step; it is not a general multiplicative-depth guarantee.
