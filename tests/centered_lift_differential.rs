use lattice_fhe_ppml::{bfv_tensor_scale_round, poly_negacyclic_mul_integer};
use num_bigint::BigInt;
use num_traits::{Signed, Zero};

fn mod_q(x: BigInt, q: &BigInt) -> BigInt {
    let r = x % q;
    if r.is_negative() { r + q } else { r }
}

fn floor_div_positive(a: BigInt, b: &BigInt) -> BigInt {
    let q = &a / b;
    let r = &a % b;
    if r.is_negative() { q - BigInt::from(1u8) } else { q }
}

fn center(poly: &[BigInt], q: &BigInt) -> (Vec<BigInt>, Vec<BigInt>) {
    let mut centered = Vec::with_capacity(poly.len());
    let mut alpha = Vec::with_capacity(poly.len());
    for x in poly {
        let a = if x * 2 >= *q { BigInt::from(1u8) } else { BigInt::zero() };
        centered.push(x - &a * q);
        alpha.push(a);
    }
    (centered, alpha)
}

fn scale_signed(poly: &[BigInt], q: &BigInt, t: u64) -> Vec<BigInt> {
    let half = q / 2;
    let tb = BigInt::from(t);
    poly.iter()
        .map(|x| mod_q(floor_div_positive(x * &tb + &half, q), q))
        .collect()
}

fn negacyclic_add(a: &[BigInt], b: &[BigInt]) -> Vec<BigInt> {
    a.iter().zip(b).map(|(x, y)| x + y).collect()
}

fn negacyclic_mul_mod(a: &[BigInt], b: &[BigInt], q: &BigInt) -> Vec<BigInt> {
    poly_negacyclic_mul_integer(a, b)
        .unwrap()
        .into_iter()
        .map(|x| mod_q(x, q))
        .collect()
}

fn phase(c0: &[BigInt], c1: &[BigInt], s: &[BigInt], q: &BigInt) -> Vec<BigInt> {
    let product = negacyclic_mul_mod(c1, s, q);
    c0.iter().zip(product).map(|(x, y)| mod_q(x + y, q)).collect()
}

#[test]
fn canonical_and_centered_lifts_have_same_input_phase_but_distinct_tensor_outputs() {
    let q = BigInt::from(17u8);
    let t = 5u64;
    let secret = vec![BigInt::from(0u8); 4];

    // This phase-admissible toy case is intentionally outside the project's
    // large-parameter correctness regime; it tests lift semantics only.
    let c0 = vec![16.into(), 3.into(), 8.into(), 1.into()];
    let c1 = vec![0.into(), 0.into(), 0.into(), 0.into()];
    let d0 = vec![16.into(), 5.into(), 9.into(), 2.into()];
    let d1 = vec![0.into(), 0.into(), 0.into(), 0.into()];

    let (c0c, _) = center(&c0, &q);
    let (c1c, _) = center(&c1, &q);
    let (d0c, _) = center(&d0, &q);
    let (d1c, _) = center(&d1, &q);

    assert_eq!(phase(&c0, &c1, &secret, &q), phase(&c0c, &c1c, &secret, &q));
    assert_eq!(phase(&d0, &d1, &secret, &q), phase(&d0c, &d1c, &secret, &q));

    let canonical = bfv_tensor_scale_round(&c0, &c1, &d0, &d1, &q, t).unwrap();
    let centered_u0 = poly_negacyclic_mul_integer(&c0c, &d0c).unwrap();
    let centered_u1a = poly_negacyclic_mul_integer(&c0c, &d1c).unwrap();
    let centered_u1b = poly_negacyclic_mul_integer(&c1c, &d0c).unwrap();
    let centered_u1 = negacyclic_add(&centered_u1a, &centered_u1b);
    let centered_u2 = poly_negacyclic_mul_integer(&c1c, &d1c).unwrap();
    let centered = (
        scale_signed(&centered_u0, &q, t),
        scale_signed(&centered_u1, &q, t),
        scale_signed(&centered_u2, &q, t),
    );

    // The canonical and centered input residues are identical, but their
    // integer tensor-and-scale outputs need not coincide modulo q.
    assert_ne!(canonical.0, centered.0);

    // The output phase difference is exactly the lift-change identity.
    // Here s=0 and c1=d1=0, so only alpha0*d0 + c0*beta0 remains.
    let (_, alpha0) = center(&c0, &q);
    let (_, beta0) = center(&d0, &q);
    let a0d0 = negacyclic_mul_mod(&alpha0, &d0, &q);
    let c0b0 = negacyclic_mul_mod(&c0, &beta0, &q);
    let expected: Vec<BigInt> = a0d0
        .iter()
        .zip(c0b0)
        .map(|(x, y)| mod_q(-BigInt::from(t) * (x + y), &q))
        .collect();
    let observed: Vec<BigInt> = centered.0
        .iter()
        .zip(&canonical.0)
        .map(|(x, y)| mod_q(x - y, &q))
        .collect();
    assert_eq!(observed, expected);
}
