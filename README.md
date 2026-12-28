# Veil
**A Post-Quantum Secure Communication Framework** — experimental college micro project in cybersecurity and applied cryptography.

Rust workspace with ML-KEM-768, ML-DSA-65, AES-256-GCM, HKDF-SHA-256, pinned peer identities, bounded TCP transport, message delivery and streaming file transfer. See [architecture](docs/ARCHITECTURE.md), [protocol](docs/PROTOCOL.md), and [threat model](docs/THREAT_MODEL.md).

## Build and run
On Windows, use Rust stable MSVC, Visual Studio C++ Build Tools, Node and pnpm for desktop development. Run `scripts/doctor.ps1`, then `cargo build --locked -p veil-cli`. See [demo](docs/DEMO.md) for two-profile commands. Status and evidence are tracked in [release gate](reports/RELEASE_GATE.md).

For the desktop application run `scripts/package.ps1`. The generated installer is under `apps/desktop/src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/`. Run `scripts/test.ps1`, `scripts/audit.ps1` and `scripts/benchmark.ps1` to reproduce engineering checks.

Download the Windows installer and two-device verification kit from [GitHub releases](https://github.com/wxkesh07/Veil/releases). See [LAN verification](docs/LAN_VERIFICATION.md) for the test procedure and paired report instructions.

![Veil identity setup with the updated logo](docs/screenshots/identity-logo.jpg)

![Verified authenticated exchange in the Windows release build](docs/screenshots/messaging.jpg)

## Security
For the desktop Host/Join test with automatic report generation, see [built-in LAN verification](docs/BUILT_IN_LAN.md).

This is an experimental academic protocol with manually verified peer fingerprints. See [limitations](docs/LIMITATIONS.md). It has no independent security audit or production certification.
