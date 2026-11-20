//! Reconstructed Paper 1 reference harness.
//!
//! This crate is a fresh implementation based on surviving manuscript,
//! API-audit, parameter, and proof artifacts. It is NOT byte-identical to
//! the unavailable `paper1_rust_harness_eta2_aligned.zip`.
//!
//! Sampling is deliberately caller-supplied. This crate does not provide a
//! production RNG, CBD sampler, key generator, or security implementation.

pub mod asymred;
pub mod audit;
pub mod giorgi_reference;

use num_bigint::BigInt;
use num_traits::{Zero, ToPrimitive};

pub const N: usize = 8192;
pub const T: u64 = 65_537;
pub const GADGET_BASE: u64 = 1 << 16;
pub const GADGET_LEVELS: usize = 14;

pub const Q_LANES: [u64; 4] = [
    36_028_797_002_170_369,
    36_028_796_951_838_721,
    18_014_398_508_400_641,
    18_014_398_507_892_737,
];
pub const PSI_LANES: [u64; 4] = [
    22_505_317_672_356_688,
    29_410_112_198_941_026,
    9_354_911_369_072_846,
    12_617_745_759_101_472,
];

/// Nine auxiliary 53-bit NTT primes. Each is 1 modulo 2N and pairwise
/// coprime. Their product exceeds 2*N*(Q-1)^2, so centered CRT uniquely
/// reconstructs every coefficient of a negacyclic product of canonical
/// Q-residues at degree N=8192.
pub const AUX_Q: [u64; 9] = [
    9_007_199_254_429_697,
    9_007_199_254_364_161,
    9_007_199_254_331_393,
    9_007_199_253_921_793,
    9_007_199_252_840_449,
    9_007_199_252_807_681,
    9_007_199_252_545_537,
    9_007_199_252_119_553,
    9_007_199_251_660_801,
];
pub const AUX_PSI: [u64; 9] = [
    29_627_414_612_460,
    5_244_260_365_501_111,
    8_438_668_392_879_201,
    1_952_793_126_318_764,
    2_925_133_622_520_800,
    116_635_927_157_481,
    6_808_085_456_588_941,
    2_660_075_363_387_324,
    2_715_164_805_957_455,
];

pub fn ciphertext_modulus() -> BigInt {
    BigInt::parse_bytes(b"421249165630599354127590185589164472945208468246547404789529362433", 10).unwrap()
}

fn mod_q(x: BigInt, q: &BigInt) -> BigInt {
    let r = x % q;
    if r.is_negative() { r + q } else { r }
}

/// Mathematical floor division for a positive denominator. `BigInt`'s /
/// truncates toward zero, which is not the BFV nearest-rounding convention
/// for negative exact integer lifts.
fn div_floor_positive(a: BigInt, b: &BigInt) -> BigInt {
    let quotient = &a / b;
    let remainder = &a % b;
    if remainder.is_negative() { quotient - BigInt::from(1u8) } else { quotient }
}

use num_traits::Signed;

fn check_positive_modulus(q: &BigInt) -> Result<(), String> {
    if q <= &BigInt::zero() {
        return Err("modulus q must be positive".into());
    }
    Ok(())
}

fn check_canonical_coefficients(polys: &[&[BigInt]], q: &BigInt) -> Result<(), String> {
    check_positive_modulus(q)?;
    if polys.iter().flat_map(|p| p.iter()).any(|x| x.is_negative() || x >= q) {
        return Err("integer-lift inputs must be canonical coefficients in [0,q)".into());
    }
    Ok(())
}

fn check_poly_len(polys: &[&[BigInt]]) -> Result<usize, String> {
    let n = polys.first().ok_or("no polynomial arguments")?.len();
    if n == 0 || polys.iter().any(|p| p.len() != n) {
        return Err("polynomial lengths must be equal and nonzero".into());
    }
    Ok(n)
}

pub fn poly_add_mod(a: &[BigInt], b: &[BigInt], q: &BigInt) -> Result<Vec<BigInt>, String> {
    check_positive_modulus(q)?;
    check_poly_len(&[a, b])?;
    Ok(a.iter().zip(b).map(|(x,y)| mod_q(x+y, q)).collect())
}

pub fn poly_sub_mod(a: &[BigInt], b: &[BigInt], q: &BigInt) -> Result<Vec<BigInt>, String> {
    check_positive_modulus(q)?;
    check_poly_len(&[a, b])?;
    Ok(a.iter().zip(b).map(|(x,y)| mod_q(x-y, q)).collect())
}

pub fn poly_negacyclic_mul_integer(a: &[BigInt], b: &[BigInt]) -> Result<Vec<BigInt>, String> {
    let n = check_poly_len(&[a,b])?;
    let mut out = vec![BigInt::zero(); n];
    for i in 0..n {
        for j in 0..n {
            let p = &a[i] * &b[j];
            let k = i+j;
            if k < n { out[k] += p; } else { out[k-n] -= p; }
        }
    }
    Ok(out)
}

pub fn poly_negacyclic_mul_mod(a: &[BigInt], b: &[BigInt], q: &BigInt) -> Result<Vec<BigInt>, String> {
    check_positive_modulus(q)?;
    Ok(poly_negacyclic_mul_integer(a,b)?.into_iter().map(|x| mod_q(x,q)).collect())
}


/// Public-key arithmetic for caller-supplied samples. Returns `(b,a)` with
/// `b + a*s = error (mod q)` in Z_q[X]/(X^n+1).
/// The caller is responsible for sampling these distributions.
pub fn bfv_public_key_from_samples(
    secret: &[BigInt], a: &[BigInt], error: &[BigInt], q: &BigInt,
) -> Result<(Vec<BigInt>, Vec<BigInt>), String> {
    check_positive_modulus(q)?;
    check_poly_len(&[secret,a,error])?;
    let as_prod = poly_negacyclic_mul_mod(a,secret,q)?;
    let b = poly_sub_mod(error,&as_prod,q)?;
    Ok((b,a.to_vec()))
}

/// Encrypt using caller-supplied `u,e1,e2`; no sampler is included.
/// `u,e1,e2` are supplied by the caller; this function does not sample them.
/// Returns `(c0,c1)` and uses `Delta=floor(q/t)`.
pub fn bfv_encrypt_with_samples(
    pk_b: &[BigInt], pk_a: &[BigInt], plaintext: &[BigInt],
    u: &[BigInt], e1: &[BigInt], e2: &[BigInt], q: &BigInt, t: u64,
) -> Result<(Vec<BigInt>,Vec<BigInt>), String> {
    check_positive_modulus(q)?;
    check_poly_len(&[pk_b,pk_a,plaintext,u,e1,e2])?;
    if t < 2 { return Err("plaintext modulus t must be >= 2".into()); }
    let delta = q / BigInt::from(t);
    let bu = poly_negacyclic_mul_mod(pk_b,u,q)?;
    let au = poly_negacyclic_mul_mod(pk_a,u,q)?;
    let mut c0 = poly_add_mod(&bu,e1,q)?;
    let mut c1 = poly_add_mod(&au,e2,q)?;
    for i in 0..c0.len() {
        let m = mod_q(plaintext[i].clone(), &BigInt::from(t));
        c0[i] = mod_q(&c0[i] + &delta*m,q);
        c1[i] = mod_q(c1[i].clone(),q);
    }
    Ok((c0,c1))
}

/// BFV coefficientwise decryption/rounding for a supplied secret polynomial.
pub fn bfv_decrypt(
    c0: &[BigInt], c1: &[BigInt], secret: &[BigInt], q: &BigInt, t: u64,
) -> Result<Vec<BigInt>, String> {
    check_positive_modulus(q)?;
    check_poly_len(&[c0,c1,secret])?;
    if t < 2 { return Err("plaintext modulus t must be >= 2".into()); }
    let phase = poly_add_mod(c0,&poly_negacyclic_mul_mod(c1,secret,q)?,q)?;
    let tb = BigInt::from(t);
    let half = q / 2;
    Ok(phase.into_iter().map(|x| {
        mod_q(div_floor_positive(x* &tb + &half, q), &tb)
    }).collect())
}

/// Exact integer-lift tensor components followed by coefficientwise t/q
/// scale-and-round. Inputs are canonical coefficient representatives.
pub fn bfv_tensor_scale_round(
    c0: &[BigInt], c1: &[BigInt], d0: &[BigInt], d1: &[BigInt], q: &BigInt, t: u64,
) -> Result<(Vec<BigInt>,Vec<BigInt>,Vec<BigInt>), String> {
    check_positive_modulus(q)?;
    check_poly_len(&[c0,c1,d0,d1])?;
    check_canonical_coefficients(&[c0,c1,d0,d1], q)?;
    if t < 2 { return Err("plaintext modulus t must be >= 2".into()); }
    let x0 = poly_negacyclic_mul_integer(c0,d0)?;
    let x01 = poly_negacyclic_mul_integer(c0,d1)?;
    let x10 = poly_negacyclic_mul_integer(c1,d0)?;
    let x2 = poly_negacyclic_mul_integer(c1,d1)?;
    let x1: Vec<BigInt> = x01.iter().zip(x10.iter()).map(|(a,b)| a+b).collect();
    let tb = BigInt::from(t);
    let half = q/2;
    let scale = |v: Vec<BigInt>| -> Vec<BigInt> {
        v.into_iter().map(|x| mod_q(div_floor_positive(x* &tb + &half, q),q)).collect()
    };
    Ok((scale(x0),scale(x1),scale(x2)))
}

/// Relinearize `c0+c1*s+c2*s^2` using caller-supplied evaluation-key pairs.
/// Each evaluation-key pair `(b_j,a_j)` must satisfy
/// `b_j+a_j*s = B^j*s^2+e_j (mod q)`. The routine adds the
/// digit-weighted key components, replacing the quadratic phase term
/// by the corresponding positive digit-weighted key error.
/// The caller is responsible for generating and sampling these distributions.
pub fn bfv_relinearize(
    c0: &[BigInt], c1: &[BigInt], c2: &[BigInt],
    eval_key: &[(Vec<BigInt>, Vec<BigInt>)], secret: &[BigInt], q: &BigInt,
) -> Result<(Vec<BigInt>,Vec<BigInt>), String> {
    check_positive_modulus(q)?;
    check_poly_len(&[c0,c1,c2,secret])?;
    check_canonical_coefficients(&[c0,c1,c2], q)?;
    if eval_key.is_empty() { return Err("evaluation key must not be empty".into()); }
    for (b, a) in eval_key {
        check_poly_len(&[b, a, secret])?;
        check_canonical_coefficients(&[b, a], q)?;
    }
    let mut out0: Vec<BigInt> = c0.iter().map(|x| mod_q(x.clone(),q)).collect();
    let mut out1: Vec<BigInt> = c1.iter().map(|x| mod_q(x.clone(),q)).collect();
    let mut digits = vec![BigInt::zero(); c2.len()];
    let base = BigInt::from(GADGET_BASE);
    let mut residual: Vec<BigInt> = c2.iter().map(|x| mod_q(x.clone(),q)).collect();
    for (b,a) in eval_key.iter() {
        check_poly_len(&[b,a,secret])?;
        for i in 0..residual.len() {
            let digit = &residual[i] % &base;
            digits[i] = digit.clone();
            residual[i] = (&residual[i]-digit)/&base;
        }
        let p0 = poly_negacyclic_mul_mod(&digits,b,q)?;
        let p1 = poly_negacyclic_mul_mod(&digits,a,q)?;
        out0 = poly_add_mod(&out0,&p0,q)?;
        out1 = poly_add_mod(&out1,&p1,q)?;
    }
    if residual.iter().any(|x| !x.is_zero()) {
        return Err("evaluation key has insufficient gadget levels for c2".into());
    }
    Ok((out0,out1))
}

#[inline]
pub fn mul_mod_u64(a: u64, b: u64, q: u64) -> u64 { ((a as u128*b as u128)%(q as u128)) as u64 }

pub fn pow_mod_u64(mut a: u64, mut e: u64, q: u64) -> u64 {
    let mut r=1u64;
    while e>0 { if e&1==1 {r=mul_mod_u64(r,a,q);} a=mul_mod_u64(a,a,q); e>>=1; }
    r
}

fn cyclic_ntt(a: &mut [u64], omega: u64, q: u64, inverse: bool) -> Result<(),String> {
    let n=a.len();
    if n==0 || !n.is_power_of_two() { return Err("NTT length must be a nonzero power of two".into()); }
    if inverse && n as u64 >= q { return Err("NTT length is not invertible modulo q".into()); }
    let root=if inverse {pow_mod_u64(omega,q-2,q)} else {omega};
    let mut j=0usize;
    for i in 1..n {
        let mut bit=n>>1;
        while j&bit!=0 {j^=bit;bit>>=1;}
        j^=bit;
        if i<j {a.swap(i,j);}
    }
    let mut len=2;
    while len<=n {
        let wlen=pow_mod_u64(root,(n/len) as u64,q);
        for i in (0..n).step_by(len) {
            let mut w=1u64;
            for k in 0..len/2 {
                let u=a[i+k];
                let v=mul_mod_u64(a[i+k+len/2],w,q);
                a[i+k]=if u>=q-v {u-(q-v)} else {u+v};
                a[i+k+len/2]=if u>=v {u-v} else {q-(v-u)};
                w=mul_mod_u64(w,wlen,q);
            }
        }
        len*=2;
    }
    if inverse {
        let inv_n=pow_mod_u64(n as u64,q-2,q);
        for x in a { *x=mul_mod_u64(*x,inv_n,q); }
    }
    Ok(())
}

/// In-place negacyclic NTT/inverse NTT using a primitive 2N-th root psi.
pub fn negacyclic_ntt(a: &mut [u64], q: u64, psi: u64, inverse: bool) -> Result<(),String> {
    let n=a.len();
    if pow_mod_u64(psi,n as u64,q)!=q-1 || pow_mod_u64(psi,2*n as u64,q)!=1 {
        return Err("psi does not have exact order 2N".into());
    }
    let omega=mul_mod_u64(psi,psi,q);
    if inverse {
        cyclic_ntt(a,omega,q,true)?;
        let psi_inv=pow_mod_u64(psi,q-2,q);
        let mut p=1u64;
        for x in a { *x=mul_mod_u64(*x,p,q); p=mul_mod_u64(p,psi_inv,q); }
    } else {
        let mut p=1u64;
        for x in a.iter_mut() { *x=mul_mod_u64(*x,p,q); p=mul_mod_u64(p,psi,q); }
        cyclic_ntt(a,omega,q,false)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_invalid_moduli_and_noncanonical_tensor_inputs() {
        let zero = BigInt::zero();
        let negative = BigInt::from(-7);
        let q = BigInt::from(101);
        let a = vec![BigInt::from(1), BigInt::from(2)];
        let b = vec![BigInt::from(3), BigInt::from(4)];
        assert!(poly_add_mod(&a, &b, &zero).is_err());
        assert!(poly_sub_mod(&a, &b, &negative).is_err());
        assert!(poly_negacyclic_mul_mod(&a, &b, &zero).is_err());

        let good = vec![BigInt::from(0), BigInt::from(100)];
        let bad_negative = vec![BigInt::from(-1), BigInt::from(2)];
        let bad_upper = vec![BigInt::from(101), BigInt::from(2)];
        assert!(bfv_tensor_scale_round(&good, &good, &good, &good, &q, 7).is_ok());
        assert!(bfv_tensor_scale_round(&bad_negative, &good, &good, &good, &q, 7).is_err());
        assert!(bfv_tensor_scale_round(&bad_upper, &good, &good, &good, &q, 7).is_err());
        assert!(bfv_tensor_scale_round(&good, &good, &good, &good, &zero, 7).is_err());
    }

    #[test]
    fn relinearization_rejects_noncanonical_components_and_bad_levels() {
        let q = BigInt::from(101u32);
        let good = vec![BigInt::from(1), BigInt::from(2)];
        let negative = vec![BigInt::from(-1), BigInt::from(2)];
        let upper = vec![BigInt::from(101), BigInt::from(2)];
        let secret = good.clone();
        let key = vec![(good.clone(), good.clone())];

        assert!(bfv_relinearize(&good, &good, &good, &key, &secret, &q).is_ok());
        assert!(bfv_relinearize(&good, &good, &negative, &key, &secret, &q).is_err());
        assert!(bfv_relinearize(&good, &good, &upper, &key, &secret, &q).is_err());
        let bad_key = vec![(negative.clone(), good.clone())];
        assert!(bfv_relinearize(&good, &good, &good, &bad_key, &secret, &q).is_err());
        let short_key: Vec<(Vec<BigInt>,Vec<BigInt>)> = vec![];
        assert!(bfv_relinearize(&good, &good, &good, &short_key, &secret, &q).is_err());
    }

    #[test]
    fn relinearization_preserves_quadratic_phase_with_positive_key_relation() {
        let q = BigInt::from(101u32);
        let secret = vec![BigInt::from(1), BigInt::from(0)];
        let c0 = vec![BigInt::from(7), BigInt::from(8)];
        let c1 = vec![BigInt::from(9), BigInt::from(10)];
        let c2 = vec![BigInt::from(3), BigInt::from(4)];
        let a = vec![BigInt::from(5), BigInt::from(6)];
        let error = vec![BigInt::from(2), BigInt::from(1)];
        // For s=1, construct b+a*s = c2*s^2 + error (mod q).
        let b = c2.iter().zip(error.iter()).zip(a.iter())
            .map(|((x,e),y)| mod_q(x+e-y, &q)).collect::<Vec<_>>();
        let (r0, r1) = bfv_relinearize(&c0, &c1, &c2, &[(b,a)], &secret, &q).unwrap();
        let phase = r0.iter().zip(r1.iter())
            .map(|(x,y)| mod_q(x+y, &q)).collect::<Vec<_>>();
        let expected = c0.iter().zip(c1.iter()).zip(c2.iter()).zip(error.iter())
            .map(|(((x,y),z),e)| mod_q(x+y+z+e, &q)).collect::<Vec<_>>();
        assert_eq!(phase, expected);
    }

    #[test]
    fn negacyclic_integer_product_sign() {
        let a=vec![1.into(),2.into(),3.into(),4.into()];
        let b=vec![5.into(),6.into(),7.into(),8.into()];
        let got=poly_negacyclic_mul_integer(&a,&b).unwrap();
        let expected:Vec<BigInt>=vec![BigInt::from(-56),BigInt::from(-36),BigInt::from(2),BigInt::from(60)];
        assert_eq!(got,expected);
    }
    #[test]
    fn ntt_roundtrip_all_ciphertext_lanes() {
        for lane in 0..Q_LANES.len() {
            let mut x: Vec<u64> = (0..N)
                .map(|i| (i as u64 * i as u64 + 7) % Q_LANES[lane])
                .collect();
            let original = x.clone();
            negacyclic_ntt(&mut x, Q_LANES[lane], PSI_LANES[lane], false).unwrap();
            negacyclic_ntt(&mut x, Q_LANES[lane], PSI_LANES[lane], true).unwrap();
            assert_eq!(x, original);
        }
    }
    #[test]
    fn scale_round_uses_floor_for_negative_integer_lifts() {
        let q = BigInt::from(101u32);
        let t = BigInt::from(7u32);
        let half = &q / 2;
        let x = BigInt::from(-8i32);
        let got = mod_q(div_floor_positive(&x * &t + &half, &q), &q);
        // floor((-56 + 50.5)/101) = -1, represented modulo Q as 100.
        assert_eq!(got, BigInt::from(100u32));
    }

    #[test]
    fn auxiliary_primes_and_roots_are_valid() {
        for lane in 0..AUX_Q.len() {
            let p = AUX_Q[lane];
            let psi = AUX_PSI[lane];
            assert_eq!(p % (2 * N as u64), 1);
            assert_eq!(pow_mod_u64(psi, N as u64, p), p - 1);
            assert_eq!(pow_mod_u64(psi, (2 * N) as u64, p), 1);
        }
    }

    #[test]
    fn auxiliary_crt_sparse_n8192_matches_integer_oracle() {
        let q = ciphertext_modulus();
        let mut a = vec![BigInt::zero(); N];
        let mut b = vec![BigInt::zero(); N];
        a[0] = 3.into(); a[17] = 5.into(); a[N-1] = 7.into();
        b[0] = 11.into(); b[9] = 13.into(); b[N-2] = 17.into();
        let got = poly_negacyclic_mul_auxiliary_crt(&a, &b).unwrap();
        let expected = poly_negacyclic_mul_integer(&a, &b).unwrap();
        assert_eq!(got, expected);
        assert!(got.iter().all(|x| x.abs() < BigInt::from(1_000_000u64)));
        assert!(q > BigInt::zero());
    }

    #[test]
    fn auxiliary_crt_dense_n8192_matches_all_ciphertext_lanes() {
        let q_big = ciphertext_modulus();
        let mut a = Vec::with_capacity(N);
        let mut b = Vec::with_capacity(N);
        for i in 0..N {
            a.push(BigInt::from(((i as u64 * 7919 + 17) % 1_000_003) as u64));
            b.push(BigInt::from(((i as u64 * 104729 + 29) % 1_000_033) as u64));
        }
        let exact = poly_negacyclic_mul_auxiliary_crt(&a, &b).unwrap();
        for lane in 0..Q_LANES.len() {
            let p = Q_LANES[lane];
            let mut aa: Vec<u64> = a.iter().map(|x| bigint_mod_u64(x, p)).collect();
            let mut bb: Vec<u64> = b.iter().map(|x| bigint_mod_u64(x, p)).collect();
            negacyclic_ntt(&mut aa, p, PSI_LANES[lane], false).unwrap();
            negacyclic_ntt(&mut bb, p, PSI_LANES[lane], false).unwrap();
            for i in 0..N { aa[i] = mul_mod_u64(aa[i], bb[i], p); }
            negacyclic_ntt(&mut aa, p, PSI_LANES[lane], true).unwrap();
            for i in 0..N { assert_eq!(bigint_mod_u64(&exact[i], p), aa[i]); }
        }
        let coefficient_bound = BigInt::from(N) * BigInt::from(1_000_033u64).pow(2);
        assert!(exact.iter().all(|x| x.abs() <= coefficient_bound.clone()));
        assert!(q_big > BigInt::zero());
    }

    #[test]
    fn full_n8192_tensor_and_relinearization_phase_identity() {
        let q = ciphertext_modulus();
        let mut c0 = vec![BigInt::zero(); N];
        let mut c1 = vec![BigInt::zero(); N];
        let mut d0 = vec![BigInt::zero(); N];
        let mut d1 = vec![BigInt::zero(); N];
        for i in 0..N {
            c0[i] = BigInt::from((i as u64 * 31 + 7) % 10_007);
            c1[i] = BigInt::from((i as u64 * 17 + 3) % 8_191);
            d0[i] = BigInt::from((i as u64 * 13 + 11) % 9_973);
            d1[i] = BigInt::from((i as u64 * 19 + 5) % 7_919);
        }
        let (t0, t1, t2) = bfv_tensor_scale_round_auxiliary(&c0, &c1, &d0, &d1, &q, T).unwrap();
        let secret = { let mut s = vec![BigInt::zero(); N]; s[0] = BigInt::from(1u8); s };
        let mut ek = Vec::with_capacity(GADGET_LEVELS);
        for j in 0..GADGET_LEVELS {
            let bj_scalar = BigInt::from(GADGET_BASE).pow(j as u32);
            let mut aj = Vec::with_capacity(N);
            let mut bj = Vec::with_capacity(N);
            for i in 0..N {
                let av = BigInt::from((i as u64 * 97 + j as u64 * 101 + 1) % 1_000_003);
                bj.push(mod_q(&bj_scalar - &av, &q));
                aj.push(av);
            }
            ek.push((bj, aj));
        }
        let (r0, r1) = bfv_relinearize_auxiliary(&t0, &t1, &t2, &ek, &q).unwrap();
        let phase: Vec<BigInt> = r0.iter().zip(r1.iter()).map(|(x,y)| mod_q(x+y, &q)).collect();
        let expected: Vec<BigInt> = t0.iter().zip(t1.iter()).zip(t2.iter())
            .map(|((x,y),z)| mod_q(x+y+z, &q)).collect();
        assert_eq!(phase, expected);
        assert_eq!(secret[0], BigInt::from(1u8));
    }

    #[test]
    fn full_n8192_relinearization_with_nonzero_sparse_key_errors() {
        let q = ciphertext_modulus();
        let base = BigInt::from(GADGET_BASE);
        let secret_terms = vec![(0usize, BigInt::from(1)), (3usize, BigInt::from(1))];
        let secret_square_terms = vec![
            (0usize, BigInt::from(1)),
            (3usize, BigInt::from(2)),
            (6usize, BigInt::from(1)),
        ];

        // Multiply a dense polynomial by a short sparse polynomial in R_q[X]/(X^N+1).
        let mul_sparse = |a: &[BigInt], terms: &[(usize, BigInt)]| -> Vec<BigInt> {
            let mut out = vec![BigInt::zero(); N];
            for (i, x) in a.iter().enumerate() {
                for (j, y) in terms {
                    let k = i + *j;
                    if k < N { out[k] += x * y; } else { out[k-N] -= x * y; }
                }
            }
            out.into_iter().map(|x| mod_q(x, &q)).collect()
        };

        let c0 = vec![BigInt::zero(); N];
        let c1 = vec![BigInt::zero(); N];
        let c2: Vec<BigInt> = (0..N)
            .map(|i| BigInt::from((i as u64 * 7919 + 1237) % 1_000_003))
            .collect();

        let mut eval_key = Vec::with_capacity(GADGET_LEVELS);
        let mut expected_error = vec![BigInt::zero(); N];
        let mut accumulated_p0 = vec![BigInt::zero(); N];
        let mut accumulated_p1 = vec![BigInt::zero(); N];
        let mut residual = c2.clone();
        for j in 0..GADGET_LEVELS {
            let digits: Vec<BigInt> = residual.iter().map(|x| x % &base).collect();
            for i in 0..N { residual[i] = (&residual[i] - &digits[i]) / &base; }

            let a: Vec<BigInt> = (0..N)
                .map(|i| BigInt::from((i as u64 * 104729 + j as u64 * 13007 + 17) % 1_000_000_007))
                .collect();
            let as_product = mul_sparse(&a, &secret_terms);
            let mut error = vec![BigInt::zero(); N];
            let e_terms = vec![
                ((j * 37 + 11) % N, BigInt::from(if j % 2 == 0 { 2 } else { -2 })),
            ];
            for (k, value) in &e_terms { error[*k] += value; }
            let gadget_s2 = secret_square_terms.iter().fold(
                vec![BigInt::zero(); N],
                |mut acc, (k, value)| { acc[*k] += &base.pow(j as u32) * value; acc }
            );
            let b: Vec<BigInt> = (0..N)
                .map(|i| mod_q(&gadget_s2[i] - &as_product[i] + &error[i], &q))
                .collect();

            // Independent per-level phase identity: this isolates the
            // auxiliary CRT products from gadget decomposition and accumulation.
            let p0 = poly_negacyclic_mul_auxiliary_crt(&digits, &b).unwrap();
            let p1 = poly_negacyclic_mul_auxiliary_crt(&digits, &a).unwrap();
            for i in 0..N {
                accumulated_p0[i] = mod_q(&accumulated_p0[i] + &p0[i], &q);
                accumulated_p1[i] = mod_q(&accumulated_p1[i] + &p1[i], &q);
            }
            let p1s = mul_sparse(&p1, &secret_terms);
            let lhs: Vec<BigInt> = p0.iter().zip(p1s.iter())
                .map(|(x,y)| mod_q(x+y, &q)).collect();
            let mut relation_terms = secret_square_terms.iter()
                .map(|(k,v)| (*k, v * base.pow(j as u32))).collect::<Vec<_>>();
            relation_terms.extend(e_terms.iter().cloned());
            let rhs = mul_sparse(&digits, &relation_terms);
            assert_eq!(lhs, rhs, "per-level evaluation-key phase identity failed at level {j}");

            let digit_error = mul_sparse(&digits, &e_terms);
            for i in 0..N { expected_error[i] = mod_q(&expected_error[i] + &digit_error[i], &q); }
            eval_key.push((b, a));
        }
        assert!(residual.iter().all(BigInt::is_zero));

        let (r0, r1) = bfv_relinearize_auxiliary(&c0, &c1, &c2, &eval_key, &q).unwrap();
        let expected_r0: Vec<BigInt> = accumulated_p0.iter()
            .map(|x| mod_q(x.clone(), &q)).collect();
        let expected_r1: Vec<BigInt> = accumulated_p1.iter()
            .map(|x| mod_q(x.clone(), &q)).collect();
        assert_eq!(r0, expected_r0, "accumulated relinearization c0 differs from per-level products");
        assert_eq!(r1, expected_r1, "accumulated relinearization c1 differs from per-level products");
        let r1s = mul_sparse(&r1, &secret_terms);
        let phase = (0..N).map(|i| mod_q(&r0[i] + &r1s[i], &q)).collect::<Vec<_>>();
        let quadratic_phase = mul_sparse(&c2, &secret_square_terms);
        let expected = (0..N).map(|i|
            mod_q(&quadratic_phase[i] + &expected_error[i], &q)
        ).collect::<Vec<_>>();
        assert_eq!(phase, expected);

        let centered_bound = BigInt::from(2u8) * BigInt::from(GADGET_LEVELS)
            * BigInt::from(N) * BigInt::from(GADGET_BASE - 1);
        for x in expected_error {
            let centered = if x > &q / 2 { x - &q } else { x };
            assert!(centered.abs() <= centered_bound);
        }
    }

    #[test]
    fn caller_sample_key_and_encrypt_roundtrip_toy() {
        let q=BigInt::from(65537u64*4096+1);
        let s=vec![1.into(),0.into(),(-1).into(),0.into()];
        let a=vec![3.into(),2.into(),1.into(),4.into()];
        let e=vec![1.into(),(-1).into(),0.into(),1.into()];
        let (b,a2)=bfv_public_key_from_samples(&s,&a,&e,&q).unwrap();
        let u=vec![1.into(),0.into(),1.into(),0.into()];
        let e1=vec![0.into(),1.into(),0.into(),(-1).into()];
        let e2=vec![1.into(),0.into(),(-1).into(),0.into()];
        let m=vec![3.into(),2.into(),1.into(),0.into()];
        let (c0,c1)=bfv_encrypt_with_samples(&b,&a2,&m,&u,&e1,&e2,&q,T).unwrap();
        let dec=bfv_decrypt(&c0,&c1,&s,&q,T).unwrap();
        assert_eq!(dec,m);
    }
}


fn bigint_mod_u64(x: &BigInt, p: u64) -> u64 {
    let modulus = BigInt::from(p);
    let residue = x % &modulus;
    let canonical = if residue.is_negative() { residue + &modulus } else { residue };
    canonical.to_u64().expect("canonical residue fits u64")
}

/// Exact negacyclic multiplication through nine auxiliary NTT lanes and
/// centered CRT. Inputs must be canonical representatives in [0,Q).
pub fn poly_negacyclic_mul_auxiliary_crt(
    a: &[BigInt], b: &[BigInt],
) -> Result<Vec<BigInt>, String> {
    let q = ciphertext_modulus();
    check_positive_modulus(&q)?;
    check_poly_len(&[a, b])?;
    if a.iter().chain(b.iter()).any(|x| x.is_negative() || x >= &q) {
        return Err("auxiliary CRT inputs must be canonical coefficients in [0,Q)".into());
    }
    poly_negacyclic_mul_auxiliary_crt_signed(a, b)
}

/// Exact negacyclic multiplication for signed integer lifts using the same
/// nine-lane NTT/CRT reconstruction. Each input coefficient must satisfy
/// |x| < Q. The conservative coefficient bound 2*N*(Q-1)^2 therefore
/// remains valid, including for centered representatives.
pub fn poly_negacyclic_mul_auxiliary_crt_signed(
    a: &[BigInt], b: &[BigInt],
) -> Result<Vec<BigInt>, String> {
    check_positive_modulus(&ciphertext_modulus())?;
    let n = check_poly_len(&[a, b])?;
    if n != N { return Err(format!("auxiliary CRT path requires N={N}")); }
    let q_big = ciphertext_modulus();
    let q_minus_one = &q_big - BigInt::from(1u8);
    if a.iter().chain(b.iter()).any(|x| x.abs() > q_minus_one) {
        return Err("signed auxiliary CRT inputs must satisfy |coefficient| < Q".into());
    }

    let mut residues: Vec<Vec<u64>> = Vec::with_capacity(AUX_Q.len());
    for lane in 0..AUX_Q.len() {
        let p = AUX_Q[lane];
        let psi = AUX_PSI[lane];
        let mut aa: Vec<u64> = a.iter().map(|x| bigint_mod_u64(x, p)).collect();
        let mut bb: Vec<u64> = b.iter().map(|x| bigint_mod_u64(x, p)).collect();
        negacyclic_ntt(&mut aa, p, psi, false)?;
        negacyclic_ntt(&mut bb, p, psi, false)?;
        for i in 0..n { aa[i] = mul_mod_u64(aa[i], bb[i], p); }
        negacyclic_ntt(&mut aa, p, psi, true)?;
        residues.push(aa);
    }

    let mut moduli_product = BigInt::from(1u8);
    for p in AUX_Q { moduli_product *= BigInt::from(p); }
    let bound = BigInt::from(2usize * n) * &q_minus_one * &q_minus_one;
    if moduli_product <= bound {
        return Err("auxiliary CRT modulus product is insufficient for signed reconstruction".into());
    }

    let half = &moduli_product >> 1usize;
    let mut out = Vec::with_capacity(n);
    for k in 0..n {
        let mut x = BigInt::zero();
        let mut m = BigInt::from(1u8);
        for lane in 0..AUX_Q.len() {
            let p = AUX_Q[lane];
            let xm = bigint_mod_u64(&x, p);
            let mm = bigint_mod_u64(&m, p);
            let inv_m = pow_mod_u64(mm, p - 2, p);
            let delta = mul_mod_u64(
                (residues[lane][k] + p - xm) % p,
                inv_m,
                p,
            );
            x += &m * BigInt::from(delta);
            m *= BigInt::from(p);
        }
        if x > half { x -= &moduli_product; }
        out.push(x);
    }
    Ok(out)
}

/// Relinearization using the nine-lane exact auxiliary NTT/CRT multiplier.
/// Each key pair must satisfy b_j + a_j*s = B^j*s^2 + e_j (mod Q);
/// the digit-weighted key components are added to preserve the ciphertext phase.
/// The evaluation key must contain exactly the configured 14 gadget levels.
pub fn bfv_relinearize_auxiliary(
    c0: &[BigInt], c1: &[BigInt], c2: &[BigInt],
    eval_key: &[(Vec<BigInt>, Vec<BigInt>)], q: &BigInt,
) -> Result<(Vec<BigInt>, Vec<BigInt>), String> {
    check_positive_modulus(q)?;
    check_poly_len(&[c0, c1, c2])?;
    if q != &ciphertext_modulus() { return Err("auxiliary path is parameterized for the configured Q".into()); }
    if eval_key.len() != GADGET_LEVELS {
        return Err(format!("expected exactly {GADGET_LEVELS} evaluation-key levels"));
    }
    check_canonical_coefficients(&[c0, c1, c2], q)?;
    for (b, a) in eval_key {
        check_poly_len(&[b, a, c2])?;
        check_canonical_coefficients(&[b, a], q)?;
    }
    let mut out0: Vec<BigInt> = c0.iter().map(|x| mod_q(x.clone(), q)).collect();
    let mut out1: Vec<BigInt> = c1.iter().map(|x| mod_q(x.clone(), q)).collect();
    let mut residual = c2.to_vec();
    let base = BigInt::from(GADGET_BASE);
    for (b, a) in eval_key {
        check_poly_len(&[b, a, c2])?;
        let mut digits = Vec::with_capacity(c2.len());
        for x in residual.iter_mut() {
            let digit = &*x % &base;
            *x = (&*x - &digit) / &base;
            digits.push(digit);
        }
        let p0 = poly_negacyclic_mul_auxiliary_crt(&digits, b)?;
        let p1 = poly_negacyclic_mul_auxiliary_crt(&digits, a)?;
        out0 = poly_add_mod(&out0, &p0, q)?;
        out1 = poly_add_mod(&out1, &p1, q)?;
    }
    if residual.iter().any(|x| !x.is_zero()) {
        return Err("evaluation key has insufficient gadget levels for c2".into());
    }
    Ok((out0, out1))
}

/// Full exact tensor multiplication using the nine-lane auxiliary NTT/CRT
/// path, followed by the same coefficientwise BFV t/Q scale-and-round.
pub fn bfv_tensor_scale_round_auxiliary(
    c0: &[BigInt], c1: &[BigInt], d0: &[BigInt], d1: &[BigInt], q: &BigInt, t: u64,
) -> Result<(Vec<BigInt>, Vec<BigInt>, Vec<BigInt>), String> {
    check_positive_modulus(q)?;
    check_poly_len(&[c0, c1, d0, d1])?;
    if q != &ciphertext_modulus() { return Err("auxiliary path is parameterized for the configured Q".into()); }
    if t < 2 { return Err("plaintext modulus t must be >= 2".into()); }
    let x0 = poly_negacyclic_mul_auxiliary_crt(c0, d0)?;
    let x01 = poly_negacyclic_mul_auxiliary_crt(c0, d1)?;
    let x10 = poly_negacyclic_mul_auxiliary_crt(c1, d0)?;
    let x2 = poly_negacyclic_mul_auxiliary_crt(c1, d1)?;
    let x1: Vec<BigInt> = x01.iter().zip(x10.iter()).map(|(a, b)| a + b).collect();
    let tb = BigInt::from(t);
    let half_q = q / 2;
    let scale = |v: Vec<BigInt>| -> Vec<BigInt> {
        v.into_iter().map(|x| mod_q(div_floor_positive(x * &tb + &half_q, q), q)).collect()
    };
    Ok((scale(x0), scale(x1), scale(x2)))
}

/// Exact tensor-and-scale operation for signed integer lifts at the configured
/// Q and N=8192. This is a diagnostic/reference path; it does not replace the
/// canonical BFV API or assert a different encryption convention.
pub fn bfv_tensor_scale_round_auxiliary_signed(
    c0: &[BigInt], c1: &[BigInt], d0: &[BigInt], d1: &[BigInt], q: &BigInt, t: u64,
) -> Result<(Vec<BigInt>, Vec<BigInt>, Vec<BigInt>), String> {
    check_positive_modulus(q)?;
    check_poly_len(&[c0, c1, d0, d1])?;
    if q != &ciphertext_modulus() { return Err("auxiliary path is parameterized for the configured Q".into()); }
    if t < 2 { return Err("plaintext modulus t must be >= 2".into()); }
    let x0 = poly_negacyclic_mul_auxiliary_crt_signed(c0, d0)?;
    let x01 = poly_negacyclic_mul_auxiliary_crt_signed(c0, d1)?;
    let x10 = poly_negacyclic_mul_auxiliary_crt_signed(c1, d0)?;
    let x2 = poly_negacyclic_mul_auxiliary_crt_signed(c1, d1)?;
    let x1: Vec<BigInt> = x01.iter().zip(x10.iter()).map(|(a, b)| a + b).collect();
    let tb = BigInt::from(t);
    let half_q = q / 2;
    let scale = |v: Vec<BigInt>| -> Vec<BigInt> {
        v.into_iter().map(|x| mod_q(div_floor_positive(x * &tb + &half_q, q), q)).collect()
    };
    Ok((scale(x0), scale(x1), scale(x2)))
}
