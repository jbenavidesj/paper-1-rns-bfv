//! Independent single-prime audit for exact negacyclic products.
//!
//! This module verifies a candidate integer product modulo a prime that is
//! independent of the producer's auxiliary-CRT basis. It does not reconstruct
//! the integer product and does not select randomness: prime selection and
//! output commitment belong to the calling protocol.

use num_bigint::BigInt;
use num_traits::{Signed, ToPrimitive};

use crate::{
    ciphertext_modulus, mul_mod_u64, negacyclic_ntt, pow_mod_u64, AUX_Q, N,
};

/// Experimental 64-bit NTT prime and primitive 2N-th root used by the first
/// reproducible audit test. This pair is independent of AUX_Q.
pub const AUDIT_PRIME_EXPERIMENTAL: u64 = 9_500_680_768_195_510_273;
pub const AUDIT_PSI_EXPERIMENTAL: u64 = 3_096_907_417_668_613_567;

/// Deterministic Miller-Rabin primality test for the full u64 range.
///
/// The seven bases below are sufficient for all 64-bit unsigned integers.
pub fn is_prime_u64(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    const SMALL: [u64; 12] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];
    for p in SMALL {
        if n % p == 0 {
            return n == p;
        }
    }

    let mut d = n - 1;
    let s = d.trailing_zeros();
    d >>= s;
    const BASES: [u64; 7] = [2, 325, 9_375, 28_178, 450_775, 9_780_504, 1_795_265_022];

    'witness: for base in BASES {
        let a = base % n;
        if a == 0 {
            continue;
        }
        let mut x = pow_mod_u64(a, d, n);
        if x == 1 || x == n - 1 {
            continue;
        }
        for _ in 1..s {
            x = mul_mod_u64(x, x, n);
            if x == n - 1 {
                continue 'witness;
            }
        }
        return false;
    }
    true
}

/// Validate the public arithmetic parameters of an independent audit lane.
pub fn validate_audit_prime(prime: u64, psi: u64) -> Result<(), String> {
    if prime < (1u64 << 63) {
        return Err("audit prime must be at least 2^63".into());
    }
    if prime % (2 * N as u64) != 1 {
        return Err("audit prime must be congruent to 1 modulo 2N".into());
    }
    if AUX_Q.contains(&prime) {
        return Err("audit prime must be independent of the producer AUX_Q basis".into());
    }
    if !is_prime_u64(prime) {
        return Err("audit modulus is not prime".into());
    }
    if pow_mod_u64(psi, N as u64, prime) != prime - 1
        || pow_mod_u64(psi, (2 * N) as u64, prime) != 1
    {
        return Err("audit root does not have exact order 2N".into());
    }
    Ok(())
}

fn residue_u64(value: &BigInt, modulus: u64) -> u64 {
    let m = BigInt::from(modulus);
    let mut residue = value % &m;
    if residue.is_negative() {
        residue += &m;
    }
    residue.to_u64().expect("canonical u64 residue")
}

/// Check a candidate exact negacyclic product with one independent NTT lane.
///
/// Inputs must be canonical representatives in [0,Q), and candidate
/// coefficients must satisfy |c_k| <= N(Q-1)^2. Under those bounds, the
/// modular comparison has the soundness bound described in the paper draft
/// when the prime is sampled uniformly from a fixed, public, finite pool
/// *after* the candidate output has been fixed.
pub fn audit_negacyclic_product_mod_prime(
    a: &[BigInt],
    b: &[BigInt],
    candidate: &[BigInt],
    prime: u64,
    psi: u64,
) -> Result<bool, String> {
    if a.len() != N || b.len() != N || candidate.len() != N {
        return Err(format!("audit requires all polynomial vectors to have N={N} coefficients"));
    }
    let q = ciphertext_modulus();
    if a.iter().chain(b.iter()).any(|x| x.is_negative() || x >= &q) {
        return Err("audit inputs must be canonical coefficients in [0,Q)".into());
    }

    let q_minus_one = &q - BigInt::from(1u8);
    let coefficient_bound = BigInt::from(N) * &q_minus_one * &q_minus_one;
    if candidate.iter().any(|x| x.abs() > coefficient_bound) {
        return Err("candidate coefficient exceeds the canonical-input product bound".into());
    }

    validate_audit_prime(prime, psi)?;

    let mut a_residues: Vec<u64> = a.iter().map(|x| residue_u64(x, prime)).collect();
    let mut b_residues: Vec<u64> = b.iter().map(|x| residue_u64(x, prime)).collect();

    negacyclic_ntt(&mut a_residues, prime, psi, false)?;
    negacyclic_ntt(&mut b_residues, prime, psi, false)?;
    for i in 0..N {
        a_residues[i] = mul_mod_u64(a_residues[i], b_residues[i], prime);
    }
    negacyclic_ntt(&mut a_residues, prime, psi, true)?;

    for i in 0..N {
        if residue_u64(&candidate[i], prime) != a_residues[i] {
            return Ok(false);
        }
    }
    Ok(true)
}
