#!/usr/bin/env python3
"""Verify the canonical-vs-centered BFV lift counterexample with integers only."""

Q = 17
T = 5
DELTA = Q // T
HALF_Q = Q // 2


def round_scale(x: int) -> int:
    # floor(T*x/Q + 1/2); Q is odd in this test.
    return (T * x + HALF_Q) // Q


def decrypt_phase(phase: int) -> int:
    return round_scale(phase) % T


# Both ciphertexts are (16, 0), and the secret is s=0.
c0 = d0 = 16
c1 = d1 = 0
secret = 0

input_phase = c0 + c1 * secret
assert decrypt_phase(input_phase) == 0
assert input_phase == DELTA * 0 + (-1) + Q * 1

# Canonical representatives: 16 and 16.
u0_canonical = c0 * d0
v0_canonical = round_scale(u0_canonical) % Q
out_canonical = decrypt_phase(v0_canonical)

# Centered representatives: -1 and -1.
c0_centered = c0 - Q
d0_centered = d0 - Q
u0_centered = c0_centered * d0_centered
v0_centered = round_scale(u0_centered) % Q
out_centered = decrypt_phase(v0_centered)

assert out_canonical == 2
assert out_centered == 0
assert out_centered == (0 * 0) % T

print(f"Q={Q}, t={T}, Delta={DELTA}, secret={secret}")
print(f"input_plaintexts={(decrypt_phase(input_phase), decrypt_phase(input_phase))}")
print(f"canonical: U0={u0_canonical}, scaled={v0_canonical}, decrypted={out_canonical}")
print(f"centered:  U0={u0_centered}, scaled={v0_centered}, decrypted={out_centered}")
print("PASS: same input residue classes, different tensor-scale outputs.")
