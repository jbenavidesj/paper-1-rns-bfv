use criterion::{black_box, criterion_group, criterion_main, Criterion};
use lattice_fhe_ppml::asymred::asym_red;
fn bench_asymred(c: &mut Criterion) {
    let w = 54u32;
    let delta = (1u64 << 27) - 1;
    let q = ((1u128 << w) - delta as u128) as u128;
    let z = (q - 1) * (q - 1) - 1234567;
    c.bench_function("asymred_w54", |b| b.iter(|| asym_red(black_box(z), w, delta).unwrap()));
}
criterion_group!(benches, bench_asymred);
criterion_main!(benches);
