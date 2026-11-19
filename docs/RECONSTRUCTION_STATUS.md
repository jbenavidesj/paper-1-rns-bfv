# Reconstruction status (2026-11-18)

## Recovered from surviving artifacts

- Original archive filename and SHA-256 digest are recorded in the surviving manifest, but the original ZIP bytes and full source tree are unavailable.
- Cargo package identity and core dependencies are recorded in the API audit.
- Four ciphertext RNS primes, their negacyclic roots, BFV degree/modulus, gadget base and number of levels are recovered from the manuscript.
- Public-key, encryption and relinearization APIs are caller-sample APIs; production sampling and key generation are not part of the documented crate.

## Newly reconstructed

- Rust arithmetic and API implementation in `src/lib.rs`.
- Scalar AsymRed in `src/asymred.rs`.
- Nine new auxiliary NTT primes and roots, with a signed-CRT exact product path. These are mathematically selected for this reconstruction and are not asserted to match the lost original nine primes.
- N=8192 auxiliary tensor multiplication and auxiliary relinearization.
- Criterion benchmarks and GitHub Actions validation workflow.

## Verification completed in Python

- `scripts/verify_auxiliary_crt.py`: deterministic 64-bit primality, exact root orders, signed CRT bound, dense N=8192 CRT reconstruction checked against all four ciphertext NTT lanes, and sparse signed-integer negacyclic oracle passed.
- The nine-lane CRT modulus product is 477 bits; the signed uniqueness bound is 450 bits; floor of their ratio is 134217728.
- `docs/audit_reconstructed_api.py`: caller-sample API contract checks passed.
- `docs/verify_reconstruction_parameters.py`: recovered lane/root checks, deterministic toy arithmetic, and 800,000 AsymRed comparisons passed.
- `scripts/verify_bfv_bound.py`: term-by-term integer recomputation of the one-multiplication bound passed; the earlier larger manuscript number was not reproduced and has been superseded by the reproducible value documented in `docs/BFV_CORRECTNESS_AUDIT.md`.
- These Python checks do not compile or execute the Rust crate.

## Rust verification: GitHub Actions run 38

- `cargo fmt --all`: passed.
- `cargo test --release --lib`: 10 passed, 0 failed, 0 ignored.
- `cargo clippy --all-targets --all-features`: command exited successfully but emitted lint warnings. It is not warning-free.
- Criterion benchmark commands for N=8192 multiplication, tensor scale-and-round, relinearization, and AsymRed completed successfully.
- Run 38 completed the Python audits, formatting, Rust tests, Clippy, and benchmark commands successfully. The retained numeric Criterion baseline remains from run 17; see `docs/benchmark_results_run17.md` for its run identity, measurements, and limits.

## Interpretation and limits

The CI result establishes compilation and execution of this reconstructed crate and its current test suite. It does not establish full production BFV correctness, secure sampling/key generation, constant-time behavior, a security level, or production readiness. The N=8192 tests cover exact arithmetic oracles, dense differential checks, a toy caller-sample encryption/decryption roundtrip, and a synthetic evaluation-key phase identity.

The Criterion figures are a preliminary hosted-runner baseline only. CPU model and memory were not retained, and no controlled comparison against BEHZ, HPS, or another library has been performed. Do not claim performance superiority.

## Additional mathematical correction

The reconstructed scale-and-round routines use explicit mathematical floor division for negative exact integer lifts. Rust `BigInt` division truncates toward zero; using it directly would be incorrect for negative tensor coefficients. A regression test covers this behavior.


## Current Rust verification: GitHub Actions run 50

- Commit: `58eae5b50bfedc1b53c65001cf1209d087070cb4`.
- Workflow run: [run 50](https://github.com/jbenavidesj/paper-1-rns-bfv/actions/runs/44431606184), triggered by `push`; completed successfully.
- `cargo fmt --all`: passed.
- Independent Python audits: passed.
- `cargo test --release --lib`: 11 passed, 0 failed. This includes `full_n8192_relinearization_with_nonzero_sparse_key_errors`, which uses a deterministic nontrivial secret and constructed evaluation-key errors with one sparse coefficient of magnitude two per gadget level.
- `cargo clippy --all-targets --all-features`: exited successfully with lint warnings; not warning-free.
- Criterion benchmark command completed and printed fresh estimates: AsymRed 5.4990--5.5355 ns; auxiliary-CRT negacyclic multiplication 78.978--79.746 ms; tensor scale-and-round 319.48--321.84 ms; relinearization 2.1256--2.1370 s.
- Criterion also logged missing prior baseline sample files. The printed measurements are exploratory single-run observations, not controlled comparative results; host CPU and memory specifications were not retained.

The new relinearization test validates the implementation's arithmetic for a deliberately constructed key satisfying the modeled gadget relation and its explicit nonzero error contribution. It does not validate key generation, sampler distributions, security, or production noisy-key behavior.


## Current integrated verification: GitHub Actions run 64

- Commit: `05efc0f71b4d6c87cc4136a4dd893e1da0935603`.
- Workflow run: [run 64](https://github.com/jbenavidesj/paper-1-rns-bfv/actions/runs/44436174308), triggered by `push`; completed successfully.
- Independent Python audits: passed.
- IEEEtran manuscript compilation: passed. The workflow uploaded `Paper1_IEEEtran_revised.pdf` and `Paper1_IEEEtran_revised.log` as artifact `paper1-ieeetran-build` (artifact ID 14487798801; expires 2026-12-03).
- PDF inspection: 8-page US-letter output; visual inspection of all pages found no clipped columns, visibly overflowing equations, or broken tables. The LaTeX log contains no undefined citations/references and no overfull boxes; four underfull hbox notices remain, which are typographic warnings rather than compilation failures.
- `cargo fmt --all`: passed.
- `cargo test --release --lib`: 11 passed, 0 failed.
- `cargo clippy --all-targets --all-features`: command exited successfully with lint warnings, including items after the test module and unnecessary casts; it is not warning-free.
- Criterion commands completed and printed fresh estimates: AsymRed 4.8426–4.8613 ns; auxiliary-CRT negacyclic multiplication 76.162–76.260 ms; tensor scale-and-round 312.06–317.15 ms; relinearization 2.0397–2.1027 s. Criterion reported missing prior baseline sample files. These are exploratory single-run hosted-runner estimates, not controlled comparative results; host CPU and memory details were not retained.

The PDF's visual presentation is suitable for continued content review, not yet a final submission-ready assessment. In particular, the manuscript itself transparently identifies the toy transcript/MITM results as finite diagnostics whose experiment scripts and raw logs are absent from this release. They remain non-reproducible and must either be supplied with inputs and logs or removed/reframed before external submission. The contribution's journal-level novelty also remains unestablished.


## API input-validation contract

The generic BFV relinearization routine requires a positive modulus, equal polynomial lengths, canonical ciphertext components and canonical evaluation-key components in [0,q), a nonempty evaluation key, and enough gadget levels to represent c2. The auxiliary relinearization path additionally requires the configured ciphertext modulus and exactly GADGET_LEVELS key pairs; it applies the same canonical-range checks to c0, c1, c2, and every evaluation-key pair before auxiliary CRT multiplication. These checks validate input structure and arithmetic preconditions only. They do not verify the cryptographic relation between an evaluation-key pair and the secret, nor do they validate how keys or error samples were generated.
