# Blockers and resolved issues
- Resolved: GNU compiler PATH conflict (missing dlltool). Explicit rustup MSVC compiler path passed.
- Resolved: pnpm blocked esbuild's build script. Repository-specific allowBuilds approved only esbuild and install/build passed.
- Resolved: Cargo Deny local wildcard dependencies. Exact local versions added and recheck passed.
- Resolved: RustSec RUSTSEC-2026-0387 in crypto-bigint 0.5.5 via benchmark-only P-256 0.13. Dependency updated to P-256 0.14.0 and crypto-bigint 0.7.12; audits, tests and benchmarks rerun.
- Physical two-device LAN testing requires access to a second machine.
- Sanitizer fuzzing blocked by missing Windows ASAN runtime. Secondary unsanitized probe also failed coverage linking. Ubuntu WSL exists but has no Rust/Clang toolchain; adding system packages would exceed the existing environment setup. Resolved through GitHub Ubuntu nightly CI: sanitizer-backed fuzz run passed 2,174,106 executions in 31 seconds.
- Full independent protocol interoperability and extensive conformance validation remain outstanding.
