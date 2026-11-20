use criterion::{black_box, criterion_group, criterion_main, Criterion};
use num_bigint::BigInt;
use lattice_fhe_ppml::{
    audit::{audit_negacyclic_product_mod_prime, AUDIT_PRIME_EXPERIMENTAL, AUDIT_PSI_EXPERIMENTAL},
    giorgi_reference::{
        verify_negacyclic_product_at, verify_negacyclic_product_giorgi_os,
        GIORGI_BENCH_PRIME,
    },
    poly_negacyclic_mul_auxiliary_crt, N,
};

fn inputs() -> (Vec<BigInt>, Vec<BigInt>, Vec<BigInt>) {
    let a: Vec<BigInt> = (0..N).map(|i| BigInt::from((i as u64 * 7919 + 17) % 1_000_003)).collect();
    let b: Vec<BigInt> = (0..N).map(|i| BigInt::from((i as u64 * 104729 + 29) % 1_000_033)).collect();
    let h = poly_negacyclic_mul_auxiliary_crt(&a, &b).unwrap();
    (a,b,h)
}

fn compare(c: &mut Criterion) {
    let (a,b,h) = inputs();

    // Fixed challenge benchmarks isolate the verifier kernels. The two-stage
    // OS benchmark includes random-prime selection and random alpha sampling.
    c.bench_function("giorgi_binomial_evaluation_fixed_q_alpha_n8192", |bencher| {
        bencher.iter(|| verify_negacyclic_product_at(
            black_box(&a), black_box(&b), black_box(&h), 1_234_567,
            GIORGI_BENCH_PRIME,
        ).unwrap())
    });

    c.bench_function("giorgi_two_stage_os_challenge_n8192", |bencher| {
        bencher.iter(|| verify_negacyclic_product_giorgi_os(
            black_box(&a), black_box(&b), black_box(&h),
        ).unwrap())
    });


    c.bench_function("giorgi_binomial_evaluation_same_u64_q_as_ntt_n8192", |bencher| {
        bencher.iter(|| verify_negacyclic_product_at(
            black_box(&a), black_box(&b), black_box(&h), 1_234_567,
            AUDIT_PRIME_EXPERIMENTAL,
        ).unwrap())
    });

    c.bench_function("independent_prime_ntt_audit_fixed_n8192", |bencher| {
        bencher.iter(|| audit_negacyclic_product_mod_prime(
            black_box(&a), black_box(&b), black_box(&h),
            AUDIT_PRIME_EXPERIMENTAL, AUDIT_PSI_EXPERIMENTAL,
        ).unwrap())
    });
}
criterion_group!(benches, compare);
criterion_main!(benches);
