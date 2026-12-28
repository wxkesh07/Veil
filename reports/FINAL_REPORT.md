# Veil — Final engineering report

Veil is a functional academic post-quantum communication MVP for Windows. The original Git history was preserved and the implementation was developed locally. The desktop uses React, TypeScript, Tailwind and Tauri v2. Rust owns key handling, authenticated session setup, bounded transport, messaging and file processing.

## Architecture and implementation

- Six Rust libraries (veil-crypto, veil-protocol, veil-transport, veil-storage, veil-transfer, veil-core) and a CLI share the desktop service.
- ML-KEM-768 ephemeral encapsulation, ML-DSA-65 signed transcript, manually verified SHA-256 identity fingerprints, HKDF-SHA-256 directional keys and AES-256-GCM records.
- Strict protocol version and record sequence, encrypted key confirmations, bounded TCP framing, deadline handling and replay/tamper rejection.
- OS credential store holds identity seeds. Secure transfer uses 32 KiB chunks, 1 GiB maximum, authenticated packet metadata, SHA-256 integrity and no-clobber persistence.
- Desktop provides identity, peers, messaging, files, security details, settings and about flows. File progress events and cancellation are implemented; cancellation and bidirectional transfer exercised in the native debug build.
- Source layout includes three locked Rust workspaces (core, desktop and fuzz), pnpm lockfile, CI, developer scripts, benchmark code, fixtures and project state.

## Results and reproducibility

The final locked root Rust test suite passed 13 tests; root and desktop formatting and Clippy passed. Two independent CLI processes exchanged a message and files. Native desktop-to-CLI messages and files passed in both directions, and waiting cancellation returned controls to idle. The final optimized Windows executable launched, loaded an existing OS-backed identity, used the typed IPC request to send an authenticated message and transmitted a 64 MiB file with matching SHA-256. Debug and release NSIS installers were generated; the final release installer is 2.04 MiB.

Core Cargo Audit and Cargo Deny passed after upgrading a vulnerable P-256 benchmark dependency; desktop Cargo Audit and pnpm production audit passed. The developer review records medium and low findings. There is no independent audit.

Criterion measured 14 operations including PQ primitives, classical P-256, AES-GCM throughput, localhost session and file transfer. Mean session latency was 13.51 ms and mean 1 MiB file transfer latency was 108.50 ms. A separate 16 MiB process test achieved 37.73 MiB/s and peak working sets under 9 MB per process. All measured results, methodology and confidence intervals are in [evaluation](../docs/EVALUATION.md), [CSV](../benchmarks/results.csv) and [memory observation](../benchmarks/memory.json).

Run [doctor](../scripts/doctor.ps1), [test](../scripts/test.ps1), [audit](../scripts/audit.ps1), [benchmark](../scripts/benchmark.ps1) and [package](../scripts/package.ps1) from the Windows repository. See the [demo procedure](../docs/DEMO.md), [architecture](../docs/ARCHITECTURE.md) and [protocol](../docs/PROTOCOL.md).

## Unresolved gates and future work

Physical two-device LAN verification requires a second computer. Sanitizer-based fuzzing could not link on Windows, but Linux CI passed 2,174,106 executions in 31 seconds. The installer was produced but full installation and uninstall lifecycle were not exercised, and the installer is unsigned. Independently validated interoperability, broader algorithm conformance, persistent peer management, concurrent keyring creation protections, resumable transfers and independent cryptographic review remain future work. See [limitations](../docs/LIMITATIONS.md), [audit](AUDIT.md), [test evidence](TEST_RESULTS.md) and [release gate](RELEASE_GATE.md).

**Full release verification is incomplete.** The localhost MVP and measured academic demonstration are functional. No production-grade security or formally established quantum resistance is claimed.

## GitHub Actions evidence

Commit cb7c745 passed [Windows CI](https://github.com/wxkesh07/Veil/actions/runs/52328392994) (Rust tests, fmt, Clippy, frontend and desktop check) and [dependency/security/fuzz checks](https://github.com/wxkesh07/Veil/actions/runs/52328392977) (Cargo Audit, Cargo Deny and AddressSanitizer wire fuzzing). Fuzzing completed 2,174,106 executions in 31 seconds without reported crashes. Initial checkout failed because the CI repository was initialized without its SHA-256 object format; exact commit checkout resolved it. The initial fuzz job then selected stable Rust; explicitly selecting nightly resolved this without removing sanitizers.
