use num_bigint::BigInt;
use criterion::{black_box, criterion_group, criterion_main, Criterion};
use lattice_fhe_ppml::audit::{
    audit_negacyclic_product_mod_prime, generate_audit_prime_pool, validate_audit_prime_pool,
    AUDIT_PRIME_EXPERIMENTAL, AUDIT_PSI_EXPERIMENTAL,
};
use lattice_fhe_ppml::{
    bfv_relinearize_auxiliary, bfv_tensor_scale_round_auxiliary,
    ciphertext_modulus, GADGET_BASE, GADGET_LEVELS, N, T,
};

fn inputs() -> (Vec<BigInt>, Vec<BigInt>, Vec<BigInt>, Vec<BigInt>) {
    let a = (0..N).map(|i| BigInt::from((i as u64 * 7919 + 17) % 1_000_003)).collect();
    let b = (0..N).map(|i| BigInt::from((i as u64 * 104729 + 29) % 1_000_033)).collect();
    let c = (0..N).map(|i| BigInt::from((i as u64 * 31 + 7) % 10_007)).collect();
    let d = (0..N).map(|i| BigInt::from((i as u64 * 17 + 3) % 8_191)).collect();
    (a, b, c, d)
}

fn bench_bfv_n8192(c: &mut Criterion) {
    let q = ciphertext_modulus();
    let (a, b, c0, c1) = inputs();

    // Prepare a valid candidate outside the timed region. The measured audit
    // includes parameter validation, residue conversion, three NTTs and checks.
    let audit_candidate =
        lattice_fhe_ppml::poly_negacyclic_mul_auxiliary_crt(&a, &b).unwrap();

    // Emit a small independent timing diagnostic as well as Criterion's
    // statistical benchmark. This keeps the audit latency visible in CI logs
    // even if Criterion's report line is omitted by the log renderer.
    let mut audit_samples = Vec::with_capacity(21);
    for _ in 0..21 {
        let start = std::time::Instant::now();
        let accepted = audit_negacyclic_product_mod_prime(
            black_box(&a),
            black_box(&b),
            black_box(&audit_candidate),
            AUDIT_PRIME_EXPERIMENTAL,
            AUDIT_PSI_EXPERIMENTAL,
        )
        .unwrap();
        assert!(accepted, "known-correct audit candidate was rejected");
        audit_samples.push(start.elapsed().as_nanos());
    }
    audit_samples.sort_unstable();
    eprintln!(
        "AUDIT_DIRECT_MEDIAN_NS_N8192={}",
        audit_samples[audit_samples.len() / 2]
    );

    // Pool generation and pool validation are measured separately from
    // product auditing. All pools are deterministic public parameter sets.
    for pool_size in [1usize, 8, 32, 128] {
        c.bench_function(
            &format!("audit_prime_pool_generation_{pool_size}"),
            |bencher| {
                bencher.iter(|| {
                    generate_audit_prime_pool(
                        black_box(AUDIT_PRIME_EXPERIMENTAL),
                        pool_size,
                        16_384,
                    )
                    .unwrap()
                })
            },
        );
        let pool = generate_audit_prime_pool(
            AUDIT_PRIME_EXPERIMENTAL,
            pool_size,
            16_384,
        )
        .unwrap();
        c.bench_function(
            &format!("audit_prime_pool_validation_{pool_size}"),
            |bencher| {
                bencher.iter(|| validate_audit_prime_pool(black_box(&pool)).unwrap())
            },
        );
    }

    c.bench_function("independent_prime_audit_n8192", |bencher| {
        bencher.iter(|| {
            audit_negacyclic_product_mod_prime(
                black_box(&a),
                black_box(&b),
                black_box(&audit_candidate),
                AUDIT_PRIME_EXPERIMENTAL,
                AUDIT_PSI_EXPERIMENTAL,
            )
            .unwrap()
        })
    });
    c.bench_function("negacyclic_mul_auxiliary_crt_n8192", |bencher| {
        bencher.iter(|| {
            lattice_fhe_ppml::poly_negacyclic_mul_auxiliary_crt(
                black_box(&a), black_box(&b),
            ).unwrap()
        })
    });

    let (d0, d1, _, _) = inputs();
    c.bench_function("bfv_tensor_scale_round_auxiliary_n8192", |bencher| {
        bencher.iter(|| bfv_tensor_scale_round_auxiliary(
            black_box(&a), black_box(&b), black_box(&d0), black_box(&d1), &q, T,
        ).unwrap())
    });

    let c2: Vec<BigInt> = (0..N).map(|i| BigInt::from((i as u64 * 101 + 9) % 1_000_003)).collect();
    let mut eval_key = Vec::with_capacity(GADGET_LEVELS);
    for j in 0..GADGET_LEVELS {
        let bj = BigInt::from(GADGET_BASE).pow(j as u32);
        let mut a_j = Vec::with_capacity(N);
        let mut b_j = Vec::with_capacity(N);
        for i in 0..N {
            let av = BigInt::from((i as u64 * 97 + j as u64 * 101 + 1) % 1_000_003);
            let mut bv = (&bj - &av) % &q;
            if bv.sign() == num_bigint::Sign::Minus { bv += &q; }
            b_j.push(bv);
            a_j.push(av);
        }
        eval_key.push((b_j, a_j));
    }
    c.bench_function("bfv_relinearize_auxiliary_n8192", |bencher| {
        bencher.iter(|| bfv_relinearize_auxiliary(
            black_box(&c0), black_box(&c1), black_box(&c2),
            black_box(&eval_key), &q,
        ).unwrap())
    });
}
criterion_group!(benches, bench_bfv_n8192);
criterion_main!(benches);
