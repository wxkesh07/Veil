# Progress
- v0.1.7 adds Metered Open Relay and Realtime signaling. Local signaling tests and the production frontend build passed. Live Metered account setup and testing remain pending.
- v0.1.6 adds Cloudflare Workers signaling and temporary Realtime TURN credentials. Worker tests and deployment dry-run passed. A live account deployment remains pending.
- v0.1.5 adds Internet transport with ICE, STUN and authenticated coturn configuration. Local authenticated transport and signaling tests passed. Live AWS tests remain pending.
- v0.1.3 completes the 13-check built-in LAN suite. The Windows release-mode loopback test passed with matching reports. Physical LAN evidence remains pending.
- v0.1.2 adds desktop Host/Join verification and automatically saved/exportable reports. The six-case runner passed localhost integration with matching hash reports. This does not supply physical LAN evidence.
Verified 31 of 32 ledger acceptance criteria (96.9%). The remaining criterion is physical two-device LAN testing. The full mandatory release gate remains blocked.
- Cloned main at 5961325fb02a65664de6bc71faaca128702bcf60462857f8966308b8d83c8796, preserving original README/license history.
- Inspected environment, implemented architecture, six Rust crates, CLI and Tauri desktop.
- Final locked Rust workspace passed 13 tests, including four NIST ACVP tests and two property tests. Formatting and Clippy passed.
- Independent CLI processes passed persistent identities, messaging and empty/small/multi-chunk files.
- Desktop frontend, debug and release native builds passed. Interactive desktop debug workflow verified identity, pinned peer, message, file send/receive and cancellation. Optimized build launched.
- Core Cargo Audit and Deny passed after benchmark dependency upgrade. Desktop Cargo Audit and pnpm production audit passed.
- Exported 14 Criterion benchmark results and one separate 16 MiB throughput/working-set observation.
- Linux CI passed sanitizer-backed fuzzing (2,174,106 executions in 31 seconds). Second-device LAN verification requires another device.
- Documentation, screenshot and release evidence prepared.
