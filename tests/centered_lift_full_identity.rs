use lattice_fhe_ppml::{bfv_tensor_scale_round, poly_negacyclic_mul_integer};
use num_bigint::BigInt;
use num_traits::{Signed, Zero};

fn mod_q(x: BigInt, q: &BigInt) -> BigInt {
    let r = x % q;
    if r.is_negative() { r + q } else { r }
}

fn floor_div_positive(a: BigInt, b: &BigInt) -> BigInt {
    let quotient = &a / b;
    let remainder = &a % b;
    if remainder.is_negative() {
        quotient - BigInt::from(1u8)
    } else {
        quotient
    }
}

fn center(poly: &[BigInt], q: &BigInt) -> (Vec<BigInt>, Vec<BigInt>) {
    let mut centered = Vec::with_capacity(poly.len());
    let mut indicator = Vec::with_capacity(poly.len());
    for coefficient in poly {
        let alpha = if coefficient * 2 >= *q {
            BigInt::from(1u8)
        } else {
            BigInt::zero()
        };
        centered.push(coefficient - &alpha * q);
        indicator.push(alpha);
    }
    (centered, indicator)
}

fn scale_signed(poly: &[BigInt], q: &BigInt, t: u64) -> Vec<BigInt> {
    let half = q / 2;
    let t_big = BigInt::from(t);
    poly.iter()
        .map(|x| mod_q(floor_div_positive(x * &t_big + &half, q), q))
        .collect()
}

fn add_polys(a: &[BigInt], b: &[BigInt]) -> Vec<BigInt> {
    a.iter().zip(b).map(|(x, y)| x + y).collect()
}

fn add_mod(a: &[BigInt], b: &[BigInt], q: &BigInt) -> Vec<BigInt> {
    a.iter().zip(b).map(|(x, y)| mod_q(x + y, q)).collect()
}

fn mul_mod(a: &[BigInt], b: &[BigInt], q: &BigInt) -> Vec<BigInt> {
    poly_negacyclic_mul_integer(a, b)
        .unwrap()
        .into_iter()
        .map(|x| mod_q(x, q))
        .collect()
}

fn scale_components(
    c0: &[BigInt],
    c1: &[BigInt],
    d0: &[BigInt],
    d1: &[BigInt],
    q: &BigInt,
    t: u64,
) -> (Vec<BigInt>, Vec<BigInt>, Vec<BigInt>) {
    let u0 = poly_negacyclic_mul_integer(c0, d0).unwrap();
    let u1 = add_polys(
        &poly_negacyclic_mul_integer(c0, d1).unwrap(),
        &poly_negacyclic_mul_integer(c1, d0).unwrap(),
    );
    let u2 = poly_negacyclic_mul_integer(c1, d1).unwrap();
    (
        scale_signed(&u0, q, t),
        scale_signed(&u1, q, t),
        scale_signed(&u2, q, t),
    )
}

fn assert_poly_eq_mod(a: &[BigInt], b: &[BigInt], q: &BigInt) {
    assert_eq!(a.len(), b.len());
    for (index, (x, y)) in a.iter().zip(b).enumerate() {
        assert_eq!(mod_q(x - y, q), BigInt::zero(), "coefficient {index}");
    }
}

#[test]
fn full_three_component_lift_identity_with_nonzero_secret() {
    // Small odd Q makes the independent BigInt oracle inexpensive while
    // exercising all tensor components and a nonzero polynomial secret.
    let q = BigInt::from(65_537u64);
    let t = 257u64;
    let n = 8usize;

    let c0: Vec<BigInt> = (0..n)
        .map(|i| BigInt::from([65_536u64, 32_769, 7, 50_000, 19, 40_001, 65_535, 123][i]))
        .collect();
    let c1: Vec<BigInt> = (0..n)
        .map(|i| BigInt::from([31, 60_000, 32_768, 5, 65_530, 17, 44_444, 2][i]))
        .collect();
    let d0: Vec<BigInt> = (0..n)
        .map(|i| BigInt::from([32_768u64, 65_535, 11, 45_678, 3, 60_001, 29, 54_321][i]))
        .collect();
    let d1: Vec<BigInt> = (0..n)
        .map(|i| BigInt::from([65_534u64, 9, 38_000, 32_769, 21, 50_002, 6, 61_111][i]))
        .collect();
    let secret: Vec<BigInt> = [1i64, -1, 0, 1, 0, 0, -1, 0]
        .into_iter()
        .map(BigInt::from)
        .collect();

    let (c0_centered, alpha0) = center(&c0, &q);
    let (c1_centered, alpha1) = center(&c1, &q);
    let (d0_centered, beta0) = center(&d0, &q);
    let (d1_centered, beta1) = center(&d1, &q);

    let canonical = bfv_tensor_scale_round(&c0, &c1, &d0, &d1, &q, t).unwrap();
    let centered = scale_components(
        &c0_centered,
        &c1_centered,
        &d0_centered,
        &d1_centered,
        &q,
        t,
    );

    // A_j is the exact polynomial coefficient in U_tilde_j = U_j - Q*A_j + Q^2*B_j.
    let a0 = add_mod(
        &mul_mod(&alpha0, &d0, &q),
        &mul_mod(&c0, &beta0, &q),
        &q,
    );
    let a1 = add_mod(
        &add_mod(
            &mul_mod(&alpha0, &d1, &q),
            &mul_mod(&c0, &beta1, &q),
            &q,
        ),
        &add_mod(
            &mul_mod(&alpha1, &d0, &q),
            &mul_mod(&c1, &beta0, &q),
            &q,
        ),
        &q,
    );
    let a2 = add_mod(
        &mul_mod(&alpha1, &d1, &q),
        &mul_mod(&c1, &beta1, &q),
        &q,
    );

    let expected_delta = [
        a0.iter().map(|x| mod_q(-BigInt::from(t) * x, &q)).collect::<Vec<_>>(),
        a1.iter().map(|x| mod_q(-BigInt::from(t) * x, &q)).collect::<Vec<_>>(),
        a2.iter().map(|x| mod_q(-BigInt::from(t) * x, &q)).collect::<Vec<_>>(),
    ];
    for (component, (centered_component, canonical_component)) in
        [&centered.0, &centered.1, &centered.2]
            .into_iter()
            .zip([&canonical.0, &canonical.1, &canonical.2])
            .enumerate()
    {
        let observed: Vec<BigInt> = centered_component
            .iter()
            .zip(canonical_component)
            .map(|(x, y)| mod_q(x - y, &q))
            .collect();
        assert_poly_eq_mod(&observed, &expected_delta[component], &q);
    }

    // Independently verify the phase identity after evaluation at s.
    let delta0: Vec<BigInt> = centered.0.iter().zip(&canonical.0)
        .map(|(x, y)| mod_q(x - y, &q)).collect();
    let delta1: Vec<BigInt> = centered.1.iter().zip(&canonical.1)
        .map(|(x, y)| mod_q(x - y, &q)).collect();
    let delta2: Vec<BigInt> = centered.2.iter().zip(&canonical.2)
        .map(|(x, y)| mod_q(x - y, &q)).collect();
    let s2 = mul_mod(&secret, &secret, &q);
    let observed_phase = add_mod(
        &add_mod(&delta0, &mul_mod(&delta1, &secret, &q), &q),
        &mul_mod(&delta2, &s2, &q),
        &q,
    );

    let alpha_phase = add_mod(&alpha0, &mul_mod(&alpha1, &secret, &q), &q);
    let beta_phase = add_mod(&beta0, &mul_mod(&beta1, &secret, &q), &q);
    let c_phase = add_mod(&c0, &mul_mod(&c1, &secret, &q), &q);
    let d_phase = add_mod(&d0, &mul_mod(&d1, &secret, &q), &q);
    let expected_phase = mul_mod(&alpha_phase, &d_phase, &q);
    let expected_phase = add_mod(&expected_phase, &mul_mod(&c_phase, &beta_phase, &q), &q)
        .iter()
        .map(|x| mod_q(-BigInt::from(t) * x, &q))
        .collect::<Vec<_>>();

    assert_poly_eq_mod(&observed_phase, &expected_phase, &q);
}
