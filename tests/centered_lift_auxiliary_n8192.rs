use lattice_fhe_ppml::{
    bfv_tensor_scale_round_auxiliary,
    bfv_tensor_scale_round_auxiliary_signed,
    ciphertext_modulus,
    poly_negacyclic_mul_auxiliary_crt,
    N, T,
};
use num_bigint::BigInt;
use num_traits::Zero;

fn centered(poly: &[BigInt], q: &BigInt) -> (Vec<BigInt>, Vec<BigInt>) {
    let mut lift = Vec::with_capacity(poly.len());
    let mut alpha = Vec::with_capacity(poly.len());
    for x in poly {
        let a = if x * 2 >= *q { BigInt::from(1u8) } else { BigInt::zero() };
        lift.push(x - &a * q);
        alpha.push(a);
    }
    (lift, alpha)
}

fn add(a: &[BigInt], b: &[BigInt]) -> Vec<BigInt> {
    a.iter().zip(b).map(|(x, y)| x + y).collect()
}

fn sub_mod(a: &[BigInt], b: &[BigInt], q: &BigInt) -> Vec<BigInt> {
    a.iter().zip(b).map(|(x, y)| {
        let r = (x - y) % q;
        if r < BigInt::zero() { r + q } else { r }
    }).collect()
}

fn canonical(poly: &[BigInt], q: &BigInt) -> Vec<BigInt> {
    poly.iter()
        .map(|x| {
            let r = x % q;
            if r < BigInt::zero() { r + q } else { r }
        })
        .collect()
}

fn mul(a: &[BigInt], b: &[BigInt]) -> Vec<BigInt> {
    // The canonical CRT oracle intentionally receives canonical residues,
    // even when the algebraic intermediate was formed over the integers.
    let q = ciphertext_modulus();
    let a_can = canonical(a, &q);
    let b_can = canonical(b, &q);
    poly_negacyclic_mul_auxiliary_crt(&a_can, &b_can).unwrap()
}

fn assert_eq_mod(a: &[BigInt], b: &[BigInt], q: &BigInt, label: &str) {
    for (i, (x, y)) in a.iter().zip(b).enumerate() {
        let r = (x - y) % q;
        assert!(r.is_zero(), "{label}: coefficient {i} differs by {r}");
    }
}

#[test]
fn signed_auxiliary_tensor_scale_round_obeys_all_lift_identities_at_n8192() {
    let q = ciphertext_modulus();
    let mut c0 = vec![BigInt::zero(); N];
    let mut c1 = vec![BigInt::zero(); N];
    let mut d0 = vec![BigInt::zero(); N];
    let mut d1 = vec![BigInt::zero(); N];

    // Sparse but nontrivial inputs exercise wrap-around and both sides of Q/2.
    let samples = [
        (&mut c0, &[(0usize, 0u8), (1, 1), (17, 2), (N - 1, 3), (4096, 4)] as &[(usize,u8)]),
        (&mut c1, &[(0usize, 5u8), (31, 6), (1024, 7), (N - 1, 8)] as &[(usize,u8)]),
        (&mut d0, &[(0usize, 9u8), (7, 10), (2048, 11), (N - 1, 12)] as &[(usize,u8)]),
        (&mut d1, &[(0usize, 13u8), (63, 14), (4095, 15), (N - 1, 16)] as &[(usize,u8)]),
    ];
    let values = [
        &q - BigInt::from(1u8),
        &q / 2u8 + BigInt::from(3u8),
        BigInt::from(17u8),
        &q / 2u8 - BigInt::from(5u8),
        &q - BigInt::from(123u8),
        BigInt::from(91u8),
        &q / 2u8 + BigInt::from(1u8),
        BigInt::from(777u16),
        &q - BigInt::from(9u8),
        &q / 2u8 + BigInt::from(7u8),
        BigInt::from(333u16),
        &q - BigInt::from(101u8),
        &q / 2u8 - BigInt::from(11u8),
        &q - BigInt::from(29u8),
        BigInt::from(1234u16),
        &q / 2u8 + BigInt::from(19u8),
        &q - BigInt::from(77u8),
    ];
    for (poly, entries) in samples {
        for (index, value_index) in entries {
            poly[*index] = values[*value_index as usize].clone();
        }
    }

    let (cc0, a0) = centered(&c0, &q);
    let (cc1, a1) = centered(&c1, &q);
    let (dd0, b0) = centered(&d0, &q);
    let (dd1, b1) = centered(&d1, &q);

    let canonical = bfv_tensor_scale_round_auxiliary(&c0, &c1, &d0, &d1, &q, T).unwrap();
    let centered = bfv_tensor_scale_round_auxiliary_signed(&cc0, &cc1, &dd0, &dd1, &q, T).unwrap();

    let aa0 = add(&mul(&a0, &d0), &mul(&c0, &b0));
    let aa1 = add(
        &add(&mul(&a0, &d1), &mul(&c0, &b1)),
        &add(&mul(&a1, &d0), &mul(&c1, &b0)),
    );
    let aa2 = add(&mul(&a1, &d1), &mul(&c1, &b1));
    let expected = [
        aa0.iter().map(|x| ((-BigInt::from(T) * x) % &q + &q) % &q).collect::<Vec<_>>(),
        aa1.iter().map(|x| ((-BigInt::from(T) * x) % &q + &q) % &q).collect::<Vec<_>>(),
        aa2.iter().map(|x| ((-BigInt::from(T) * x) % &q + &q) % &q).collect::<Vec<_>>(),
    ];
    for (i, (cent, can)) in [&centered.0, &centered.1, &centered.2]
        .into_iter().zip([&canonical.0, &canonical.1, &canonical.2]).enumerate()
    {
        assert_eq_mod(&sub_mod(cent, can, &q), &expected[i], &q, "tensor component");
    }

    // Check the polynomial phase relation using a nonzero secret.
    let mut secret = vec![BigInt::zero(); N];
    secret[0] = BigInt::from(1u8);
    secret[1] = BigInt::from(1u8);
    secret[7] = BigInt::from(1u8);
    secret[N - 1] = BigInt::from(1u8);
    let delta0 = sub_mod(&centered.0, &canonical.0, &q);
    let delta1 = sub_mod(&centered.1, &canonical.1, &q);
    let delta2 = sub_mod(&centered.2, &canonical.2, &q);
    let s2 = mul(&secret, &secret);
    let observed_phase = add(&add(&delta0, &mul(&delta1, &secret)), &mul(&delta2, &s2));

    let alpha_phase = add(&a0, &mul(&a1, &secret));
    let beta_phase = add(&b0, &mul(&b1, &secret));
    let c_phase = add(&c0, &mul(&c1, &secret));
    let d_phase = add(&d0, &mul(&d1, &secret));
    let expected_phase_raw = add(&mul(&alpha_phase, &d_phase), &mul(&c_phase, &beta_phase));
    let expected_phase: Vec<BigInt> = expected_phase_raw.iter()
        .map(|x| ((-BigInt::from(T) * x) % &q + &q) % &q)
        .collect();
    assert_eq_mod(&observed_phase, &expected_phase, &q, "phase identity");
}
