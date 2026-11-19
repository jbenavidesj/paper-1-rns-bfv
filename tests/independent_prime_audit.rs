use lattice_fhe_ppml::audit::{
    audit_negacyclic_product_mod_prime, validate_audit_prime,
    AUDIT_PRIME_EXPERIMENTAL, AUDIT_PSI_EXPERIMENTAL,
};
use lattice_fhe_ppml::{
    ciphertext_modulus, poly_negacyclic_mul_auxiliary_crt, N,
};
use num_bigint::BigInt;
use num_traits::Zero;

fn sparse_inputs() -> (Vec<BigInt>, Vec<BigInt>) {
    let mut a = vec![BigInt::zero(); N];
    let mut b = vec![BigInt::zero(); N];
    a[0] = 3.into();
    a[17] = 5.into();
    a[N - 1] = 7.into();
    b[0] = 11.into();
    b[9] = 13.into();
    b[N - 2] = 17.into();
    (a, b)
}

#[test]
fn deterministic_pool_generation_is_reproducible_and_validated() {
    use lattice_fhe_ppml::audit::{
        generate_audit_prime_pool, validate_audit_prime_pool, AuditPrime,
    };

    let start = AUDIT_PRIME_EXPERIMENTAL;
    let first = generate_audit_prime_pool(start, 3, 512).unwrap();
    let second = generate_audit_prime_pool(start, 3, 512).unwrap();

    assert_eq!(first, second);
    assert_eq!(first.len(), 3);
    assert_eq!(first[0].modulus, AUDIT_PRIME_EXPERIMENTAL);
    assert!(first.windows(2).all(|pair| pair[0].modulus < pair[1].modulus));
    validate_audit_prime_pool(&first).unwrap();

    let duplicate = vec![
        first[0],
        AuditPrime { modulus: first[0].modulus, psi: first[0].psi },
    ];
    assert!(validate_audit_prime_pool(&duplicate).is_err());
}

#[test]
fn deterministic_pool_generation_enforces_search_limits_and_start() {
    use lattice_fhe_ppml::audit::generate_audit_prime_pool;

    assert!(generate_audit_prime_pool(AUDIT_PRIME_EXPERIMENTAL, 0, 10).is_err());
    assert!(generate_audit_prime_pool(AUDIT_PRIME_EXPERIMENTAL, 2, 1).is_err());
    assert!(generate_audit_prime_pool(2, 1, 10).is_err());
    assert!(generate_audit_prime_pool(AUDIT_PRIME_EXPERIMENTAL, 2, 1).is_err());
}

#[test]
fn challenge_index_sampling_uses_unbiased_rejection_and_handles_edges() {
    use lattice_fhe_ppml::audit::sample_audit_prime_index;

    // For a pool of length three, 2^64 mod 3 = 1: reject zero, then map four to one.
    let mut words = [0u64, 4u64].into_iter();
    assert_eq!(sample_audit_prime_index(3, || words.next().unwrap()).unwrap(), 1);

    // A singleton pool always selects its only entry.
    assert_eq!(sample_audit_prime_index(1, || u64::MAX).unwrap(), 0);
    assert!(sample_audit_prime_index(0, || 0).is_err());
}

#[test]
fn sampled_prime_wrapper_selects_then_audits_the_candidate() {
    use lattice_fhe_ppml::audit::{
        audit_negacyclic_product_with_sampled_prime, generate_audit_prime_pool,
    };

    let (a, b) = sparse_inputs();
    let exact = poly_negacyclic_mul_auxiliary_crt(&a, &b).unwrap();
    let pool = generate_audit_prime_pool(AUDIT_PRIME_EXPERIMENTAL, 3, 512).unwrap();

    // Pool length three: reject zero, then select index one from word four.
    let mut words = [0u64, 4u64].into_iter();
    let result = audit_negacyclic_product_with_sampled_prime(
        &a, &b, &exact, &pool, || words.next().unwrap(),
    ).unwrap();

    assert_eq!(result.prime_index, 1);
    assert_eq!(result.prime, pool[1]);
    assert!(result.accepted);

    let mut corrupted = exact;
    corrupted[0] += 1;
    let rejected = audit_negacyclic_product_with_sampled_prime(
        &a, &b, &corrupted, &pool, || 4u64,
    ).unwrap();
    assert_eq!(rejected.prime_index, 1);
    assert!(!rejected.accepted);
}

#[test]
fn experimental_audit_prime_and_root_are_valid_and_independent() {
    validate_audit_prime(AUDIT_PRIME_EXPERIMENTAL, AUDIT_PSI_EXPERIMENTAL).unwrap();
}

#[test]
fn independent_prime_audit_accepts_correct_product_and_rejects_corruption() {
    let (a, b) = sparse_inputs();
    let exact = poly_negacyclic_mul_auxiliary_crt(&a, &b).unwrap();

    assert!(audit_negacyclic_product_mod_prime(
        &a, &b, &exact, AUDIT_PRIME_EXPERIMENTAL, AUDIT_PSI_EXPERIMENTAL,
    ).unwrap());

    let mut corrupted = exact.clone();
    corrupted[0] += 1;
    assert!(!audit_negacyclic_product_mod_prime(
        &a, &b, &corrupted, AUDIT_PRIME_EXPERIMENTAL, AUDIT_PSI_EXPERIMENTAL,
    ).unwrap());

    let mut sign_flipped = exact.clone();
    sign_flipped[17] = -sign_flipped[17].clone();
    assert!(!audit_negacyclic_product_mod_prime(
        &a, &b, &sign_flipped, AUDIT_PRIME_EXPERIMENTAL, AUDIT_PSI_EXPERIMENTAL,
    ).unwrap());
}

#[test]
fn independent_prime_audit_rejects_invalid_parameters_and_bounds() {
    let (a, b) = sparse_inputs();
    let exact = poly_negacyclic_mul_auxiliary_crt(&a, &b).unwrap();

    assert!(validate_audit_prime(
        AUDIT_PRIME_EXPERIMENTAL - 1,
        AUDIT_PSI_EXPERIMENTAL,
    ).is_err());

    let mut invalid_root = AUDIT_PSI_EXPERIMENTAL + 1;
    if invalid_root == AUDIT_PRIME_EXPERIMENTAL {
        invalid_root += 1;
    }
    assert!(validate_audit_prime(
        AUDIT_PRIME_EXPERIMENTAL,
        invalid_root,
    ).is_err());

    let q_minus_one = ciphertext_modulus() - BigInt::from(1u8);
    let coefficient_bound = BigInt::from(N) * &q_minus_one * &q_minus_one;
    let mut out_of_bound = exact;
    out_of_bound[0] = coefficient_bound + BigInt::from(1u8);
    assert!(audit_negacyclic_product_mod_prime(
        &a, &b, &out_of_bound, AUDIT_PRIME_EXPERIMENTAL, AUDIT_PSI_EXPERIMENTAL,
    ).is_err());
}

#[test]
fn statement_binding_is_verified_before_challenge_is_requested() {
    use lattice_fhe_ppml::audit::{
        audit_negacyclic_product_with_sha256_binding, sha256_audit_binding,
        generate_audit_prime_pool,
    };

    let (a, b) = sparse_inputs();
    let exact = poly_negacyclic_mul_auxiliary_crt(&a, &b).unwrap();
    let pool = generate_audit_prime_pool(AUDIT_PRIME_EXPERIMENTAL, 3, 512).unwrap();
    let binding = sha256_audit_binding(&a, &b, &exact, &pool).unwrap();

    let mut requested_randomness = false;
    let mut changed = exact.clone();
    changed[0] += 1;
    let mismatch = audit_negacyclic_product_with_sha256_binding(
        &a, &b, &changed, binding, &pool,
        || { requested_randomness = true; 4u64 },
    );
    assert!(mismatch.is_err());
    assert!(!requested_randomness, "challenge source must not be called on binding mismatch");

    let mut words = [4u64].into_iter();
    let accepted = audit_negacyclic_product_with_sha256_binding(
        &a, &b, &exact, binding, &pool,
        || words.next().unwrap(),
    ).unwrap();
    assert_eq!(accepted.prime_index, 1);
    assert!(accepted.accepted);
}

#[test]
fn statement_binding_rejects_a_substituted_prime_pool() {
    use lattice_fhe_ppml::audit::{
        audit_negacyclic_product_with_sha256_binding, sha256_audit_binding,
        generate_audit_prime_pool,
    };

    let (a, b) = sparse_inputs();
    let exact = poly_negacyclic_mul_auxiliary_crt(&a, &b).unwrap();
    let committed_pool = generate_audit_prime_pool(AUDIT_PRIME_EXPERIMENTAL, 3, 512).unwrap();
    let substituted_pool = generate_audit_prime_pool(
        AUDIT_PRIME_EXPERIMENTAL + 2 * N as u64, 3, 512,
    ).unwrap();
    let binding = sha256_audit_binding(&a, &b, &exact, &committed_pool).unwrap();

    let mut requested_randomness = false;
    let result = audit_negacyclic_product_with_sha256_binding(
        &a, &b, &exact, binding, &substituted_pool,
        || { requested_randomness = true; 0u64 },
    );
    assert!(result.is_err());
    assert!(!requested_randomness, "pool substitution must be rejected before challenge sampling");
}

#[test]
fn os_csprng_and_canonical_transcript_complete_the_audit_flow() {
    use lattice_fhe_ppml::audit::{
        audit_negacyclic_product_with_os_csprng, os_csprng_u64, sha256_audit_binding,
        AuditTranscript, generate_audit_prime_pool, verify_audit_transcript,
    };

    // Smoke-test that the platform CSPRNG is available and returns a word.
    let _entropy_word = os_csprng_u64().unwrap();

    let (a, b) = sparse_inputs();
    let candidate = poly_negacyclic_mul_auxiliary_crt(&a, &b).unwrap();
    let pool = generate_audit_prime_pool(AUDIT_PRIME_EXPERIMENTAL, 3, 512).unwrap();
    let binding = sha256_audit_binding(&a, &b, &candidate, &pool).unwrap();

    let result = audit_negacyclic_product_with_os_csprng(
        &a, &b, &candidate, binding, &pool,
    ).unwrap();
    assert!(result.accepted);

    let transcript = AuditTranscript::from_result(binding, &pool, result).unwrap();
    assert_eq!(transcript.version, 1);
    assert_eq!(transcript.pool_size, 3);
    assert_eq!(transcript.selected_index as usize, result.prime_index);
    assert_eq!(transcript.selected_prime, result.prime.modulus);
    assert_eq!(transcript.selected_root, result.prime.psi);
    assert!(transcript.accepted);

    let encoded = transcript.to_bytes();
    assert!(encoded.starts_with(b"RNS-BFV-AUDIT-TRANSCRIPT-v1"));
    assert_eq!(encoded.len(), b"RNS-BFV-AUDIT-TRANSCRIPT-v1".len() + 4 + 32 + 32 + 8 * 4 + 1);

    assert!(verify_audit_transcript(&transcript, &a, &b, &candidate, &pool).unwrap());

    let mut altered_transcript = transcript;
    altered_transcript.selected_prime ^= 2;
    assert!(!verify_audit_transcript(&altered_transcript, &a, &b, &candidate, &pool).unwrap());

    let mut altered_candidate = candidate.clone();
    altered_candidate[0] += 1;
    assert!(!verify_audit_transcript(&transcript, &a, &b, &altered_candidate, &pool).unwrap());
}
