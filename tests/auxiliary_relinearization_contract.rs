use num_bigint::BigInt;
use lattice_fhe_ppml::{
    bfv_relinearize_auxiliary, ciphertext_modulus, GADGET_LEVELS, N,
};

fn zero_poly() -> Vec<BigInt> {
    vec![BigInt::from(0u8); N]
}

fn zero_key(levels: usize) -> Vec<(Vec<BigInt>, Vec<BigInt>)> {
    (0..levels)
        .map(|_| (zero_poly(), zero_poly()))
        .collect()
}

#[test]
fn auxiliary_relinearization_requires_exactly_configured_level_count() {
    let q = ciphertext_modulus();
    let c0 = zero_poly();
    let c1 = zero_poly();
    let c2 = zero_poly();

    assert!(
        bfv_relinearize_auxiliary(
            &c0, &c1, &c2, &zero_key(GADGET_LEVELS - 1), &q
        )
        .is_err(),
        "one fewer than the configured gadget levels must be rejected"
    );

    assert!(
        bfv_relinearize_auxiliary(
            &c0, &c1, &c2, &zero_key(GADGET_LEVELS + 1), &q
        )
        .is_err(),
        "one more than the configured gadget levels must be rejected"
    );
}

#[test]
fn auxiliary_relinearization_rejects_noncanonical_c2_before_multiplication() {
    let q = ciphertext_modulus();
    let c0 = zero_poly();
    let c1 = zero_poly();
    let mut c2 = zero_poly();
    c2[0] = q.clone();
    let key = zero_key(GADGET_LEVELS);

    assert!(
        bfv_relinearize_auxiliary(&c0, &c1, &c2, &key, &q).is_err(),
        "c2 coefficients must be canonical representatives in [0,Q)"
    );
}
