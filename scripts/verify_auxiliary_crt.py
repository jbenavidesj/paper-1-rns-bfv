#!/usr/bin/env python3
"""Independent Python check of the reconstructed nine-lane NTT/CRT parameters."""
from math import prod

N = 8192
AUX_Q = [
    9007199254429697, 9007199254364161, 9007199254331393,
    9007199253921793, 9007199252840449, 9007199252807681,
    9007199252545537, 9007199252119553, 9007199251660801,
]
AUX_PSI = [
    29627414612460, 5244260365501111, 8438668392879201,
    1952793126318764, 2925133622520800, 116635927157481,
    6808085456588941, 2660075363387324, 2715164805957455,
]
Q_LANES = [
    36028797002170369, 36028796951838721,
    18014398508400641, 18014398507892737,
]
PSI_LANES = [
    22505317672356688, 29410112198941026,
    9354911369072846, 12617745759101472,
]
Q = 421249165630599354127590185589164472945208468246547404789529362433


def is_prime_64(n):
    if n < 2:
        return False
    small = (2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37)
    for p in small:
        if n % p == 0:
            return n == p
    d, s = n - 1, 0
    while d % 2 == 0:
        d //= 2
        s += 1
    for a in (2, 325, 9375, 28178, 450775, 9780504, 1795265022):
        if a % n == 0:
            continue
        x = pow(a, d, n)
        if x in (1, n - 1):
            continue
        for _ in range(s - 1):
            x = x * x % n
            if x == n - 1:
                break
        else:
            return False
    return True


def ntt(a, root, p, inverse=False):
    n = len(a)
    if inverse:
        root = pow(root, p - 2, p)
    j = 0
    for i in range(1, n):
        bit = n >> 1
        while j & bit:
            j ^= bit
            bit >>= 1
        j ^= bit
        if i < j:
            a[i], a[j] = a[j], a[i]
    length = 2
    while length <= n:
        wlen = pow(root, n // length, p)
        for i in range(0, n, length):
            w = 1
            for k in range(length // 2):
                u = a[i + k]
                v = a[i + k + length // 2] * w % p
                a[i + k] = (u + v) % p
                a[i + k + length // 2] = (u - v) % p
                w = w * wlen % p
        length *= 2
    if inverse:
        inv_n = pow(n, p - 2, p)
        for i in range(n):
            a[i] = a[i] * inv_n % p


def negacyclic_ntt(a, p, psi, inverse=False):
    omega = psi * psi % p
    if inverse:
        ntt(a, omega, p, True)
        psi_inv = pow(psi, p - 2, p)
        power = 1
        for i in range(len(a)):
            a[i] = a[i] * power % p
            power = power * psi_inv % p
    else:
        power = 1
        for i in range(len(a)):
            a[i] = a[i] * power % p
            power = power * psi % p
        ntt(a, omega, p, False)


def product_mod_lane(a, b, p, psi):
    aa = [x % p for x in a]
    bb = [x % p for x in b]
    negacyclic_ntt(aa, p, psi)
    negacyclic_ntt(bb, p, psi)
    aa = [x * y % p for x, y in zip(aa, bb)]
    negacyclic_ntt(aa, p, psi, True)
    return aa


def crt_centered(residues, moduli):
    x, m = 0, 1
    for r, p in zip(residues, moduli):
        delta = ((r - x) % p) * pow(m % p, -1, p) % p
        x += m * delta
        m *= p
    return x - m if x > m // 2 else x


def main():
    for p, psi in zip(AUX_Q, AUX_PSI):
        assert is_prime_64(p) and p % (2 * N) == 1
        assert pow(psi, N, p) == p - 1 and pow(psi, 2 * N, p) == 1
    for p, psi in zip(Q_LANES, PSI_LANES):
        assert is_prime_64(p) and p % (2 * N) == 1
        assert pow(psi, N, p) == p - 1 and pow(psi, 2 * N, p) == 1

    modulus_product = prod(AUX_Q)
    signed_bound = 2 * N * (Q - 1) ** 2
    assert modulus_product > signed_bound
    print(f"auxiliary primes: {len(AUX_Q)}/{len(AUX_Q)} prime and root-order checks PASS")
    print(f"CRT product bits: {modulus_product.bit_length()}; signed-bound bits: {signed_bound.bit_length()}")
    print(f"CRT margin floor(P/(2*N*(Q-1)^2)): {modulus_product // signed_bound}")

    a = [(i * 7919 + 17) % 1_000_003 for i in range(N)]
    b = [(i * 104729 + 29) % 1_000_033 for i in range(N)]
    aux_res = [product_mod_lane(a, b, p, psi) for p, psi in zip(AUX_Q, AUX_PSI)]
    exact = [crt_centered([lane[i] for lane in aux_res], AUX_Q) for i in range(N)]
    coeff_bound = N * (1_000_003 - 1) * (1_000_033 - 1)
    assert all(abs(x) <= coeff_bound for x in exact)
    for p, psi in zip(Q_LANES, PSI_LANES):
        ref = product_mod_lane(a, b, p, psi)
        assert all(x % p == y for x, y in zip(exact, ref))
    print("dense N=8192 exact centered CRT vs four independent ciphertext NTT lanes: PASS")

    sa, sb = [0] * N, [0] * N
    for i, v in ((0, 3), (17, 5), (N - 1, 7)):
        sa[i] = v
    for i, v in ((0, 11), (9, 13), (N - 2, 17)):
        sb[i] = v
    lanes = [product_mod_lane(sa, sb, p, psi) for p, psi in zip(AUX_Q, AUX_PSI)]
    sparse = [crt_centered([lane[i] for lane in lanes], AUX_Q) for i in range(N)]
    oracle = [0] * N
    for i, x in enumerate(sa):
        for j, y in enumerate(sb):
            k = i + j
            oracle[k if k < N else k - N] += x * y * (1 if k < N else -1)
    assert sparse == oracle
    print("sparse N=8192 signed integer negacyclic oracle: PASS")


if __name__ == "__main__":
    main()
