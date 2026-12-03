#!/usr/bin/env python3
"""Compare canonical- and centered-lift quotient bounds for the same BFV phase.

This is an integer-only bound comparison. It does not change the ciphertext
scheme, sample distributions, or the existing canonical-lift implementation.
The centered case is a mathematical comparator, not an implemented code path.
"""
N = 8192
M = 32768
T = 65537
R = 2539
Q = 421249165630599354127590185589164472945208468246547404789529362433
B = 1 << 16
L = 14
E = 4 * N + 2


def ceil_div(a: int, b: int) -> int:
    assert a >= 0 and b > 0
    return (a + b - 1) // b


DELTA, remainder = divmod(Q, T)
assert remainder == R
assert Q % 2 == 1
assert T * DELTA + R == Q


def compute(label: str, lift_abs_bound: int):
    # Q*k = c0 + c1*s - Delta*m - e.
    k_num = (N + 1) * lift_abs_bound + DELTA * M + E
    K_remainder = k_num % Q
    K = k_num // Q
    assert 0 < K_remainder < Q

    H = ceil_div(N * M * M + M, T)
    P = N * M * M
    C = 2 * N * M * E
    F = N * E * E
    terms = {
        "r_H": R * H,
        "Delta_r_over_Q_P": ceil_div(DELTA * R * P, Q),
        "t_Delta_over_Q_C": ceil_div(T * DELTA * C, Q),
        "t_over_Q_F": ceil_div(T * F, Q),
        "r_mk": R * (2 * N * M * K),
        "t_ek": T * (2 * N * E * K),
        "rounding_rho": ceil_div(1 + N + N * N, 2),
    }
    E_mult = sum(terms.values())
    E_ks = L * N * (B - 1) * 2
    E_total = E_mult + E_ks
    decoding_lhs = T * E_total + R * M
    margin = Q // 2 - decoding_lhs
    assert margin > 0
    return {
        "label": label,
        "K": K,
        "K_remainder": K_remainder,
        "terms": terms,
        "E_mult": E_mult,
        "E_ks": E_ks,
        "E_total": E_total,
        "decoding_lhs": decoding_lhs,
        "margin": margin,
    }


canonical = compute("canonical", Q - 1)
centered = compute("centered", (Q - 1) // 2)

assert canonical["K"] == 8193
assert centered["K"] == 4096
assert canonical["E_total"] == 299473846788844093
assert centered["E_total"] == 149727793244924477
assert canonical["E_ks"] == centered["E_ks"] == 15032156160
assert all(
    canonical["terms"][name] == centered["terms"][name]
    for name in (
        "r_H", "Delta_r_over_Q_P", "t_Delta_over_Q_C",
        "t_over_Q_F", "rounding_rho"
    )
)
assert canonical["terms"]["r_mk"] == R * (2 * N * M * 8193)
assert centered["terms"]["r_mk"] == R * (2 * N * M * 4096)
assert canonical["terms"]["t_ek"] == T * (2 * N * E * 8193)
assert centered["terms"]["t_ek"] == T * (2 * N * E * 4096)

reduction_num = canonical["E_total"] - centered["E_total"]
reduction_den = canonical["E_total"]
print(f"Q={Q}\nT={T}\nDelta={DELTA}\nR={R}\nN={N}\nM={M}\nE={E}")
for result in (canonical, centered):
    print(f"\n[{result['label']}]")
    print(f"K={result['K']}")
    print(f"K_remainder={result['K_remainder']}")
    for name, value in result["terms"].items():
        print(f"{name}={value}")
    print(f"E_mult={result['E_mult']}")
    print(f"E_ks={result['E_ks']}")
    print(f"E_total={result['E_total']}")
    print(f"T*E_total+R*M={result['decoding_lhs']}")
    print(f"decoding_margin={result['margin']}")
print(f"absolute_E_total_reduction={reduction_num}")
print(f"relative_E_total_reduction_percent={100 * reduction_num / reduction_den:.12f}")
print("PASS: canonical and centered quotient/error budgets verified.")
