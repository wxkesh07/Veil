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
| Sanitizer-backed fuzzing | Blocked locally by missing Windows ASAN/coverage-linking environment; Linux CI unexecuted |

The build is suitable for a measured academic localhost demonstration, subject to the documented limitations. Release approval requires the blocked mandatory gates to be addressed.
