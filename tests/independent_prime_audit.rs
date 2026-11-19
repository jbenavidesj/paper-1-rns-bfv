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
