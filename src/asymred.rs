//! Scalar asymmetric modular reduction reconstructed from the surviving proof.
//!
//! This module implements the two-fold identity for q = 2^w - delta.
//! Source-level branch avoidance is not a constant-time guarantee; inspect
//! optimized assembly and perform target-specific leakage evaluation.

/// Validate the supported asymmetric-reduction parameters.
pub fn validate_params(w: u32, delta: u64) -> Result<u64, &'static str> {
    if w != 54 && w != 55 { return Err("w must be 54 or 55"); }
    let b = 1u64 << w;
    let h = w / 2;
    if delta == 0 || delta > (1u64 << h) - 1 {
        return Err("delta outside the proved range");
    }
    Ok(b - delta)
}

/// Reduce `z` to its canonical residue modulo `q=2^w-delta`.
///
/// Preconditions are checked by this safe wrapper. The arithmetic uses u128
/// for the first fold and u64 for the proven-bounded second fold.
pub fn asym_red(z: u128, w: u32, delta: u64) -> Result<u64, &'static str> {
    let q = validate_params(w, delta)?;
    let q128 = q as u128;
    if z > (q128 - 1) * (q128 - 1) {
        return Err("z outside the proved input domain");
    }
    let b = 1u128 << w;
    let mask = b - 1;
    let zh = z >> w;
    let zl = z & mask;
    let t1 = zh * (delta as u128) + zl;
    let t1h = t1 >> w;
    let t1l = t1 & mask;
    let t2 = t1h * (delta as u128) + t1l;
    debug_assert!(t2 < 2 * q128);
    let t2 = t2 as u64;
    let diff = (t2 as i64) - (q as i64);
    let mask = (diff >> 63) as u64;
    Ok(((diff as u64) & !mask) | (t2 & mask))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boundaries_match_remainder() {
        for w in [54u32,55] {
            for delta in [1u64, 3, 17, (1u64 << (w/2))-1] {
                let q=validate_params(w,delta).unwrap() as u128;
                let max=(q-1)*(q-1);
                let mut points=vec![0,1,q-1,q,q+1,max];
                for k in 1..=64u128 {
                    let x=(max*k)/65;
                    points.push(x);
                }
                for z in points {
                    assert_eq!(asym_red(z,w,delta).unwrap() as u128,z%q);
                }
            }
        }
    }
    #[test]
    fn rejects_out_of_domain() {
        let q=validate_params(54,1).unwrap() as u128;
        assert!(asym_red(q*q,54,1).is_err());
        assert!(validate_params(53,1).is_err());
    }
}
