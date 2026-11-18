#!/usr/bin/env python3
"""Textual API-contract check for the reconstructed crate; not a Rust build."""
from pathlib import Path
src = (Path(__file__).resolve().parents[1] / "src" / "lib.rs").read_text()
checks = {
    "caller-supplied public-key samples": "pub fn bfv_public_key_from_samples(\n    secret: &[BigInt], a: &[BigInt], error: &[BigInt]" in src,
    "caller-supplied encryption samples": "u: &[BigInt], e1: &[BigInt], e2: &[BigInt]" in src,
    "caller-supplied evaluation-key pairs": "eval_key: &[(Vec<BigInt>, Vec<BigInt>)]" in src,
    "public-key sampling responsibility documented": "The caller is responsible for sampling these distributions." in src,
    "encryption sampling responsibility documented": "u,e1,e2` are supplied by the caller" in src,
    "evaluation-key relation documented": "Each evaluation-key pair `(b_j,a_j)` must satisfy" in src,
}
for label, ok in checks.items():
    print(("PASS" if ok else "FAIL") + "  " + label)
if not all(checks.values()):
    raise SystemExit(1)
print("PASS  reconstructed API text contract (not compilation or execution)")
