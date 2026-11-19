#!/usr/bin/env python3
"""Exact local-pair certificate for the BFV multiplication-error term.

The optimization is over the necessary scalar domain induced by secret support h:
  |m| <= M, |e| <= E, w = e + Qk,
  -h(Q-1)-Delta*m <= w <= (h+1)(Q-1)-Delta*m.

It yields a safe coefficientwise bound after relaxing different polynomial
coefficients to independent scalar copies. It is not a bound for the full BFV
error and does not enforce global negacyclic consistency.
"""
from decimal import Decimal, getcontext


def ceil_div(a: int, b: int) -> int:
    return -((-a) // b)


def transition_candidates(lower: int, upper: int, q: int, error_bound: int) -> set[int]:
    """Endpoints of integer intervals on which k_min and k_max are constant."""
    candidates = {-error_bound, error_bound}

    # k_min(e)=ceil((lower-e)/q) changes at e=lower+q*k.
    k_lo = (-error_bound - lower) // q
    k_hi = (error_bound - lower) // q
    for k in range(k_lo - 1, k_hi + 2):
        transition = lower + q * k
        for value in (transition - 1, transition):
            if -error_bound <= value <= error_bound:
                candidates.add(value)

    # k_max(e)=floor((upper-e)/q) changes at e=upper-q*k+1.
    k_lo = (upper - error_bound) // q
    k_hi = (upper + error_bound) // q
    for k in range(k_lo - 1, k_hi + 2):
        transition = upper - q * k + 1
        for value in (transition - 1, transition):
            if -error_bound <= value <= error_bound:
                candidates.add(value)

    return candidates


def local_pair_max(q: int, t: int, message_bound: int, error_bound: int, h: int):
    """Exact max |Q*g| over independent x=(m_x,e_x), y=(m_y,e_y,w_y)."""
    delta, remainder = divmod(q, t)
    lower_base = -h * (q - 1)
    upper_base = (h + 1) * (q - 1)
    best = -1
    witness = None
    evaluations = 0

    # For fixed y, the objective is linear in m_x,e_x; its absolute maximum
    # over their box occurs at one of the four corners.
    for m_x in (-message_bound, message_bound):
        for e_x in (-error_bound, error_bound):
            for m_y in range(-message_bound, message_bound + 1):
                lower = lower_base - delta * m_y
                upper = upper_base - delta * m_y
                for e_y in transition_candidates(lower, upper, q, error_bound):
                    k_min = ceil_div(lower - e_y, q)
                    k_max = (upper - e_y) // q
                    if k_min > k_max:
                        continue

                    # For fixed e_y the objective is affine in k; the maximum
                    # absolute value on an integer interval occurs at an endpoint.
                    for k_y in {k_min, k_max}:
                        w_y = e_y + q * k_y
                        value = (
                            2 * q * m_x * e_y
                            - 2 * remainder * m_x * w_y
                            + t * (2 * e_x * w_y - e_x * e_y)
                        )
                        evaluations += 1
                        if abs(value) > best:
                            best = abs(value)
                            witness = (m_x, e_x, m_y, e_y, k_y, w_y, value)

    return best, witness, evaluations


def brute_pair_max(q: int, t: int, message_bound: int, error_bound: int, h: int):
    """Independent exhaustive scalar check, used only for tiny toy parameters."""
    delta, remainder = divmod(q, t)
    lower_base = -h * (q - 1)
    upper_base = (h + 1) * (q - 1)
    best = -1
    for m_x in (-message_bound, message_bound):
        for e_x in (-error_bound, error_bound):
            for m_y in range(-message_bound, message_bound + 1):
                lower = lower_base - delta * m_y
                upper = upper_base - delta * m_y
                for e_y in range(-error_bound, error_bound + 1):
                    k_min = ceil_div(lower - e_y, q)
                    k_max = (upper - e_y) // q
                    for k_y in range(k_min, k_max + 1):
                        w_y = e_y + q * k_y
                        value = (
                            2 * q * m_x * e_y
                            - 2 * remainder * m_x * w_y
                            + t * (2 * e_x * w_y - e_x * e_y)
                        )
                        best = max(best, abs(value))
    return best


def rectangular_pair_bound(q: int, t: int, message_bound: int, error_bound: int, h: int) -> int:
    delta, remainder = divmod(q, t)
    w_bound = (h + 1) * (q - 1) + delta * message_bound
    return (
        2 * q * message_bound * error_bound
        + 2 * remainder * message_bound * w_bound
        + t * (2 * error_bound * w_bound + error_bound * error_bound)
    )


def main():
    # Validate the breakpoint optimizer against a separate exhaustive scalar
    # enumerator on three tiny instances before using it on production integers.
    for toy_t in (2, 3, 4):
        optimized, _, _ = local_pair_max(5, toy_t, 1, 1, 2)
        brute = brute_pair_max(5, toy_t, 1, 1, 2)
        if optimized != brute:
            raise AssertionError(f"toy cross-check failed for t={toy_t}: {optimized} != {brute}")
        print(f"toy_scalar_crosscheck_t{toy_t}=PASS (max={optimized})")

    q = 421249165630599354127590185589164472945208468246547404789529362433
    t = 65537
    n = 8192
    message_bound = 32768
    error_bound = 32770
    delta, remainder = divmod(q, t)
    if 2 * error_bound >= q:
        raise SystemExit("This implementation assumes 2E < Q.")

    print(f"Q={q}\nt={t}\nDelta={delta}\nr={remainder}")
    print(f"N={n}\nM={message_bound}\nE={error_bound}")
    getcontext().prec = 12

    for h in (2, 5461, 8192):
        pair, witness, evaluations = local_pair_max(q, t, message_bound, error_bound, h)
        rectangular = rectangular_pair_bound(q, t, message_bound, error_bound, h)
        reduction = Decimal(rectangular - pair) / Decimal(rectangular) * Decimal(100)
        print(f"\nh={h}")
        print(f"candidate_evaluations={evaluations}")
        print(f"local_pair_bound_Qg={pair}")
        print(f"rectangular_pair_bound={rectangular}")
        print(f"coefficient_bound_NQg={n * pair}")
        print(f"rectangular_coefficient_bound={n * rectangular}")
        print(f"relative_reduction_percent={reduction}")
        print(f"witness={witness}")


if __name__ == "__main__":
    main()
