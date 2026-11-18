# Benchmark and CI record — Paper 1

## Run identity

- Repository: `jbenavidesj/paper-1-rns-bfv`
- GitHub Actions run: 17
- Run URL: https://github.com/jbenavidesj/paper-1-rns-bfv/actions/runs/44410531883
- Commit: `91c90e9a819448e49a7324a563432880dd7a7258`
- Result: success
- Runner image: Ubuntu 26.04.1 LTS (`ubuntu-26.04`), hosted GitHub Actions runner in Azure (westus)
- Rust compiler: `rustc 1.100.0 (0ef1bc386 2026-11-09)`
- CPU model and memory: not exposed in the retained job log; do not infer them.

## Validation results

- `cargo fmt --all`: passed.
- `cargo test --release --lib`: 10 passed, 0 failed, 0 ignored; test execution 2.88 s.
- `cargo clippy --all-targets --all-features`: command passed (exit status 0), but emitted lint warnings. It is not a warning-free Clippy result.
- Criterion benchmark command: `cargo bench --bench bfv_n8192 --bench asymred`: passed.

## Criterion measurements

The following are the Criterion estimates reported by this one hosted CI run. Brackets are the reported lower/point/upper estimates, not confidence intervals independently recomputed here.

| Benchmark | Reported estimate |
|---|---:|
| Scalar AsymRed, w=54 | 4.8466–4.8729 ns (point 4.8577 ns) |
| Auxiliary-CRT negacyclic multiplication, N=8192 | 76.219–76.992 ms (point 76.558 ms) |
| BFV tensor scale-and-round, N=8192 | 310.32–310.61 ms (point 310.46 ms) |
| Auxiliary-CRT relinearization, N=8192 | 2.0386–2.0542 s (point 2.0455 s) |

## Interpretation and limits

These measurements establish that the benchmark harness ran successfully on the recorded hosted runner. They are a first execution baseline, not a performance comparison and not evidence of superiority over BEHZ, HPS, other libraries, or optimized native implementations. The hosted runner's CPU model and memory were not retained in the log, so machine-level reproducibility is incomplete.

The benchmark functions use deterministic caller-supplied inputs. In particular, the relinearization benchmark constructs synthetic evaluation-key pairs satisfying `b_j + a_j*s = B^j` for the secret polynomial `s=1`, with zero evaluation-key error. This isolates the gadget decomposition and arithmetic path; it is not a realistic noisy evaluation key. The AsymRed benchmark uses one fixed near-maximum input at `w=54` and one `delta`, so its timing is a microbenchmark of that case, not a distribution-wide performance characterization. These measurements cover the listed arithmetic kernels, not a complete production BFV application, key generation, encryption/decryption throughput, end-to-end workloads, or constant-time behavior. A repeat run on a pinned/recorded machine and a comparison against a clearly specified baseline are needed before making performance claims in the manuscript.

## Outstanding quality work

Clippy completed successfully but reported warnings, including `needless_range_loop`, `too_many_arguments`, `type_complexity`, `unnecessary_cast`, and `items_after_test_module`. These should be triaged and either fixed or narrowly justified. The current CI workflow does not promote warnings to errors.

## Benchmark-input qualification

The relinearization benchmark's synthetic evaluation key is constructed so that `b_j + a_j*s = B^j` for `s=1`, with no error term. The measured result is therefore an arithmetic-path baseline under a deliberately simple deterministic key relation. It must not be interpreted as realistic BFV relinearization performance with a generated secret and noisy evaluation key.
