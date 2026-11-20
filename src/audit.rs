//! Independent single-prime audit for exact negacyclic products.
//!
//! This module verifies a candidate integer product modulo a prime that is
//! independent of the producer's auxiliary-CRT basis. It does not reconstruct
//! the integer product and does not select randomness: prime selection and
//! output commitment belong to the calling protocol.

use num_bigint::BigInt;
use num_traits::{Signed, ToPrimitive};
use sha2::{Digest, Sha256};
use getrandom::getrandom;

use crate::{
    ciphertext_modulus, mul_mod_u64, negacyclic_ntt, pow_mod_u64, AUX_Q, N,
};

/// Experimental 64-bit NTT prime and primitive 2N-th root used by the first
/// reproducible audit test. This pair is independent of AUX_Q.
pub const AUDIT_PRIME_EXPERIMENTAL: u64 = 9_500_680_768_195_510_273;
pub const AUDIT_PSI_EXPERIMENTAL: u64 = 3_096_907_417_668_613_567;

/// Deterministic Miller-Rabin primality test for the full u64 range.
///
/// The seven bases below are sufficient for all 64-bit unsigned integers.
pub fn is_prime_u64(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    const SMALL: [u64; 12] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];
    for p in SMALL {
        if n % p == 0 {
            return n == p;
        }
    }

    let mut d = n - 1;
    let s = d.trailing_zeros();
    d >>= s;
    const BASES: [u64; 7] = [2, 325, 9_375, 28_178, 450_775, 9_780_504, 1_795_265_022];

    'witness: for base in BASES {
        let a = base % n;
        if a == 0 {
            continue;
        }
        let mut x = pow_mod_u64(a, d, n);
        if x == 1 || x == n - 1 {
            continue;
        }
        for _ in 1..s {
            x = mul_mod_u64(x, x, n);
            if x == n - 1 {
                continue 'witness;
            }
        }
        return false;
    }
    true
}

/// One eligible audit modulus together with a primitive 2N-th root.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AuditPrime {
    pub modulus: u64,
    pub psi: u64,
}


/// Fixed-size digest binding the ordered inputs and complete candidate.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AuditBinding(pub [u8; 32]);

/// Append an unambiguous length-prefixed byte string to a transcript.
fn append_field(transcript: &mut Vec<u8>, bytes: &[u8]) {
    transcript.extend_from_slice(&(bytes.len() as u64).to_be_bytes());
    transcript.extend_from_slice(bytes);
}

/// Canonically encode the statement being audited.
///
/// The encoding is domain-separated and binds N, Q, ordered input vectors,
/// and the complete signed candidate vector. A production caller must use a
/// collision-resistant 256-bit digest (for example SHA-256) as the hash.
pub fn audit_statement_bytes(
    a: &[BigInt],
    b: &[BigInt],
    candidate: &[BigInt],
) -> Result<Vec<u8>, String> {
    if a.len() != N || b.len() != N || candidate.len() != N {
        return Err(format!("binding requires all polynomial vectors to have N={N} coefficients"));
    }
    let q = ciphertext_modulus();
    if a.iter().chain(b.iter()).any(|x| x.is_negative() || x >= &q) {
        return Err("binding inputs must be canonical coefficients in [0,Q)".into());
    }
    let q_minus_one = &q - BigInt::from(1u8);
    let bound = BigInt::from(N) * &q_minus_one * &q_minus_one;
    if candidate.iter().any(|x| x.abs() > bound) {
        return Err("binding candidate coefficient exceeds the product bound".into());
    }

    let mut transcript = b"RNS-BFV-INDEPENDENT-PRIME-AUDIT-v1".to_vec();
    transcript.extend_from_slice(&(N as u64).to_be_bytes());
    append_field(&mut transcript, &q.to_signed_bytes_be());

    for polynomial in [a, b, candidate] {
        transcript.extend_from_slice(&(polynomial.len() as u64).to_be_bytes());
        for coefficient in polynomial {
            append_field(&mut transcript, &coefficient.to_signed_bytes_be());
        }
    }
    Ok(transcript)
}

/// Compute the protocol's domain-separated SHA-256 statement commitment.
pub fn sha256_audit_binding(
    a: &[BigInt],
    b: &[BigInt],
    candidate: &[BigInt],
    pool: &[AuditPrime],
) -> Result<AuditBinding, String> {
    compute_audit_binding(a, b, candidate, pool, |bytes| {
        let digest = Sha256::digest(bytes);
        let mut out = [0u8; 32];
        out.copy_from_slice(&digest);
        out
    })
}

/// Compute a binding digest for the complete audit statement.
///
/// The supplied hash must be a collision-resistant 256-bit digest in protocol
/// use. This function deliberately does not choose or provide the hash algorithm.
pub fn compute_audit_binding<F>(
    a: &[BigInt],
    b: &[BigInt],
    candidate: &[BigInt],
    pool: &[AuditPrime],
    hash: F,
) -> Result<AuditBinding, String>
where
    F: FnOnce(&[u8]) -> [u8; 32],
{
    validate_audit_prime_pool(pool)?;
    let mut transcript = audit_statement_bytes(a, b, candidate)?;
    transcript.extend_from_slice(b"\x00POOL\x00");
    transcript.extend_from_slice(&(pool.len() as u64).to_be_bytes());
    for item in pool {
        transcript.extend_from_slice(&item.modulus.to_be_bytes());
        transcript.extend_from_slice(&item.psi.to_be_bytes());
    }
    Ok(AuditBinding(hash(&transcript)))
}

/// Verify a SHA-256 commitment before sampling and auditing the challenge prime.
pub fn audit_negacyclic_product_with_sha256_binding<F>(
    a: &[BigInt],
    b: &[BigInt],
    candidate: &[BigInt],
    binding: AuditBinding,
    pool: &[AuditPrime],
    next_u64: F,
) -> Result<SampledAuditResult, String>
where
    F: FnMut() -> u64,
{
    audit_negacyclic_product_with_binding(
        a, b, candidate, binding, pool,
        |bytes| {
            let digest = Sha256::digest(bytes);
            let mut out = [0u8; 32];
            out.copy_from_slice(&digest);
            out
        },
        next_u64,
    )
}

/// Verify the binding before requesting challenge randomness, then select
/// and run one independent-prime audit.
///
/// The supplied hash must be collision-resistant. The random-word source must
/// be verifier-controlled and cryptographic in a real protocol. The closure
/// is not invoked unless the recomputed statement digest matches the binding.
pub fn audit_negacyclic_product_with_binding<F, H>(
    a: &[BigInt],
    b: &[BigInt],
    candidate: &[BigInt],
    binding: AuditBinding,
    pool: &[AuditPrime],
    hash: H,
    next_u64: F,
) -> Result<SampledAuditResult, String>
where
    F: FnMut() -> u64,
    H: FnOnce(&[u8]) -> [u8; 32],
{
    validate_audit_prime_pool(pool)?;
    let mut transcript = audit_statement_bytes(a, b, candidate)?;
    transcript.extend_from_slice(b"\x00POOL\x00");
    transcript.extend_from_slice(&(pool.len() as u64).to_be_bytes());
    for item in pool {
        transcript.extend_from_slice(&item.modulus.to_be_bytes());
        transcript.extend_from_slice(&item.psi.to_be_bytes());
    }
    if hash(&transcript) != binding.0 {
        return Err("audit statement does not match its pre-challenge binding".into());
    }
    audit_negacyclic_product_with_sampled_prime(a, b, candidate, pool, next_u64)
}

/// Result of an audit using a prime sampled from a supplied pool.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SampledAuditResult {
    /// Position selected in the caller-supplied, canonically ordered pool.
    pub prime_index: usize,
    /// Prime and root actually used by the modular audit.
    pub prime: AuditPrime,
    /// Whether every candidate coefficient matched the product modulo prime.
    pub accepted: bool,
}

/// Digest the ordered audit-prime manifest in a canonical encoding.
pub fn sha256_audit_pool_manifest(pool: &[AuditPrime]) -> Result<[u8; 32], String> {
    validate_audit_prime_pool(pool)?;
    let mut bytes = b"RNS-BFV-AUDIT-POOL-v1".to_vec();
    bytes.extend_from_slice(&(N as u64).to_be_bytes());
    bytes.extend_from_slice(&(pool.len() as u64).to_be_bytes());
    for item in pool {
        bytes.extend_from_slice(&item.modulus.to_be_bytes());
        bytes.extend_from_slice(&item.psi.to_be_bytes());
    }
    let digest = Sha256::digest(&bytes);
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    Ok(out)
}

/// Compact, serializable record of one completed audit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AuditTranscript {
    pub version: u32,
    pub statement_binding: AuditBinding,
    pub pool_manifest_digest: [u8; 32],
    pub pool_size: u64,
    pub selected_index: u64,
    pub selected_prime: u64,
    pub selected_root: u64,
    pub accepted: bool,
}

impl AuditTranscript {
    /// Construct a transcript record from the bound statement, pool, and result.
    pub fn from_result(binding: AuditBinding, pool: &[AuditPrime], result: SampledAuditResult) -> Result<Self, String> {
        validate_audit_prime_pool(pool)?;
        let pool_size = u64::try_from(pool.len()).map_err(|_| "audit pool size does not fit in u64")?;
        let selected_index = u64::try_from(result.prime_index).map_err(|_| "selected audit index does not fit in u64")?;
        if selected_index >= pool_size || pool[result.prime_index] != result.prime {
            return Err("transcript result does not match the selected pool entry".into());
        }
        Ok(Self {
            version: 1,
            statement_binding: binding,
            pool_manifest_digest: sha256_audit_pool_manifest(pool)?,
            pool_size,
            selected_index,
            selected_prime: result.prime.modulus,
            selected_root: result.prime.psi,
            accepted: result.accepted,
        })
    }

    /// Canonical binary encoding suitable for storage or external signing.
    pub fn to_bytes(self) -> Vec<u8> {
        let mut out = b"RNS-BFV-AUDIT-TRANSCRIPT-v1".to_vec();
        out.extend_from_slice(&self.version.to_be_bytes());
        out.extend_from_slice(&self.statement_binding.0);
        out.extend_from_slice(&self.pool_manifest_digest);
        out.extend_from_slice(&self.pool_size.to_be_bytes());
        out.extend_from_slice(&self.selected_index.to_be_bytes());
        out.extend_from_slice(&self.selected_prime.to_be_bytes());
        out.extend_from_slice(&self.selected_root.to_be_bytes());
        out.push(u8::from(self.accepted));
        out
    }
}

/// Verify transcript consistency against the supplied statement and full pool.
/// This does not prove uniform challenge sampling; that depends on the verifier.
pub fn verify_audit_transcript(transcript: &AuditTranscript, a: &[BigInt], b: &[BigInt], candidate: &[BigInt], pool: &[AuditPrime]) -> Result<bool, String> {
    if transcript.version != 1 { return Err("unsupported audit transcript version".into()); }
    validate_audit_prime_pool(pool)?;
    if transcript.pool_size != pool.len() as u64
        || transcript.pool_manifest_digest != sha256_audit_pool_manifest(pool)?
        || transcript.statement_binding != sha256_audit_binding(a, b, candidate, pool)? {
        return Ok(false);
    }
    let index = usize::try_from(transcript.selected_index).map_err(|_| "transcript index does not fit in usize")?;
    let Some(selected) = pool.get(index) else { return Ok(false); };
    if selected.modulus != transcript.selected_prime || selected.psi != transcript.selected_root { return Ok(false); }
    let accepted = audit_negacyclic_product_mod_prime(a, b, candidate, selected.modulus, selected.psi)?;
    Ok(accepted == transcript.accepted)
}

/// Find a deterministic exact-order root for an eligible prime.
///
/// Searching successive bases makes the output reproducible. This is a
/// parameter-generation routine, not a source of cryptographic randomness.
fn derive_audit_root(prime: u64) -> Result<u64, String> {
    let order = 2 * N as u64;
    if prime < (1u64 << 63) || prime % order != 1 || !is_prime_u64(prime) {
        return Err("root derivation requires an eligible 64-bit prime".into());
    }
    let exponent = (prime - 1) / order;
    let mut base = 2u64;
    while base < prime {
        let psi = pow_mod_u64(base, exponent, prime);
        if pow_mod_u64(psi, N as u64, prime) == prime - 1 {
            return Ok(psi);
        }
        base += 1;
    }
    Err("could not derive an exact-order audit root".into())
}

/// Deterministically enumerate an eligible audit-prime pool at or above
/// start, scanning the progression r = 1 (mod 2N).
///
/// max_candidates bounds the number of progression elements examined.
/// The returned primes are strictly increasing. The scan is reproducible,
/// but its output is public and must not be treated as a random challenge.
pub fn generate_audit_prime_pool(
    start: u64,
    count: usize,
    max_candidates: usize,
) -> Result<Vec<AuditPrime>, String> {
    if count == 0 {
        return Err("audit prime pool size must be positive".into());
    }
    if max_candidates < count {
        return Err("candidate-search limit must be at least the requested pool size".into());
    }
    if start < (1u64 << 63) {
        return Err("audit-prime search must start at or above 2^63".into());
    }

    let step = 2 * N as u64;
    let remainder = start % step;
    let adjustment = (1 + step - remainder) % step;
    let mut candidate = start
        .checked_add(adjustment)
        .ok_or("audit-prime search start overflows u64")?;
    let mut pool = Vec::with_capacity(count);

    for _ in 0..max_candidates {
        if candidate < (1u64 << 63) {
            return Err("audit-prime candidate fell below 2^63".into());
        }
        if !AUX_Q.contains(&candidate) && is_prime_u64(candidate) {
            let psi = derive_audit_root(candidate)?;
            pool.push(AuditPrime { modulus: candidate, psi });
            if pool.len() == count {
                validate_audit_prime_pool(&pool)?;
                return Ok(pool);
            }
        }
        match candidate.checked_add(step) {
            Some(next) => candidate = next,
            None => break,
        }
    }

    Err(format!(
        "search limit exhausted: found {} of {count} eligible audit primes",
        pool.len()
    ))
}

/// Obtain one uniformly distributed u64 word from the operating-system CSPRNG.
pub fn os_csprng_u64() -> Result<u64, String> {
    let mut bytes = [0u8; 8];
    getrandom(&mut bytes).map_err(|error| format!("OS CSPRNG unavailable: {error}"))?;
    Ok(u64::from_le_bytes(bytes))
}

/// Run a bound audit using operating-system randomness for the verifier challenge.
///
/// The statement and pool binding is checked before the OS CSPRNG is queried.
/// This is a local reference implementation; a distributed protocol must ensure
/// the verifier controls this randomness and the prover cannot influence it.
pub fn audit_negacyclic_product_with_os_csprng(
    a: &[BigInt],
    b: &[BigInt],
    candidate: &[BigInt],
    binding: AuditBinding,
    pool: &[AuditPrime],
) -> Result<SampledAuditResult, String> {
    validate_audit_prime_pool(pool)?;
    let expected = sha256_audit_binding(a, b, candidate, pool)?;
    if expected != binding {
        return Err("audit statement does not match its pre-challenge binding".into());
    }
    let prime_index = sample_audit_prime_index_fallible(pool.len(), os_csprng_u64)?;
    let prime = pool[prime_index];
    let accepted =
        audit_negacyclic_product_mod_prime(a, b, candidate, prime.modulus, prime.psi)?;
    Ok(SampledAuditResult { prime_index, prime, accepted })
}

/// Fallible variant of unbiased rejection sampling, used with system entropy.
pub fn sample_audit_prime_index_fallible<F>(
    pool_len: usize,
    mut next_u64: F,
) -> Result<usize, String>
where
    F: FnMut() -> Result<u64, String>,
{
    let modulus = u64::try_from(pool_len)
        .map_err(|_| "audit prime pool length does not fit in u64")?;
    if modulus == 0 {
        return Err("audit prime pool must not be empty".into());
    }
    let threshold = 0u64.wrapping_sub(modulus) % modulus;
    loop {
        let word = next_u64()?;
        if word >= threshold {
            return Ok((word % modulus) as usize);
        }
    }
}

/// Sample an index uniformly from a finite audit-prime pool using rejection sampling.
///
/// The caller supplies successive uniformly distributed u64 words. For a
/// protocol deployment, that source must be a cryptographically secure,
/// verifier-controlled source sampled only after the candidate is fixed.
/// Tests may supply deterministic words; this function does not create entropy
/// and does not itself establish that the source is unpredictable.
pub fn sample_audit_prime_index<F>(pool_len: usize, mut next_u64: F) -> Result<usize, String>
where
    F: FnMut() -> u64,
{
    let modulus = u64::try_from(pool_len)
        .map_err(|_| "audit prime pool length does not fit in u64")?;
    if modulus == 0 {
        return Err("audit prime pool must not be empty".into());
    }

    // 2^64 mod modulus. Reject this many low values so the accepted range
    // contains an exact multiple of modulus elements.
    let threshold = 0u64.wrapping_sub(modulus) % modulus;
    loop {
        let word = next_u64();
        if word >= threshold {
            return Ok((word % modulus) as usize);
        }
    }
}

/// Validate a finite audit-prime pool and its canonical increasing order.
pub fn validate_audit_prime_pool(pool: &[AuditPrime]) -> Result<(), String> {
    if pool.is_empty() {
        return Err("audit prime pool must not be empty".into());
    }
    for (index, item) in pool.iter().enumerate() {
        validate_audit_prime(item.modulus, item.psi)?;
        if index > 0 && pool[index - 1].modulus >= item.modulus {
            return Err("audit prime pool must be strictly increasing and duplicate-free".into());
        }
    }
    Ok(())
}

/// Validate the public arithmetic parameters of an independent audit lane.
pub fn validate_audit_prime(prime: u64, psi: u64) -> Result<(), String> {
    if prime < (1u64 << 63) {
        return Err("audit prime must be at least 2^63".into());
    }
    if prime % (2 * N as u64) != 1 {
        return Err("audit prime must be congruent to 1 modulo 2N".into());
    }
    if AUX_Q.contains(&prime) {
        return Err("audit prime must be independent of the producer AUX_Q basis".into());
    }
    if !is_prime_u64(prime) {
        return Err("audit modulus is not prime".into());
    }
    if pow_mod_u64(psi, N as u64, prime) != prime - 1
        || pow_mod_u64(psi, (2 * N) as u64, prime) != 1
    {
        return Err("audit root does not have exact order 2N".into());
    }
    Ok(())
}

fn residue_u64(value: &BigInt, modulus: u64) -> u64 {
    let m = BigInt::from(modulus);
    let mut residue = value % &m;
    if residue.is_negative() {
        residue += &m;
    }
    residue.to_u64().expect("canonical u64 residue")
}

/// Check a candidate exact negacyclic product with one independent NTT lane.
///
/// Inputs must be canonical representatives in [0,Q), and candidate
/// coefficients must satisfy |c_k| <= N(Q-1)^2. Under those bounds, the
/// modular comparison has the soundness bound described in the paper draft
/// when the prime is sampled uniformly from a fixed, public, finite pool
/// *after* the candidate output has been fixed.
pub fn audit_negacyclic_product_mod_prime(
    a: &[BigInt],
    b: &[BigInt],
    candidate: &[BigInt],
    prime: u64,
    psi: u64,
) -> Result<bool, String> {
    if a.len() != N || b.len() != N || candidate.len() != N {
        return Err(format!("audit requires all polynomial vectors to have N={N} coefficients"));
    }
    let q = ciphertext_modulus();
    if a.iter().chain(b.iter()).any(|x| x.is_negative() || x >= &q) {
        return Err("audit inputs must be canonical coefficients in [0,Q)".into());
    }

    let q_minus_one = &q - BigInt::from(1u8);
    let coefficient_bound = BigInt::from(N) * &q_minus_one * &q_minus_one;
    if candidate.iter().any(|x| x.abs() > coefficient_bound) {
        return Err("candidate coefficient exceeds the canonical-input product bound".into());
    }

    validate_audit_prime(prime, psi)?;

    let mut a_residues: Vec<u64> = a.iter().map(|x| residue_u64(x, prime)).collect();
    let mut b_residues: Vec<u64> = b.iter().map(|x| residue_u64(x, prime)).collect();

    negacyclic_ntt(&mut a_residues, prime, psi, false)?;
    negacyclic_ntt(&mut b_residues, prime, psi, false)?;
    for i in 0..N {
        a_residues[i] = mul_mod_u64(a_residues[i], b_residues[i], prime);
    }
    negacyclic_ntt(&mut a_residues, prime, psi, true)?;

    for i in 0..N {
        if residue_u64(&candidate[i], prime) != a_residues[i] {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Select one audit prime and check the supplied candidate with that lane.
///
/// The pool is validated before the caller's random-word source is invoked.
/// The caller must ensure the candidate is irrevocably fixed (for example,
/// by a binding commitment) before supplying verifier-controlled randomness.
/// This wrapper enforces selection and checking order, but does not implement
/// commitments, randomness generation, or a network protocol.
pub fn audit_negacyclic_product_with_sampled_prime<F>(
    a: &[BigInt],
    b: &[BigInt],
    candidate: &[BigInt],
    pool: &[AuditPrime],
    next_u64: F,
) -> Result<SampledAuditResult, String>
where
    F: FnMut() -> u64,
{
    validate_audit_prime_pool(pool)?;
    let prime_index = sample_audit_prime_index(pool.len(), next_u64)?;
    let prime = pool[prime_index];
    let accepted =
        audit_negacyclic_product_mod_prime(a, b, candidate, prime.modulus, prime.psi)?;
    Ok(SampledAuditResult {
        prime_index,
        prime,
        accepted,
    })
}
