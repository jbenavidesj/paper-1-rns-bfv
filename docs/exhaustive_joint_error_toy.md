# Exhaustive toy experiment: joint ciphertext-error constraints

## Purpose and scope

This experiment tests, in a finite toy model, whether retaining the joint relation
between the error representative and quotient,
\[
w=c_0+c_1s-\Delta m=e+Qk,
\]
can give a tighter maximum for the multiplication-error component
\[
QT=2Q(me)-2r(mw)+t(2ew-e^2),
\qquad Q=t\Delta+r,
\]
than a rectangular bound that treats the product terms independently.

This is a **toy-model exhaustive check**, not a security analysis, not a BFV parameter recommendation, and not a proof that the same improvement holds at the paper's production parameters.

## Fully specified finite domain

The C++ program `scripts/exhaustive_joint_error_toy.cpp` fixes
\[
Q=5,\quad N=4,\quad M=1,\quad E=1,\quad h=2,
\]
and runs with each of \(t\in\{2,3,4\}\), setting
\[
\Delta=\lfloor Q/t\rfloor,\qquad r=Q-t\Delta.
\]

It enumerates:

- all 24 ternary secrets \(s\in\{-1,0,1\}^4\) with exactly two nonzero coefficients;
- all \(5^4=625\) canonical vectors for each of \(c_0,c_1\);
- all \(3^4=81\) message vectors \(m\in\{-1,0,1\}^4\).

For every tuple, it computes negacyclic products in \(\mathbb Z[X]/(X^4+1)\), forms
\[
w=c_0+c_1s-\Delta m,
\]
and takes the unique centered representative \(e_i\in[-2,2]\) of \(w_i\bmod 5\). It retains the tuple only if \(\|e\|_\infty\le1\), and then sets \(k=(w-e)/Q\). Since \(2E<Q\), the centered representative is unique.

The total number of tuples is
\[
24\cdot 5^4\cdot5^4\cdot3^4=759{,}375{,}000.
\]

## Rectangular comparison bound

The support constraint gives the coefficientwise necessary bound
\[
\|c_1s\|_\infty\le h(Q-1),
\]
so
\[
\|w\|_\infty\le W:=(h+1)(Q-1)+\Delta M.
\]

Using the standard negacyclic coefficient estimate
\(\|ab\|_\infty\le N\|a\|_\infty\|b\|_\infty\), but bounding each product separately, gives
\[
\begin{aligned}
\|me\|_\infty&\le NME,\\
\|mw\|_\infty&\le NMW,\\
\|ew\|_\infty&\le NEW,\\
\|e^2\|_\infty&\le NE^2.
\end{aligned}
\]
Consequently,
\[
\boxed{
\|QT\|_\infty\le
2QNME+2rNMW+t(2NEW+NE^2).
}
\]
This is the rectangular comparator reported by the program. It is an upper bound, not an assertion that its maximum is attainable.

## Exhaustive results

All 24 secrets are included in each row.

| \(t\) | \(\Delta\) | \(r\) | Total tuples | Compatible tuples | Exhaustive maximum | Rectangular bound |
|---:|---:|---:|---:|---:|---:|---:|
| 2 | 2 | 1 | 759,375,000 | 98,415,000 | **222** | 384 |
| 3 | 1 | 2 | 759,375,000 | 98,415,000 | **362** | 572 |
| 4 | 1 | 1 | 759,375,000 | 98,415,000 | **366** | 576 |

The reductions relative to the rectangular comparator are approximately 42.19%, 36.71%, and 36.46%, respectively. These percentages describe only this finite toy domain.

### Witness for \(t=2\)

\[
\begin{aligned}
s&=(1,1,0,0),&c_0&=(4,3,3,3),&c_1&=(4,4,4,2),\\
m&=(1,1,1,-1),&e&=(-1,-1,-1,1),&w&=(4,9,9,11),\\
k&=(1,2,2,2),&&QT=(18,-114,-222,-150).
\end{aligned}
\]
Thus \(\|QT\|_\infty=222\).

### Witness for \(t=3\) and \(t=4\)

For both values:
\[
\begin{aligned}
s&=(1,1,0,0),&c_0&=(4,2,2,3),&c_1&=(4,4,4,3),\\
m&=(1,1,1,1),&e&=(-1,-1,-1,-1),&w&=(4,9,9,9),\\
k&=(1,2,2,2).
\end{aligned}
\]
The resulting vectors are \(QT=(256,50,-156,-362)\) for \(t=3\), and
\(QT=(258,50,-158,-366)\) for \(t=4\).

## Reproduction

With a C++17 compiler:

```sh
g++ -O3 -std=c++17 -Wall -Wextra -Wpedantic \
  scripts/exhaustive_joint_error_toy.cpp -o exhaustive_joint_error_toy

./exhaustive_joint_error_toy 2
./exhaustive_joint_error_toy 3
./exhaustive_joint_error_toy 4
```

The program prints the domain, enumeration counts, exact maximum, rectangular bound, and a maximizing witness for each run. The enumeration is deterministic and uses integer arithmetic only.

## Interpretation and limitations

1. The computed maximum is exact for the enumerated finite domain and the specified toy parameters.
2. The result demonstrates that the joint feasibility constraints can matter: the exact maximum is below the separate-product rectangular bound in all three tested cases.
3. The search enumerates abstract canonical ciphertext components and bounded plaintext/error representatives. It does **not** enforce a particular public-key or encryption sampler, key-generation distribution, or an actual BFV transcript distribution.
4. The result concerns only \(T\). It does not include plaintext-wrap, scale-rounding, or relinearization/key-switching contributions to the full decryption error.
5. No extrapolation to \(N=8192\), no production-parameter improvement, and no security claim follows from this experiment.

The next mathematical task is to derive an analytic relaxation or certificate for the joint feasible set that scales with \(N\), then evaluate its contribution to the **full** correctness bound. Until that is done, this experiment is supporting evidence for a research direction, not yet a paper-level novelty claim.
