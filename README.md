<p align="center">
  <img src="assets/branding/veil-banner.png" alt="Veil — Post-Quantum Secure Communication" width="100%">
</p>

# Veil

**A Post-Quantum Secure Communication Framework**

Veil is an experimental Rust-based desktop and CLI application for authenticated encrypted messaging and file transfer. It combines standardized post-quantum primitives with authenticated encryption and manually verified peer identities.

[Download v0.1.2 pre-release](https://github.com/wxkesh07/Veil/releases/tag/v0.1.2) · [Architecture](docs/ARCHITECTURE.md) · [Demo](docs/DEMO.md) · [Security limitations](docs/LIMITATIONS.md)

## Features

- ML-KEM-768 ephemeral key encapsulation and ML-DSA-65 identity signatures
- AES-256-GCM authenticated encryption and HKDF-SHA-256 key derivation
- SHA-256 peer fingerprints and file integrity checks
- OS-backed identity seed storage and explicit peer fingerprint verification
- Bounded TCP framing, sequence checks and chunked file transfer
- React, TypeScript and Tauri desktop interface alongside the Rust CLI
- Built-in LAN verification with automatic reports

## Architecture

```mermaid
flowchart TD
  UI[React / Tauri desktop] --> Core[Rust core service]
  CLI[Rust CLI] --> Core
  Core --> Storage[OS keyring]
  Core --> Protocol[Authenticated session protocol]
  Core --> Transfer[Chunked file transfer]
  Protocol --> Crypto[ML-KEM / ML-DSA / AES-GCM / HKDF]
  Core --> Transport[Bounded TCP transport]
  Transport --> Network[Untrusted network]
```

See [architecture](docs/ARCHITECTURE.md), [protocol](docs/PROTOCOL.md), [cryptography](docs/CRYPTOGRAPHY.md) and [threat model](docs/THREAT_MODEL.md).

## Windows quick start

1. Download the Windows x64 installer from the [v0.1.2 pre-release](https://github.com/wxkesh07/Veil/releases/tag/v0.1.2). The installer is unsigned. Review the release notes and checksum before running it.
2. Load a distinct identity on each device under **Identity**.
3. Exchange and independently compare public fingerprints, then confirm the peer under **Peers**.
4. Use **Messaging** or **Files** to establish a connection to the other device's listener.
5. For a guided test, use **LAN Verification** and follow the [Host/Join instructions](docs/BUILT_IN_LAN.md).

## Build from source

Windows development requires Rust stable with the MSVC toolchain, Visual Studio C++ Build Tools, WebView2, Node.js and pnpm for the desktop frontend.

```powershell
.\scripts\doctor.ps1
cargo build --locked -p veil-cli
```

For the desktop application, use `scripts/package.ps1` as described in the [demo guide](docs/DEMO.md). The frontend source is in `apps/desktop`. See [test plan](docs/TEST_PLAN.md) for verification commands.

## Repository layout

| Path | Purpose |
| --- | --- |
| `crates/veil-crypto` | Cryptographic library wrappers |
| `crates/veil-protocol` | Handshake and encrypted session records |
| `crates/veil-transport` | Bounded TCP framing |
| `crates/veil-storage` | OS-backed identity storage |
| `crates/veil-transfer` | File transfer validation |
| `crates/veil-core` | Application service and LAN verification |
| `apps/cli` | Command-line client |
| `apps/desktop` | React and Tauri desktop application |
| `docs` | Design, usage and research notes |
| `reports` | Test evidence, audit notes and release gates |

## Validation

```powershell
.\scripts\test.ps1
.\scripts\audit.ps1
.\scripts\benchmark.ps1
```

Selected NIST ACVP vectors, negative tests, dependency checks and a short Linux sanitizer-backed fuzz run are documented in [test results](reports/TEST_RESULTS.md). See [evaluation](docs/EVALUATION.md) for measured benchmarks and methodology.

Physical two-device LAN evidence remains pending. The built-in suite and the separate [PowerShell verification kit](docs/LAN_VERIFICATION.md) cover different checks.

## Security and limitations

Veil is an academic prototype with an experimental protocol. It has no independent cryptographic audit, formal security proof or FIPS module validation. Selected NIST test vectors do not establish certification. Verify fingerprints through a trusted independent channel. Do not use Veil for production secrets.

Read [SECURITY.md](SECURITY.md) and [limitations](docs/LIMITATIONS.md) before use.

## License

Licensed under Apache-2.0. See [LICENSE](LICENSE).
