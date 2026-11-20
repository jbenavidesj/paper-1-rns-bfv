use num_bigint::BigInt;
use lattice_fhe_ppml::{bfv_relinearize, GADGET_BASE};

fn zero_poly() -> Vec<BigInt> {
    vec![BigInt::from(0u8)]
}

fn gadget_key(levels: usize) -> Vec<(Vec<BigInt>, Vec<BigInt>)> {
    (0..levels)
        .map(|j| {
            (
                vec![BigInt::from(GADGET_BASE).pow(j as u32)],
                zero_poly(),
            )
        })
        .collect()
}

#[test]
fn one_level_accepts_base_minus_one_and_rejects_base() {
    let base = BigInt::from(GADGET_BASE);
    let q = &base * &base + BigInt::from(1u8);
    let c0 = zero_poly();
    let c1 = zero_poly();
    let secret = zero_poly();
    let key = gadget_key(1);

    let below_boundary = &base - BigInt::from(1u8);
    let (r0, r1) = bfv_relinearize(
        &c0, &c1, &[below_boundary.clone()], &key, &secret, &q,
    )
    .expect("B^1-1 must fit in one base-B digit");
    assert_eq!(r0, vec![below_boundary.clone()]);
    assert_eq!(r1, zero_poly());

    assert!(
        bfv_relinearize(&c0, &c1, &[base], &key, &secret, &q).is_err(),
        "B^1 must be rejected when only one gadget level is supplied"
    );
}

#[test]
fn two_levels_accept_base_squared_minus_one_and_reject_base_squared() {
    let base = BigInt::from(GADGET_BASE);
    let base_squared = &base * &base;
    let q = &base_squared + BigInt::from(1u8);
    let c0 = zero_poly();
    let c1 = zero_poly();
    let secret = zero_poly();
    let key = gadget_key(2);

    let below_boundary = &base_squared - BigInt::from(1u8);
    let (r0, r1) = bfv_relinearize(
        &c0, &c1, &[below_boundary.clone()], &key, &secret, &q,
    )
    .expect("B^2-1 must fit in two base-B digits");
    assert_eq!(r0, vec![below_boundary.clone()]);
    assert_eq!(r1, zero_poly());

    assert!(
        bfv_relinearize(&c0, &c1, &[base_squared], &key, &secret, &q).is_err(),
        "B^2 must be rejected when only two gadget levels are supplied"
    );
}

#[test]
fn configured_modulus_maximum_fits_in_fourteen_gadget_levels() {
    use lattice_fhe_ppml::{bfv_relinearize, ciphertext_modulus, GADGET_LEVELS};

    let q = ciphertext_modulus();
    let base = BigInt::from(GADGET_BASE);
    let key: Vec<(Vec<BigInt>, Vec<BigInt>)> = (0..GADGET_LEVELS)
        .map(|j| {
            (
                vec![base.pow(j as u32)],
                zero_poly(),
            )
        })
        .collect();
    let c0 = zero_poly();
    let c1 = zero_poly();
    let secret = zero_poly();
    let maximum = &q - BigInt::from(1u8);

    let (r0, r1) = bfv_relinearize(
        &c0, &c1, &[maximum.clone()], &key, &secret, &q,
    )
    .expect("Q-1 must fit in the configured 14-level gadget decomposition");
    assert_eq!(r0, vec![maximum.clone()]);
    assert_eq!(r1, zero_poly());

    assert!(
        bfv_relinearize(&c0, &c1, &[q.clone()], &key, &secret, &q).is_err(),
        "Q is not a canonical coefficient and must be rejected"
    );

    assert!(
        base.pow(GADGET_LEVELS as u32) > q,
        "configured Q must be strictly below B^L"
    );
}
