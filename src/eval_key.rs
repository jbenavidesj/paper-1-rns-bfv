//! Cryptographically secure sampling and evaluation-key generation.
//!
//! The secret polynomial is supplied by the caller. Uniform coefficients are
//! sampled by rejection sampling from a caller-provided cryptographic RNG; the
//! convenience entry point uses the operating-system CSPRNG. Error coefficients
//! use the centered binomial distribution CBD_eta with eta=2.
//! This module does not implement secret-key generation or claim a security
//! level for the reconstructed BFV harness.

use num_bigint::{BigInt, Sign};
use num_traits::{Signed, ToPrimitive, Zero};
use rand::rngs::OsRng;
use rand::{CryptoRng, RngCore};

use crate::{
    bfv_relinearize_auxiliary, ciphertext_modulus, mod_q,
    poly_negacyclic_mul_auxiliary_crt, GADGET_BASE, GADGET_LEVELS, N,
};

/// Maximum absolute coefficient in CBD_eta=2.
pub const CBD_ETA: usize = 2;
pub const CBD_ETA2_BOUND: i64 = 2;

/// Fill bytes without panicking if the caller's entropy source reports an error.
fn fill_random_bytes<R: RngCore>(rng: &mut R, bytes: &mut [u8]) -> Result<(), String> {
    rng.try_fill_bytes(bytes)
        .map_err(|error| format!("cryptographic RNG failed: {error}"))
}

/// Sample one coefficient uniformly from [0,q), using rejection sampling.
/// The caller must provide a cryptographically secure RNG.
pub fn sample_uniform_coefficient<R: RngCore + CryptoRng>(
    q: &BigInt,
    rng: &mut R,
) -> Result<BigInt, String> {
    if q <= &BigInt::zero() {
        return Err("modulus q must be positive".into());
    }
    let bits = (q - BigInt::from(1u8)).bits().max(1);
    let byte_len = ((bits + 7) / 8) as usize;
    let excess_bits = (8 - (bits % 8)) % 8;
    let mask = 0xffu8 >> excess_bits;
    loop {
        let mut bytes = vec![0u8; byte_len];
        fill_random_bytes(rng, &mut bytes)?;
        if let Some(last) = bytes.last_mut() {
            *last &= mask;
        }
        let candidate = BigInt::from_bytes_le(Sign::Plus, &bytes);
        if &candidate < q {
            return Ok(candidate);
        }
    }
}

/// Sample a polynomial with independent uniform coefficients in [0,q).
pub fn sample_uniform_poly<R: RngCore + CryptoRng>(
    n: usize,
    q: &BigInt,
    rng: &mut R,
) -> Result<Vec<BigInt>, String> {
    if n == 0 {
        return Err("polynomial length must be nonzero".into());
    }
    (0..n)
        .map(|_| sample_uniform_coefficient(q, rng))
        .collect()
}

/// Sample n independent coefficients from CBD_eta=2:
/// (b_0+b_1)-(b_2+b_3), with each b_i an independent uniform bit.
pub fn sample_cbd_eta2<R: RngCore + CryptoRng>(
    n: usize,
    rng: &mut R,
) -> Result<Vec<BigInt>, String> {
    if n == 0 {
        return Err("polynomial length must be nonzero".into());
    }
    let mut out = Vec::with_capacity(n);
    while out.len() < n {
        // Each coefficient consumes four independent bits; one u32 yields
        // up to eight coefficients without discarding the remaining bits.
        let mut word_bytes = [0u8; 4];
        fill_random_bytes(rng, &mut word_bytes)?;
        let word = u32::from_le_bytes(word_bytes);
        for shift in (0..32).step_by(4) {
            let nibble = ((word >> shift) & 0x0f) as u8;
            let positive = (nibble & 1) + ((nibble >> 1) & 1);
            let negative = ((nibble >> 2) & 1) + ((nibble >> 3) & 1);
            out.push(BigInt::from(positive as i64 - negative as i64));
            if out.len() == n {
                break;
            }
        }
    }
    Ok(out)
}

/// Generate the 14 evaluation-key pairs (b_j,a_j), with
/// b_j = B^j*s^2 - a_j*s + e_j (mod Q).
///
/// The secret polynomial is caller supplied and must be ternary (coefficients
/// in {-1, 0, 1}); this precondition is required by the documented
/// key-switching error bound. The RNG must be a CSPRNG.
/// The returned pair ordering matches bfv_relinearize_auxiliary.
pub fn generate_evaluation_key<R: RngCore + CryptoRng>(
    secret: &[BigInt],
    q: &BigInt,
    rng: &mut R,
) -> Result<Vec<(Vec<BigInt>, Vec<BigInt>)>, String> {
    if q != &ciphertext_modulus() {
        return Err("evaluation-key generation requires the configured ciphertext modulus".into());
    }
    if secret.len() != N {
        return Err(format!("secret polynomial must have exactly N={N} coefficients"));
    }
    if secret.iter().any(|x| x.abs() > BigInt::from(1u8)) {
        return Err("secret polynomial coefficients must be ternary (-1, 0, or 1)".into());
    }

    // The auxiliary multiplier accepts canonical representatives. Normalize
    // caller-supplied signed secret coefficients before entering the NTT/CRT path.
    let secret_canonical: Vec<BigInt> = secret.iter().map(|x| mod_q(x.clone(), q)).collect();
    let secret_square = poly_negacyclic_mul_auxiliary_crt(&secret_canonical, &secret_canonical)?
        .into_iter().map(|x| mod_q(x, q)).collect::<Vec<_>>();
    let mut eval_key = Vec::with_capacity(GADGET_LEVELS);
    let mut gadget_power = BigInt::from(1u8);
    let base = BigInt::from(GADGET_BASE);

    for _level in 0..GADGET_LEVELS {
        let a = sample_uniform_poly(N, q, rng)?;
        let error = sample_cbd_eta2(N, rng)?;
        let a_times_secret = poly_negacyclic_mul_auxiliary_crt(&a, &secret_canonical)?
            .into_iter().map(|x| mod_q(x, q)).collect::<Vec<_>>();

        let gadget_s2: Vec<BigInt> = secret_square
            .iter()
            .map(|x| mod_q(x * &gadget_power, q))
            .collect();
        let b_without_error = gadget_s2
            .iter()
            .zip(a_times_secret.iter())
            .map(|(x, y)| mod_q(x - y, q))
            .collect::<Vec<_>>();
        let b = b_without_error
            .iter()
            .zip(error.iter())
            .map(|(x, e)| mod_q(x + e, q))
            .collect::<Vec<_>>();

        eval_key.push((b, a));
        gadget_power *= &base;
    }
    Ok(eval_key)
}

/// Convenience entry point backed by the operating-system CSPRNG (`OsRng`).
pub fn generate_evaluation_key_os(
    secret: &[BigInt],
    q: &BigInt,
) -> Result<Vec<(Vec<BigInt>, Vec<BigInt>)>, String> {
    generate_evaluation_key(secret, q, &mut OsRng)
}

/// Recover the centered error polynomial from one evaluation-key pair.
/// Intended for audits with knowledge of the secret; not used by key switching.
pub fn recover_evaluation_key_error(
    b: &[BigInt],
    a: &[BigInt],
    secret: &[BigInt],
    level: usize,
    q: &BigInt,
) -> Result<Vec<BigInt>, String> {
    if q != &ciphertext_modulus() {
        return Err("error recovery requires the configured ciphertext modulus".into());
    }
    if level >= GADGET_LEVELS {
        return Err("evaluation-key level is out of range".into());
    }
    if b.len() != N || a.len() != N || secret.len() != N {
        return Err(format!("all polynomials must have exactly N={N} coefficients"));
    }
    if secret.iter().any(|x| x.abs() > BigInt::from(1u8)) {
        return Err("secret polynomial coefficients must be ternary (-1, 0, or 1)".into());
    }
    if b.iter().any(|x| x.is_negative() || x >= q) {
        return Err("evaluation-key b coefficients must be canonical in [0,Q)".into());
    }
    if a.iter().any(|x| x.is_negative() || x >= q) {
        return Err("evaluation-key a coefficients must be canonical in [0,Q)".into());
    }
    let secret_canonical: Vec<BigInt> = secret.iter().map(|x| mod_q(x.clone(), q)).collect();
    let as_product = poly_negacyclic_mul_auxiliary_crt(a, &secret_canonical)?
        .into_iter().map(|x| mod_q(x, q)).collect::<Vec<_>>();
    let secret_square = poly_negacyclic_mul_auxiliary_crt(&secret_canonical, &secret_canonical)?
        .into_iter().map(|x| mod_q(x, q)).collect::<Vec<_>>();
    let gadget_power = BigInt::from(GADGET_BASE).pow(level as u32);
    let mut error = Vec::with_capacity(N);
    for i in 0..N {
        let residue = mod_q(&b[i] + &as_product[i] - &gadget_power * &secret_square[i], q);
        let centered = if residue > q / 2 { residue - q } else { residue };
        error.push(centered);
    }
    Ok(error)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    #[test]
    fn cbd_eta2_has_expected_support_and_empirical_frequencies() {
        let mut rng = StdRng::seed_from_u64(0xCBD2_2026);
        let samples = sample_cbd_eta2(100_000, &mut rng).unwrap();
        assert!(samples.iter().all(|x| x >= &BigInt::from(-2) && x <= &BigInt::from(2)));

        // CBD_eta=2 has probabilities [1, 4, 6, 4, 1] / 16
        // for outcomes [-2, -1, 0, 1, 2], respectively.
        let probabilities = [1.0 / 16.0, 4.0 / 16.0, 6.0 / 16.0, 4.0 / 16.0, 1.0 / 16.0];
        let mut counts = [0usize; 5];
        for sample in &samples {
            let index = (sample + BigInt::from(2)).to_usize().unwrap();
            counts[index] += 1;
        }
        for (count, probability) in counts.iter().zip(probabilities) {
            let expected = samples.len() as f64 * probability;
            let standard_deviation = (samples.len() as f64 * probability * (1.0 - probability)).sqrt();
            assert!(
                (*count as f64 - expected).abs() <= 6.0 * standard_deviation,
                "observed {count} samples; expected approximately {expected:.0}"
            );
        }
    }

    struct WordSequenceRng {
        words: Vec<u32>,
        position: usize,
    }

    impl RngCore for WordSequenceRng {
        fn next_u32(&mut self) -> u32 {
            let word = self.words[self.position];
            self.position += 1;
            word
        }
        fn next_u64(&mut self) -> u64 {
            self.next_u32() as u64 | ((self.next_u32() as u64) << 32)
        }
        fn fill_bytes(&mut self, dest: &mut [u8]) {
            for chunk in dest.chunks_mut(4) {
                let bytes = self.next_u32().to_le_bytes();
                chunk.copy_from_slice(&bytes[..chunk.len()]);
            }
        }
        fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), rand::Error> {
            self.fill_bytes(dest);
            Ok(())
        }
    }

    impl CryptoRng for WordSequenceRng {}

    #[test]
    fn cbd_eta2_maps_every_four_bit_pattern_exactly() {
        // The eight nibbles of these two words enumerate all values 0..=15.
        let mut rng = WordSequenceRng {
            words: vec![0x7654_3210, 0xFEDC_BA98],
            position: 0,
        };
        let samples = sample_cbd_eta2(16, &mut rng).unwrap();
        let expected = [0, 1, 1, 2, -1, 0, 0, 1, -1, 0, 0, 1, -2, -1, -1, 0];
        let actual: Vec<i64> = samples.iter().map(|x| x.to_i64().unwrap()).collect();
        assert_eq!(actual, expected);
        assert_eq!(rng.position, 2);
    }

    struct ByteSequenceRng {
        bytes: Vec<u8>,
        position: usize,
    }

    impl RngCore for ByteSequenceRng {
        fn next_u32(&mut self) -> u32 { 0 }
        fn next_u64(&mut self) -> u64 { 0 }
        fn fill_bytes(&mut self, dest: &mut [u8]) {
            for byte in dest {
                *byte = self.bytes[self.position];
                self.position += 1;
            }
        }
        fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), rand::Error> {
            self.fill_bytes(dest);
            Ok(())
        }
    }

    impl CryptoRng for ByteSequenceRng {}

    #[test]
    fn uniform_sampler_rejects_out_of_range_candidate_before_accepting() {
        // For q=3, two random bits are used: 0b11 must be rejected,
        // while the following 0b10 is accepted.
        let mut rng = ByteSequenceRng { bytes: vec![3, 2], position: 0 };
        let sample = sample_uniform_coefficient(&BigInt::from(3), &mut rng).unwrap();
        assert_eq!(sample, BigInt::from(2));
        assert_eq!(rng.position, 2);
    }

    #[test]
    fn uniform_sampler_returns_only_canonical_coefficients() {
        let mut rng = StdRng::seed_from_u64(0x51A7_2026);
        let q = ciphertext_modulus();
        let samples = sample_uniform_poly(4096, &q, &mut rng).unwrap();
        assert!(samples.iter().all(|x| !x.is_negative() && x < &q));
    }


    #[test]
    fn generated_keys_relinearize_a_full_n8192_ciphertext() {
        let mut rng = StdRng::seed_from_u64(0xA11C_E2026);
        let q = ciphertext_modulus();
        let mut secret = vec![BigInt::zero(); N];
        secret[0] = BigInt::from(1);
        secret[3] = BigInt::from(-1);

        let eval_key = generate_evaluation_key(&secret, &q, &mut rng).unwrap();
        let c0 = vec![BigInt::zero(); N];
        let c1 = vec![BigInt::zero(); N];
        let c2: Vec<BigInt> = (0..N)
            .map(|i| BigInt::from((i as u64 * 7919 + 1237) % 1_000_003))
            .collect();

        let (r0, r1) =
            bfv_relinearize_auxiliary(&c0, &c1, &c2, &eval_key, &q).unwrap();

        // Independently form the expected unrelinearized phase c2*s^2.
        // The difference is the accumulated key-switching error.
        let secret_canonical: Vec<BigInt> =
            secret.iter().map(|x| mod_q(x.clone(), &q)).collect();
        let secret_square =
            poly_negacyclic_mul_auxiliary_crt(&secret_canonical, &secret_canonical)
                .unwrap()
                .into_iter()
                .map(|x| mod_q(x, &q))
                .collect::<Vec<_>>();
        let expected_phase =
            poly_negacyclic_mul_auxiliary_crt(&c2, &secret_square)
                .unwrap()
                .into_iter()
                .map(|x| mod_q(x, &q))
                .collect::<Vec<_>>();
        let r1s = poly_negacyclic_mul_auxiliary_crt(
            &r1,
            &secret_canonical,
        )
        .unwrap();
        let phase = (0..N)
            .map(|i| mod_q(&r0[i] + &r1s[i], &q))
            .collect::<Vec<_>>();

        let bound = BigInt::from(CBD_ETA2_BOUND)
            * BigInt::from(GADGET_LEVELS)
            * BigInt::from(N)
            * BigInt::from(GADGET_BASE - 1);
        for i in 0..N {
            let difference = mod_q(&phase[i] - &expected_phase[i], &q);
            let centered = if difference > &q / 2 {
                difference - &q
            } else {
                difference
            };
            assert!(centered.abs() <= bound);
        }
    }

    #[test]
    fn dense_ternary_secret_generates_keys_with_bounded_recovered_errors() {
        let mut rng = StdRng::seed_from_u64(0xD3E5_E2026);
        let q = ciphertext_modulus();
        let secret: Vec<BigInt> = (0..N)
            .map(|i| BigInt::from(if i % 2 == 0 { 1 } else { -1 }))
            .collect();

        let eval_key = generate_evaluation_key(&secret, &q, &mut rng).unwrap();
        assert_eq!(eval_key.len(), GADGET_LEVELS);
        for (level, (b, a)) in eval_key.iter().enumerate() {
            let error = recover_evaluation_key_error(b, a, &secret, level, &q).unwrap();
            assert!(error.iter().all(|x| {
                x >= &BigInt::from(-CBD_ETA2_BOUND)
                    && x <= &BigInt::from(CBD_ETA2_BOUND)
            }));
        }
    }

    #[test]
    fn evaluation_key_apis_reject_non_ternary_secret_coefficients() {
        let mut rng = StdRng::seed_from_u64(0x7E2A_2026);
        let q = ciphertext_modulus();
        let mut secret = vec![BigInt::zero(); N];
        secret[0] = BigInt::from(2);
        assert!(generate_evaluation_key(&secret, &q, &mut rng).is_err());

        let valid = vec![BigInt::zero(); N];
        let mut non_ternary = valid.clone();
        non_ternary[0] = BigInt::from(-2);
        let key_poly = vec![BigInt::zero(); N];
        assert!(recover_evaluation_key_error(
            &key_poly, &key_poly, &non_ternary, 0, &q
        ).is_err());
    }

    #[test]
    fn error_recovery_rejects_wrong_modulus_and_noncanonical_key_coefficients() {
        let q = ciphertext_modulus();
        let secret = vec![BigInt::zero(); N];
        let valid = vec![BigInt::zero(); N];
        let wrong_q = &q + BigInt::from(2u8);
        assert!(recover_evaluation_key_error(&valid, &valid, &secret, 0, &wrong_q).is_err());

        let mut bad_a = valid.clone();
        bad_a[0] = q.clone();
        assert!(recover_evaluation_key_error(&valid, &bad_a, &secret, 0, &q).is_err());

        let mut bad_b = valid.clone();
        bad_b[0] = BigInt::from(-1);
        assert!(recover_evaluation_key_error(&bad_b, &valid, &secret, 0, &q).is_err());
    }

    #[test]
    fn generated_evaluation_keys_satisfy_relation_and_cbd_bound() {
        let mut rng = StdRng::seed_from_u64(0xE7A1_2026);
        let q = ciphertext_modulus();
        let mut secret = vec![BigInt::zero(); N];
        secret[0] = BigInt::from(1);
        secret[3] = BigInt::from(-1);
        let eval_key = generate_evaluation_key(&secret, &q, &mut rng).unwrap();
        assert_eq!(eval_key.len(), GADGET_LEVELS);

        let mut any_nonzero_error = false;
        for (level, (b, a)) in eval_key.iter().enumerate() {
            let error = recover_evaluation_key_error(b, a, &secret, level, &q).unwrap();
            assert!(error.iter().all(|x| x >= &BigInt::from(-CBD_ETA2_BOUND)
                && x <= &BigInt::from(CBD_ETA2_BOUND)));
            any_nonzero_error |= error.iter().any(|x| !x.is_zero());
        }
        assert!(any_nonzero_error);
    }

    #[test]
    fn dense_ternary_secret_relinearizes_full_n8192_ciphertext_with_bounded_phase_error() {
        let mut rng = StdRng::seed_from_u64(0xD3E5_F2026);
        let q = ciphertext_modulus();
        let secret: Vec<BigInt> = (0..N)
            .map(|i| BigInt::from(if i % 2 == 0 { 1 } else { -1 }))
            .collect();
        let eval_key = generate_evaluation_key(&secret, &q, &mut rng).unwrap();

        let c0 = vec![BigInt::zero(); N];
        let c1 = vec![BigInt::zero(); N];
        let c2: Vec<BigInt> = (0..N)
            .map(|i| BigInt::from((i as u64 * 104729 + 65521) % 1_000_003))
            .collect();

        let (r0, r1) =
            bfv_relinearize_auxiliary(&c0, &c1, &c2, &eval_key, &q).unwrap();

        // Independently compute the original phase c2*s^2.
        let secret_canonical: Vec<BigInt> =
            secret.iter().map(|x| mod_q(x.clone(), &q)).collect();
        let secret_square =
            poly_negacyclic_mul_auxiliary_crt(&secret_canonical, &secret_canonical)
                .unwrap()
                .into_iter()
                .map(|x| mod_q(x, &q))
                .collect::<Vec<_>>();
        let expected_phase =
            poly_negacyclic_mul_auxiliary_crt(&c2, &secret_square)
                .unwrap()
                .into_iter()
                .map(|x| mod_q(x, &q))
                .collect::<Vec<_>>();
        let r1s =
            poly_negacyclic_mul_auxiliary_crt(&r1, &secret_canonical).unwrap();
        let phase = (0..N)
            .map(|i| mod_q(&r0[i] + &r1s[i], &q))
            .collect::<Vec<_>>();

        // The key-switching error is sum_j digit_j(c2) * e_j.
        let bound = BigInt::from(CBD_ETA2_BOUND)
            * BigInt::from(GADGET_LEVELS)
            * BigInt::from(N)
            * BigInt::from(GADGET_BASE - 1);
        for i in 0..N {
            let difference = mod_q(&phase[i] - &expected_phase[i], &q);
            let centered = if difference > &q / 2 {
                difference - &q
            } else {
                difference
            };
            assert!(centered.abs() <= bound);
        }
    }

    #[test]
    fn generated_keys_relinearize_q_minus_one_coefficients_across_all_14_levels() {
        let mut rng = StdRng::seed_from_u64(0x14_1E_VE1);
        let q = ciphertext_modulus();
        let mut secret = vec![BigInt::zero(); N];
        secret[0] = BigInt::from(1);
        secret[3] = BigInt::from(-1);
        let eval_key = generate_evaluation_key(&secret, &q, &mut rng).unwrap();
        assert_eq!(eval_key.len(), GADGET_LEVELS);

        // Q-1 has a nonzero base-2^16 digit at every configured level.
        // Repeating it across all coefficients forces the complete 14-level
        // decomposition path, unlike tests whose c2 coefficients are < 2^20.
        let q_minus_one = &q - BigInt::from(1u8);
        let c2 = vec![q_minus_one.clone(); N];
        let mut residual = q_minus_one;
        let mut active_levels = 0usize;
        let base = BigInt::from(GADGET_BASE);
        for _ in 0..GADGET_LEVELS {
            let digit = &residual % &base;
            assert!(!digit.is_zero(), "expected every gadget digit to be active");
            active_levels += 1;
            residual = (&residual - digit) / &base;
        }
        assert_eq!(active_levels, GADGET_LEVELS);
        assert!(residual.is_zero(), "14 gadget digits must cover Q-1");

        let c0 = vec![BigInt::zero(); N];
        let c1 = vec![BigInt::zero(); N];
        let (r0, r1) =
            bfv_relinearize_auxiliary(&c0, &c1, &c2, &eval_key, &q).unwrap();

        // Independently compute c2*s^2 and the relinearized phase.
        let secret_canonical: Vec<BigInt> =
            secret.iter().map(|x| mod_q(x.clone(), &q)).collect();
        let secret_square =
            poly_negacyclic_mul_auxiliary_crt(&secret_canonical, &secret_canonical)
                .unwrap()
                .into_iter()
                .map(|x| mod_q(x, &q))
                .collect::<Vec<_>>();
        let expected_phase =
            poly_negacyclic_mul_auxiliary_crt(&c2, &secret_square)
                .unwrap()
                .into_iter()
                .map(|x| mod_q(x, &q))
                .collect::<Vec<_>>();
        let r1s =
            poly_negacyclic_mul_auxiliary_crt(&r1, &secret_canonical).unwrap();
        let phase = (0..N)
            .map(|i| mod_q(&r0[i] + &r1s[i], &q))
            .collect::<Vec<_>>();

        // The centered phase difference is the accumulated key-switching
        // error, bounded by 2*L*N*(B-1) for ternary s and CBD_eta2 errors.
        let bound = BigInt::from(CBD_ETA2_BOUND)
            * BigInt::from(GADGET_LEVELS)
            * BigInt::from(N)
            * BigInt::from(GADGET_BASE - 1);
        for i in 0..N {
            let difference = mod_q(&phase[i] - &expected_phase[i], &q);
            let centered = if difference > &q / 2 {
                difference - &q
            } else {
                difference
            };
            assert!(
                centered.abs() <= bound,
                "centered key-switching error exceeded the bound at coefficient {i}"
            );
        }
    }

}
