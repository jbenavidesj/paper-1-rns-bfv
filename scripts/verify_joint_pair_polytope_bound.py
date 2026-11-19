#!/usr/bin/env python3
"""Exact polytope-vertex bound for the BFV multiplication error.

For each coefficient, the scalar triple (m,e,w) belongs to the necessary
continuous relaxation P_h defined by |m|<=M, |e|<=E and
-h(Q-1)-Delta*m <= w <= (h+1)(Q-1)-Delta*m.

The bilinear two-input numerator is maximized over P_h x P_h. Its absolute
maximum is attained at a pair of vertices, so 8x8 exact integer evaluations
give the exact maximum of this relaxation and a safe coefficientwise bound.
"""
from decimal import Decimal, getcontext


def vertices(q: int, t: int, message_bound: int, error_bound: int, h: int):
    delta, _ = divmod(q, t)
    result = []
    for m in (-message_bound, message_bound):
        lower = -h * (q - 1) - delta * m
        upper = (h + 1) * (q - 1) - delta * m
        for e in (-error_bound, error_bound):
            result.append((m, e, lower))
            result.append((m, e, upper))
    return result


def pair_value(q: int, t: int, x, y) -> int:
    _, r = divmod(q, t)
    mx, ex, wx = x
    my, ey, wy = y
    # Q times the cross-ciphertext multiplication-noise summand.
    return (
        q * (mx * ey + my * ex)
        - r * (mx * wy + my * wx)
        + t * (ex * wy + ey * wx - ex * ey)
    )


def polytope_pair_max(q: int, t: int, message_bound: int, error_bound: int, h: int):
    vs = vertices(q, t, message_bound, error_bound, h)
    best = -1
    witness = None
    for x in vs:
        for y in vs:
            value = pair_value(q, t, x, y)
            if abs(value) > best:
                best = abs(value)
                witness = (x, y, value)
    return best, witness


def rectangular_pair_bound(q: int, t: int, message_bound: int, error_bound: int, h: int):
    delta, r = divmod(q, t)
    w_bound = (h + 1) * (q - 1) + delta * message_bound
    return (
        2 * q * message_bound * error_bound
        + 2 * r * message_bound * w_bound
        + t * (2 * error_bound * w_bound + error_bound * error_bound)
    )


def main():
    # Toy checks: exact exhaustive N=4 results from the C++ enumerator must
    # lie below this per-pair relaxation multiplied by N.
    toy_global_max = {2: 222, 3: 362, 4: 366}
    for toy_t, exact_global in toy_global_max.items():
        phi, _ = polytope_pair_max(5, toy_t, 1, 1, 2)
        if exact_global > 4 * phi:
            raise AssertionError(f"toy global maximum exceeds polytope bound for t={toy_t}")
        print(f"toy_global_bound_t{toy_t}=PASS (exact={exact_global}, bound={4 * phi})")

    q = 421249165630599354127590185589164472945208468246547404789529362433
    t = 65537
    n = 8192
    message_bound = 32768
    error_bound = 32770
    if 2 * error_bound >= q:
        raise SystemExit("Unexpected parameter condition: require 2E < Q.")

    delta, r = divmod(q, t)
    print(f"Q={q}\nt={t}\nDelta={delta}\nr={r}")
    print(f"N={n}\nM={message_bound}\nE={error_bound}")
    getcontext().prec = 12

    expected = {
        2: 5673497219654472542910362351034074131973369278941441205176266479591014858748,
        5461: 10265774263196583645022911700910599438548861916258209368695976944156575953977340,
        8192: 15398643871528328208137563405546278685704480641629226168472012234637588203241468,
    }
    for h in (2, 5461, 8192):
        phi, witness = polytope_pair_max(q, t, message_bound, error_bound, h)
        if phi != expected[h]:
            raise AssertionError(f"unexpected exact vertex maximum for h={h}")
        rectangular = rectangular_pair_bound(q, t, message_bound, error_bound, h)
        reduction = Decimal(rectangular - phi) / Decimal(rectangular) * Decimal(100)
        print(f"\nh={h}")
        print(f"polytope_pair_bound_Qg={phi}")
        print(f"rectangular_pair_bound={rectangular}")
        print(f"coefficient_bound_NQg={n * phi}")
        print(f"rectangular_coefficient_bound={n * rectangular}")
        print(f"relative_reduction_percent={reduction}")
        print(f"maximizing_vertices={witness}")


if __name__ == "__main__":
    main()
