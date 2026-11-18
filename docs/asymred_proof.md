# AsymRed: correctness proof and scalar reference specification

## 1. Scope and assumptions

Let
\[
B=2^w,\qquad q=B-\delta,
\]
where \(w\in\{54,55\}\), \(h=\lfloor w/2\rfloor=27\), and
\[
1\leq\delta\leq 2^h-1.
\]
The input is an integer \(0\leq z\leq(q-1)^2\). The algorithm returns the unique canonical residue in \([0,q-1]\). This proof concerns exact modular reduction only. It does **not** prove a reduction in BFV ciphertext noise, a security level, or constant-time execution on a particular processor.

## 2. Algorithm

Write
\[
z_H=\lfloor z/B\rfloor,\qquad z_L=z-z_HB,
\]
and compute \(t_1=z_H\delta+z_L\). Split again:
\[
t_{1,H}=\lfloor t_1/B\rfloor,\qquad t_{1,L}=t_1-t_{1,H}B,
\]
then compute \(t_2=t_{1,H}\delta+t_{1,L}\). Finally perform one conditional subtraction:
\[
r=\begin{cases}t_2-q,&t_2\geq q,\\t_2,&t_2<q.\end{cases}
\]
The Rust scalar kernel implements the final selection with a signed mask; its source is `src/asymred.rs`.

## 3. Congruence

Since \(q=B-\delta\), \(B\equiv\delta\pmod q\). Consequently,
\[
z=z_HB+z_L\equiv z_H\delta+z_L=t_1\pmod q.
\]
Applying the same identity to \(t_1=t_{1,H}B+t_{1,L}\) gives
\[
t_1\equiv t_{1,H}\delta+t_{1,L}=t_2\pmod q.
\]
Thus \(t_2\equiv z\pmod q\).

## 4. Range bound

Because \(z\leq(q-1)^2<B^2\), the split is well-defined and nonnegative. A sufficient bound follows from
\[
0\leq z_H\leq B-1,\qquad 0\leq z_L\leq B-1.
\]
Therefore
\[
t_1\leq(B-1)\delta+(B-1)=(B-1)(\delta+1)\leq(B-1)2^h < B2^h.
\]
It follows that \(0\leq t_{1,H}<2^h\). Also \(0\leq t_{1,L}<B\), so
\[
t_2\leq(2^h-1)^2+(B-1)=B+2^{2h}-2^{h+1}.
\]
To show \(t_2<2q=2(B-\delta)\), it is enough to establish
\[
2^{2h}-2^{h+1}+2\delta < B.
\]
Using \(\delta\leq2^h-1\), the left side is at most \(2^{2h}-2\). For \(w=54\), \(B=2^{54}=2^{2h}\), so this is strictly less than \(B\). For \(w=55\), \(B=2^{55}>2^{54}=2^{2h}\), so it is also strictly less than \(B\). Hence \(0\leq t_2<2q\).

## 5. Canonical correction

Given \(0\leq t_2<2q\), either \(t_2<q\), in which case \(r=t_2\), or \(q\leq t_2<2q\), in which case \(r=t_2-q\). In both cases \(0\leq r<q\) and \(r\equiv t_2\equiv z\pmod q\). Therefore \(r=z\bmod q\), in canonical form. Exactly one conditional subtraction is sufficient.

## 6. Integer-width obligations

- The initial product \(z_H\delta\) can require more than 64 bits; the reference uses `u128` for this fold.
- \(t_1<B2^h\), so the second high part is below \(2^h\).
- \(t_2<2q<2^{56}\) for both supported widths, so `u64` safely stores \(t_2\).
- Since \(q<2^{55}\) and \(t_2<2^{56}\), the signed difference \(t_2-q\) is representable in `i64`.

The 64-bit storage of the modulus does not mean that the full product of two 54/55-bit residues fits in 64 bits. A product may require up to 110 bits; the implementation must use a 128-bit intermediate or a correctly reconstructed vector partial-product scheme.

## 7. Constant-time caveat

The mask expression in the scalar kernel avoids a source-level conditional branch, but source code alone does not establish constant-time behavior. A publication-quality claim requires inspection of optimized assembly for each target/compiler configuration and timing/side-channel evaluation. Parameter checks and assertions are outside the hot kernel; callers must enforce the documented preconditions.

## 8. Verification status

The Rust tests check candidate moduli, parameter/domain rejection, boundary neighborhoods, and deterministic inputs against the reference operation `z % q`. Python audits provide additional deterministic reference comparisons. Rust test execution is tracked by the repository's GitHub Actions workflow; do not describe the implementation as Rust-tested until that workflow has completed successfully.
