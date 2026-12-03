#!/usr/bin/env python3
"""Independent integer-arithmetic audit of the one-multiplication BFV error bound.

This script checks the conservative coefficientwise bounds recorded in
BFV_CORRECTNESS_AUDIT.md. It is not a production BFV implementation,
sampler audit, or security estimate.
"""
N = 8192
M = 32768
t = 65537
r = 2539
K = 8193
E = 4 * N + 2
B = 1 << 16
L = 14
Q = 421249165630599354127590185589164472945208468246547404789529362433


def ceil_div(a: int, b: int) -> int:
    assert a >= 0 and b > 0
    return (a + b - 1) // b


Delta, rem = divmod(Q, t)
assert rem == r
assert E == 32770
assert Delta * t + r == Q

# Canonical-lift quotient bound.
K_numerator = (Q - 1) * (N + 1) + Delta * M + E
K_remainder = K_numerator % Q
K_bound = K_numerator // Q
assert 0 < K_remainder < Q
assert K_bound == K
assert Delta * M + E < Q

# Message-product quotient H and the three scaled multiplication terms.
H_max = ceil_div(N * M * M + M, t)
P_max = N * M * M
C_max = 2 * N * M * E
F_max = N * E * E

terms = {
    "r_H": r * H_max,
    "Delta_r_over_Q_P": ceil_div(Delta * r * P_max, Q),
    "t_Delta_over_Q_C": ceil_div(t * Delta * C_max, Q),
    "t_over_Q_F": ceil_div(t * F_max, Q),
    "r_mk": r * (2 * N * M * K),
    "t_ek": t * (2 * N * E * K),
    "rounding_rho": ceil_div(1 + N + N * N, 2),
}
E_mult = sum(terms.values())
E_ks = L * N * (B - 1) * 2
E_total = E_mult + E_ks

decoding_lhs = t * E_total + r * M
half_Q = Q // 2
decoding_margin = half_Q - decoding_lhs

expected = {
    "r_H": 340_773_614_059,
    "Delta_r_over_Q_P": 340_773_611_600,
    "t_Delta_over_Q_C": 17_593_259_786_240,
    "t_over_Q_F": 1,
    "r_mk": 11_168_003_206_938_624,
    "t_ek": 288_287_553_709_178_880,
    "rounding_rho": 33_558_529,
}
assert terms == expected, (terms, expected)
assert E_mult == 299_473_831_756_687_933
assert E_ks == 15_032_156_160
assert E_total == 299_473_846_788_844_093
assert decoding_margin > 0

print(f"Q={Q}\nt={t}\nr={r}\nDelta={Delta}")
print(f"E={E}; K={K}; K_remainder={K_remainder}; H_max={H_max}")
print("\nTerm bounds:")
for name, value in terms.items():
    print(f"{name:24s} {value}")
print(f"E_mult                 {E_mult}")
print(f"E_ks                   {E_ks}")
print(f"E_total                {E_total}")
print(f"t*E_total + r*M        {decoding_lhs}")
print(f"floor(Q/2)             {half_Q}")
print(f"decoding_margin        {decoding_margin}")
print("PASS: all integer assertions and the sufficient decoding inequality hold.")
