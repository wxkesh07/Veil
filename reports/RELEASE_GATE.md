# Release gates
**Development MVP verified on localhost; full release verification remains blocked.**

| Gate | Evidence |
| --- | --- |
| Rust prerequisites and build | Verified with MSVC, optimized CLI and desktop |
| Formatting and Clippy | Verified on final root workspace |
| Unit/integration tests | 13 passed including two property tests |
| Conformance | Four selected NIST ACVP tests passed; full validation and independent protocol interoperability pending |
| Authenticated session and encrypted messaging | Verified separate CLI processes and desktop/CLI |
| Secure file transfer | Verified empty/small/chunked CLI files, both desktop directions |
| Tampering, replay, untrusted peers | Verified negative tests |
| Source review/dependencies | Root Audit and Deny passed, desktop Audit passed, frontend production Audit passed; developer source review documented |
| Frontend build | Verified |
| Desktop launch and workflows | Verified debug app workflows; final optimized app identity, authenticated message and 64 MiB file send |
| Benchmark results | 14 exported Criterion results plus 16 MiB throughput and peak working-set observation |
| Documentation | Core docs, demo, screenshot, evaluation, reports present |
| Packaging | Optimized and debug NSIS installers produced; unsigned installer installation untested |
| Limitations | Documented |
| Physical LAN interoperability | Blocked, second physical device needed |
| Sanitizer-backed fuzzing | Verified on GitHub Ubuntu nightly with AddressSanitizer; 2,174,106 executions in 31 seconds |

The build is suitable for a measured academic localhost demonstration, subject to the documented limitations. Release approval requires the blocked mandatory gates to be addressed.

## GitHub Actions evidence

Commit cb7c745 passed [Windows CI](https://github.com/wxkesh07/Veil/actions/runs/52328392994) (Rust tests, fmt, Clippy, frontend and desktop check) and [dependency/security/fuzz checks](https://github.com/wxkesh07/Veil/actions/runs/52328392977) (Cargo Audit, Cargo Deny and AddressSanitizer wire fuzzing). Fuzzing completed 2,174,106 executions in 31 seconds without reported crashes. Initial checkout failed because the CI repository was initialized without its SHA-256 object format; exact commit checkout resolved it. The initial fuzz job then selected stable Rust; explicitly selecting nightly resolved this without removing sanitizers.

## Audit hardening release candidate

Local release workspace: 17 tests passed. Native Windows GNU cross-target
checking and Clippy passed, and both Rust dependency lockfiles passed Cargo
Audit. The frontend build, provider simulation tests and concurrent identity
creation test passed. Windows CI, an installer built from the hardened
revision, physical LAN and live cross-network/forced TURN evidence remain
pending. Both peers must use the updated receipt implementation.
