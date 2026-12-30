# Test evidence

## v0.1.7 Metered signaling

Two local tests passed with a simulated Metered WebSocket service: TURN credential injection, key validation, paired channel derivation, offer/answer delivery and bounds. The TypeScript production build and desktop Clippy passed. Live Metered TURN and cross-network verification remain pending.

## v0.1.6 Cloudflare signaling

Miniflare ran the Worker with its SQLite-backed Durable Object. Authentication, TURN credential responses with a mocked upstream, request bounds, delivery, queue capacity and concurrent polling passed. The Wrangler deployment dry run succeeded. The desktop production frontend build passed. Live Cloudflare TURN and cross-network verification remain pending.

## v0.1.5 internet transport

The locked MSVC release workspace passed all tests. The new duplex test passed authenticated message and file transfer with exact received bytes. The 13-check localhost LAN suite passed in 5.21 seconds. Root and desktop Clippy passed. The frontend production build and Python signaling tests passed. The installer script passed Bash syntax validation. Live WebRTC STUN and TURN on AWS remain unverified. Physical LAN verification remains pending.

## v0.1.4 chat redesign

The TypeScript and Vite production build, desktop MSVC Clippy, and optimized NSIS build passed. The optimized app launched. A local CLI peer sent two consecutive authenticated messages to the new receiver. Both receipts returned successfully and both chat bubbles appeared. The Windows Firewall permission prompt appeared. Physical two-device verification remains pending.

## v0.1.3 built-in verification

The Windows MSVC release-mode coordinated test passed all 13 checks in 5.53 seconds. Root and desktop Clippy passed. The frontend production build passed. The two-endpoint loopback test supplies development evidence. Physical LAN verification remains pending.

## v0.1.2 built-in verification

The coordinated runner completed its localhost integration test with six matching directional SHA-256 results. The complete root suite passed 14 tests. TypeScript and Vite production build passed. Physical two-device LAN verification remains pending.

| Check | Actual result |
| --- | --- |
| Final MSVC fmt, Clippy and locked workspace tests | Exit 0, 13 tests passed including four selected NIST ACVP tests and two property tests |
| Negative cases | Invalid signature, wrong pins, tampering, replay, downgrade, malformed input, invalid frame length, traversal, invalid digest, reordered chunks, interruption, cancellation and overwrite rejected |
| Separate CLI processes | Exit 0; OS keyring persistence, authenticated messaging, files 0, 57 and 200,000 bytes |
| React, TypeScript and Vite frontend | Exit 0 |
| Core Cargo Audit (198 deps), Cargo Deny | Exit 0; advisories, bans, licenses and sources OK with duplicate and unused-allowance warnings |
| Desktop Cargo Audit (448 deps) | Exit 0 |
| pnpm audit --prod | Exit 0, no known vulnerabilities |
| Tauri debug package | Exit 0, NSIS 2.74 MiB |
| Tauri optimized Windows package | Exit 0, final restricted capability NSIS 2.04 MiB; native executable launched, identity IPC verified |
| Desktop Rust formatting and Clippy | Exit 0 on final typed IPC implementation |
| Desktop UI | Identity fingerprint matched CLI; pin confirmation, desktop-to-CLI message, 256-byte file both directions, waiting cancellation verified |
| Final optimized desktop exchange | Typed IPC message and 64 MiB send to optimized CLI succeeded; peer receipt confirmed, SHA-256 281e519df3077b557c6b03f5da83c4e8d397219259615dd7c3308f89cae8f2a6 |
| Desktop file integrity | Both outputs matched SHA-256 40aff2e9d2d8922e47afd4648e6967497158785fbd1da870e7110266bf944880 |
| Criterion and memory | Exit 0, 14 CSV rows and 16 MiB independent process observation |
| Cargo Fuzz with ASAN | Failed link LNK1104 (missing clang_rt.asan_dynamic_runtime_thunk-x86_64.lib) |
| Unsanitized diagnostic probe | Failed link LNK1120 (__stop___sancov_pcs and related coverage symbols) |

Initial GNU compiler selection failed due to PATH and missing dlltool. Explicit MSVC PATH, RUSTC and RUSTDOC resolved it. Cargo Deny initially rejected local wildcard dependencies; exact local constraints fixed this. The P-256 benchmark initially introduced RUSTSEC-2026-0387; the updated baseline resolved it.

## GitHub Actions evidence

Commit cb7c745 passed [Windows CI](https://github.com/wxkesh07/Veil/actions/runs/52328392994) (Rust tests, fmt, Clippy, frontend and desktop check) and [dependency/security/fuzz checks](https://github.com/wxkesh07/Veil/actions/runs/52328392977) (Cargo Audit, Cargo Deny and AddressSanitizer wire fuzzing). Fuzzing completed 2,174,106 executions in 31 seconds without reported crashes. Initial checkout failed because the CI repository was initialized without its SHA-256 object format; exact commit checkout resolved it. The initial fuzz job then selected stable Rust; explicitly selecting nightly resolved this without removing sanitizers.

## Local audit hardening work

Added receipt validation, digest-bound file receipts, handshake deadlines,
bounded desktop listener concurrency and a cross-process identity creation
lock. The new receipt format requires both peers to be updated. Physical LAN
and cross-network tests remain pending. See the current local verification
entry in reports/TASKS.json before treating these changes as release evidence.

Local Linux release workspace tests passed (17 tests). Root Clippy and
Windows GNU cross-target desktop check and Clippy passed. A separate-process
CLI test passed for messaging and empty, small and chunked files. Twelve
concurrent identity creations returned the same fingerprint. Windows runtime
and physical network tests were not performed for these changes.
Cargo Audit passed for both lockfiles against 1,711 loaded advisories.

Final local validation: production TypeScript/Vite build passed; 2 Metered
signaling tests, 2 Python signaling tests, the Cloudflare Worker test and
Wrangler deployment dry-run passed. The durable 12-process keyring race
regression and CLI message/file process test passed locally. Windows CI now
includes that process test. No live provider was contacted for network
verification.
