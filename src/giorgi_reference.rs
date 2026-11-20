//! Reference implementation of the binomial evaluation kernel used by
//! Giorgi et al., Algorithm 6, specialized to P(X)=X^N+1.
//!
//! This is an experimental comparison kernel, not a claim of a complete
//! reproduction of their RANDOMPRIME implementation. The benchmark fixes a
//! verified prime q in the Algorithm 7 interval and samples alpha uniformly
//! with the OS CSPRNG. Prime generation is measured separately/not included.

use num_bigint::BigInt;
use num_traits::{Signed, ToPrimitive};
use crate::{audit::is_prime_u64, ciphertext_modulus, N};

/// A verified 32-bit prime in [lambda,2*lambda] for epsilon=7/2^20
/// and the Paper 1 parameters. It is a fixed benchmark parameter.
pub const GIORGI_BENCH_PRIME: u64 = 2_454_267_029;

#[inline]
fn add_mod(a: u64, b: u64, q: u64) -> u64 {
    let s = a + b;
    if s >= q { s - q } else { s }
}

#[inline]
fn sub_mod(a: u64, b: u64, q: u64) -> u64 {
    if a >= b { a - b } else { q - (b - a) }
}

#[inline]
fn mul_mod(a: u64, b: u64, q: u64) -> u64 {
    ((a as u128 * b as u128) % q as u128) as u64
}

fn bigint_mod_u64(x: &BigInt, q: u64) -> u64 {
    let modulus = BigInt::from(q);
    let r = x % &modulus;
    let r = if r.is_negative() { r + &modulus } else { r };
    r.to_u64().expect("residue fits in u64")
}

fn validate_integer_lift_statement(f: &[BigInt], g: &[BigInt], h: Option<&[BigInt]>) -> Result<(), String> {
    let q = ciphertext_modulus();
    if f.iter().chain(g.iter()).any(|x| x.is_negative() || x >= &q) {
        return Err("input coefficients must be canonical in [0,Q)".into());
    }
    if let Some(candidate) = h {
        let bound = BigInt::from(N) * (&q - BigInt::from(1u8)).pow(2);
        if candidate.iter().any(|x| x.abs() > bound) {
            return Err("candidate coefficient exceeds the canonical-product bound".into());
        }
    }
    Ok(())
}

fn eval_horner(coeffs: &[u64], alpha: u64, q: u64) -> u64 {
    coeffs.iter().rev().fold(0, |acc, c| add_mod(mul_mod(acc, alpha, q), *c, q))
}

/// Evaluate (F*G mod (X^N+1))(alpha) using the binomial recurrence
/// specialized from Giorgi et al., Theorem 3.1 / Algorithm 1.
/// Cost: O(N) field operations, with no polynomial product materialized.
pub fn evaluate_negacyclic_product(
    f: &[BigInt], g: &[BigInt], alpha: u64, q: u64,
) -> Result<u64, String> {
    if f.len() != N || g.len() != N { return Err(format!("expected N={N} coefficients")); }
    validate_integer_lift_statement(f, g, None)?;
    if q < 3 || !is_prime_u64(q) { return Err("q must be prime".into()); }
    if alpha >= q { return Err("alpha must be in [0,q)".into()); }

    let ff: Vec<u64> = f.iter().map(|x| bigint_mod_u64(x, q)).collect();
    let gg: Vec<u64> = g.iter().map(|x| bigint_mod_u64(x, q)).collect();

    let mut c = eval_horner(&ff, alpha, q);
    let mut alpha_n = 1u64;
    for _ in 0..N { alpha_n = mul_mod(alpha_n, alpha, q); }
    let p_alpha = add_mod(alpha_n, 1, q); // P(alpha)=alpha^N+1

    let mut beta = mul_mod(c, gg[0], q);
    for j in 1..N {
        c = sub_mod(mul_mod(alpha, c, q), mul_mod(p_alpha, ff[N-j], q), q);
        beta = add_mod(beta, mul_mod(c, gg[j], q), q);
    }
    Ok(beta)
}

/// One-sided modular product verification at a caller-supplied challenge.
/// Prime generation is deliberately outside this kernel.
pub fn verify_negacyclic_product_at(
    f: &[BigInt], g: &[BigInt], h: &[BigInt], alpha: u64, q: u64,
) -> Result<bool, String> {
    if h.len() != N { return Err(format!("expected N={N} candidate coefficients")); }
    validate_integer_lift_statement(f, g, Some(h))?;
    let lhs = evaluate_negacyclic_product(f, g, alpha, q)?;
    let hh: Vec<u64> = h.iter().map(|x| bigint_mod_u64(x, q)).collect();
    Ok(lhs == eval_horner(&hh, alpha, q))
}


/// Uniformly sample an integer in [low, high] with rejection sampling.
fn uniform_u64_inclusive(low: u64, high: u64) -> Result<u64, String> {
    if low > high { return Err("invalid random-prime interval".into()); }
    let width = high - low + 1;
    let threshold = 0u64.wrapping_sub(width) % width;
    loop {
        let mut bytes = [0u8; 8];
        getrandom::getrandom(&mut bytes).map_err(|e| format!("OS CSPRNG failed: {e}"))?;
        let word = u64::from_le_bytes(bytes);
        if word >= threshold { return Ok(low + word % width); }
    }
}

/// Algorithm-7-style RANDOMPRIME: uniform rejection sampling from the
/// integer interval [ceil(lambda), 2*ceil(lambda)] until a prime is found.
/// The resulting prime is independent of the committed candidate only if
/// this function is run by the verifier after commitment.
pub fn sample_giorgi_prime_os() -> Result<u64, String> {
    const LOW: u64 = 2_454_267_027;
    const HIGH: u64 = 2 * LOW;
    loop {
        let candidate = uniform_u64_inclusive(LOW, HIGH)?;
        if is_prime_u64(candidate) { return Ok(candidate); }
    }
}

/// Full two-stage verifier: random prime from the Algorithm 7 interval,
/// then a uniform random evaluation point in that field.
pub fn verify_negacyclic_product_giorgi_os(
    f: &[BigInt], g: &[BigInt], h: &[BigInt],
) -> Result<(bool, u64, u64), String> {
    let q = sample_giorgi_prime_os()?;
    let threshold = 0u64.wrapping_sub(q) % q;
    loop {
        let mut bytes = [0u8; 8];
        getrandom::getrandom(&mut bytes).map_err(|e| format!("OS CSPRNG failed: {e}"))?;
        let word = u64::from_le_bytes(bytes);
        if word >= threshold {
            let alpha = word % q;
            let accepted = verify_negacyclic_product_at(f, g, h, alpha, q)?;
            return Ok((accepted, q, alpha));
        }
    }
}

/// Uniformly sample alpha from F_q using rejection sampling and OS entropy.
pub fn verify_negacyclic_product_os(
    f: &[BigInt], g: &[BigInt], h: &[BigInt], q: u64,
) -> Result<bool, String> {
    if !is_prime_u64(q) { return Err("q must be prime".into()); }
    let threshold = 0u64.wrapping_sub(q) % q;
    loop {
        let mut bytes = [0u8; 8];
        getrandom::getrandom(&mut bytes).map_err(|e| format!("OS CSPRNG failed: {e}"))?;
        let word = u64::from_le_bytes(bytes);
        if word >= threshold {
            return verify_negacyclic_product_at(f, g, h, word % q, q);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::poly_negacyclic_mul_auxiliary_crt;

    #[test]
    fn benchmark_prime_is_in_the_required_range_and_prime() {
        let q = GIORGI_BENCH_PRIME;
        assert!(is_prime_u64(q));
        assert!(q >= 2_454_267_027);
        assert!(q <= 4_908_534_054);
    }

    #[test]
    fn binomial_evaluation_matches_exact_product_for_several_points() {
        let mut f = vec![BigInt::from(0u8); N];
        let mut g = vec![BigInt::from(0u8); N];
        f[0] = 3.into(); f[7] = 11.into(); f[N-1] = 5.into();
        g[0] = 13.into(); g[9] = 17.into(); g[N-2] = 19.into();
        let h = poly_negacyclic_mul_auxiliary_crt(&f, &g).unwrap();
        for alpha in [0, 1, 2, 17, GIORGI_BENCH_PRIME-1] {
            assert!(verify_negacyclic_product_at(&f, &g, &h, alpha, GIORGI_BENCH_PRIME).unwrap());
        }
    }

    #[test]
    fn dense_n8192_binomial_evaluation_matches_exact_product() {
        let f: Vec<BigInt> = (0..N).map(|i| BigInt::from((i as u64 * 7919 + 17) % 1_000_003)).collect();
        let g: Vec<BigInt> = (0..N).map(|i| BigInt::from((i as u64 * 104729 + 29) % 1_000_033)).collect();
        let h = poly_negacyclic_mul_auxiliary_crt(&f, &g).unwrap();
        for alpha in [0, 1, 2, 17, GIORGI_BENCH_PRIME-1] {
            assert!(verify_negacyclic_product_at(&f, &g, &h, alpha, GIORGI_BENCH_PRIME).unwrap());
        }
        let mut altered = h.clone();
        altered[0] += 1;
        assert!(!verify_negacyclic_product_at(&f, &g, &altered, 17, GIORGI_BENCH_PRIME).unwrap());
    }

    #[test]
    fn modular_evaluation_rejects_a_corrupted_candidate_at_nonroot_point() {
        let mut f = vec![BigInt::from(0u8); N];
        let mut g = vec![BigInt::from(0u8); N];
        f[0] = 3.into(); f[7] = 11.into();
        g[0] = 13.into(); g[9] = 17.into();
        let mut h = poly_negacyclic_mul_auxiliary_crt(&f, &g).unwrap();
        h[0] += 1;
        assert!(!verify_negacyclic_product_at(&f, &g, &h, 2, GIORGI_BENCH_PRIME).unwrap());
    }
}
