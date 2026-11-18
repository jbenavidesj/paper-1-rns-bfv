#!/usr/bin/env python3
"""Independent Python checks for recovered BFV constants and toy arithmetic."""
from math import prod

N = 8192
T = 65537
Q_LANES = [36028797002170369, 36028796951838721,
           18014398508400641, 18014398507892737]
PSI_LANES = [22505317672356688, 29410112198941026,
             9354911369072846, 12617745759101472]
Q = 421249165630599354127590185589164472945208468246547404789529362433
assert prod(Q_LANES) == Q
for i, (q, psi) in enumerate(zip(Q_LANES, PSI_LANES), 1):
    assert pow(psi, N, q) == q - 1
    assert pow(psi, 2*N, q) == 1
    print(f"PASS lane {i}: psi has exact order 2N (prime/order check)")


def negacyclic(a, b):
    n = len(a)
    out = [0] * n
    for i, x in enumerate(a):
        for j, y in enumerate(b):
            k = i + j
            if k < n:
                out[k] += x*y
            else:
                out[k-n] -= x*y
    return out

# Same deterministic toy sample recorded in the reconstructed Rust unit test.
q, t = 65537*4096 + 1, T
s, a, e = [1,0,-1,0], [3,2,1,4], [1,-1,0,1]
as_ = [x % q for x in negacyclic(a,s)]
b = [(e[i]-as_[i]) % q for i in range(4)]
u, e1, e2, m = [1,0,1,0], [0,1,0,-1], [1,0,-1,0], [3,2,1,0]
delta = q // t
bu = [x % q for x in negacyclic(b,u)]
au = [x % q for x in negacyclic(a,u)]
c0 = [(bu[i]+e1[i]+delta*m[i]) % q for i in range(4)]
c1 = [(au[i]+e2[i]) % q for i in range(4)]
phase_raw = negacyclic(c1,s)
phase = [(c0[i]+phase_raw[i]) % q for i in range(4)]
dec = [((x*t + q//2)//q) % t for x in phase]
assert dec == m, (dec,m)
print("PASS deterministic caller-sample toy BFV encryption/decryption arithmetic")

# Recheck the reconstructed two-fold AsymRed identity on deterministic inputs.
MASK64 = (1 << 64) - 1
def asymred(z, w, delta):
    B = 1 << w
    q0 = B - delta
    zh, zl = z >> w, z & (B-1)
    t1 = zh*delta + zl
    t1h, t1l = t1 >> w, t1 & (B-1)
    t2 = t1h*delta + t1l
    assert 0 <= t2 < 2*q0
    return t2-q0 if t2 >= q0 else t2
state = 0x6A09E667F3BCC909
for w in (54,55):
    for delta in (1,3,17,(1 << (w//2))-1):
        q0 = (1 << w)-delta
        for _ in range(100_000):
            state = (state*6364136223846793005 + 1442695040888963407) & MASK64
            z = ((state << 64) | ((state*0x9E3779B97F4A7C15) & MASK64)) % ((q0-1)**2+1)
            assert asymred(z,w,delta) == z % q0
print("PASS 800,000 deterministic AsymRed reference comparisons")

print("NOTE these Python checks do not compile or execute the Rust crate.")
