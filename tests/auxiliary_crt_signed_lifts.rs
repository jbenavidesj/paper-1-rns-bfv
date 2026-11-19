use lattice_fhe_ppml::{
    ciphertext_modulus, poly_negacyclic_mul_auxiliary_crt,
    poly_negacyclic_mul_auxiliary_crt_signed, N,
};
use num_bigint::BigInt;
use num_traits::Zero;

fn sparse_oracle(
    n: usize,
    a: &[(usize, BigInt)],
    b: &[(usize, BigInt)],
) -> Vec<BigInt> {
    let mut out = vec![BigInt::zero(); n];
    for (i, x) in a {
        for (j, y) in b {
            let k = i + j;
            if k < n {
                out[k] += x * y;
            } else {
                out[k - n] -= x * y;
            }
        }
    }
    out
}

#[test]
fn signed_auxiliary_crt_matches_sparse_integer_oracle_at_n8192() {
    let q = ciphertext_modulus();
    let qm1 = &q - BigInt::from(1u8);
    let a_terms = vec![
        (0usize, -&qm1),
        (17, BigInt::from(123_456_789u64)),
        (N - 1, &qm1 - BigInt::from(7u8)),
        (4096, -BigInt::from(987_654_321u64)),
    ];
    let b_terms = vec![
        (0usize, &qm1 - BigInt::from(3u8)),
        (31, -BigInt::from(333_333_333u64)),
        (N - 1, -&qm1),
        (2048, BigInt::from(777_777_777u64)),
    ];
    let mut a = vec![BigInt::zero(); N];
    let mut b = vec![BigInt::zero(); N];
    for (i, x) in &a_terms { a[*i] = x.clone(); }
    for (i, x) in &b_terms { b[*i] = x.clone(); }

    let expected = sparse_oracle(N, &a_terms, &b_terms);
    let actual = poly_negacyclic_mul_auxiliary_crt_signed(&a, &b).unwrap();
    assert_eq!(actual, expected);
}

#[test]
fn canonical_auxiliary_crt_remains_identical_to_signed_crt() {
    let q = ciphertext_modulus();
    let mut a = vec![BigInt::zero(); N];
    let mut b = vec![BigInt::zero(); N];
    a[0] = &q - BigInt::from(1u8);
    a[123] = BigInt::from(987_654_321u64);
    a[N - 1] = BigInt::from(42u8);
    b[0] = &q - BigInt::from(2u8);
    b[456] = BigInt::from(123_456_789u64);
    b[N - 1] = BigInt::from(17u8);

    let canonical = poly_negacyclic_mul_auxiliary_crt(&a, &b).unwrap();
    let signed = poly_negacyclic_mul_auxiliary_crt_signed(&a, &b).unwrap();
    assert_eq!(canonical, signed);
}
