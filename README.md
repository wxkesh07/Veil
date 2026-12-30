```text
+------------------------------------------------------------------------------+
| VEIL / SYSTEMS RESEARCH                                         PROTOCOL 01  |
|                                                                              |
|                                                                              |
|                              ****##=                               =++       |
|  #   #  #####  #####  #      ########==                         =+***#       |
|  #   #  #        #    #      %%%%%%%%%%==                    =+**####%%      |
|  #   #  ####     #    #      %%%%%%%%%%%%%=                +**####%%%%%      |
|   # #   #        #    #       @@@@@@@%%%%%===           +***###%%%%%%@@      |
|    #    #####  #####  #####   @@@@@@@@%%%%%%====      +***###%%%%%@@@@@      |
|                               @@@@@@@@%%%%%%###=====+***####%%%%%@@@@@@      |
|                               @@@@@@@@%%%%%####***++***####%%%%%@@@@@@@      |
|  POST-QUANTUM                 @@@@@@@@%%%%%###**=======###%%%%%%@@@@@@@      |
|  SECURE COMMUNICATION         @@@@@@%%%%%####**++      ===#%%%%%%%@@@@@      |
|                               @@@%%%%%%####**+           ====%%%%%%@@@@      |
|                               %%%%%%%###**+                ====%%%%%%%%%     |
|  ML-KEM / ML-DSA               %%####**++                    ==%%%%%%%%%     |
|  AES-256-GCM                   ###**++                         ==#######     |
|                                                                              |
+------------------------------------------------------------------------------+
```

# Veil

**A Post-Quantum Secure Communication Framework**

Veil is an experimental desktop and CLI application for authenticated encrypted messaging and file transfer. Its Rust core combines standardized post-quantum primitives with authenticated encryption and independently verified peer fingerprints.

[Windows v0.1.7 pre-release](https://github.com/wxkesh07/Veil/releases/tag/v0.1.7) · [Documentation](docs/INDEX.md) · [Architecture](docs/ARCHITECTURE.md) · [Security](docs/LIMITATIONS.md)

## System overview

```mermaid
flowchart LR
  A[Veil client A] --> S[Authenticated session]
  S --> T[Direct TCP or WebRTC]
  T --> R[Veil client B]
  T -. ICE relay if needed .-> TURN[TURN server]
  TURN -. encrypted stream .-> R
  SIG[Signaling service] -. connection setup .-> A
  SIG -. connection setup .-> R
```

Peer fingerprints are verified independently. The native Veil protocol protects application records over either transport. Signaling and relay services can observe connection metadata.

## Capabilities

| Layer | Implementation |
| --- | --- |
| Identity | ML-DSA-65 signatures, SHA-256 fingerprints, OS keyring |
| Key establishment | Ephemeral ML-KEM-768 |
| Data protection | HKDF-SHA-256, AES-256-GCM and sequence checks |
| Communication | Paired chats, chunked file transfer and integrity checks |
| Connectivity | Direct TCP, WebRTC ICE and configured TURN fallback |
| Interface | Rust CLI and React/TypeScript/Tauri desktop |
| Verification | Built-in LAN checks, reports, benchmarks and CI |

## Start on Windows

1. Download the unsigned x64 installer and checksum from the [v0.1.7 release](https://github.com/wxkesh07/Veil/releases/tag/v0.1.7). Verify the checksum before installation.
2. On each device, open **Pair a device**, name and load a distinct identity.
3. Exchange pairing codes and compare the full fingerprints through a trusted independent channel.
4. Select **Pair and start receiving** on both devices. Open **Chats** to send messages or files.
5. For internet use, configure **Settings > Internet connection**. Follow the [Metered guide](docs/METERED.md), [Cloudflare guide](docs/CLOUDFLARE.md) or [self-hosted guide](docs/INTERNET.md).

See [chat guide](docs/CHAT.md) and [LAN verification](docs/BUILT_IN_LAN.md) for the complete workflows.

## Build and verify

On Windows, install Rust stable with MSVC, Visual Studio C++ Build Tools, WebView2, Node.js and pnpm for desktop development.

```powershell
.\scripts\doctor.ps1
cargo build --locked -p veil-cli
.\scripts\test.ps1
.\scripts\audit.ps1
.\scripts\benchmark.ps1
```

Use `scripts/package.ps1` for desktop packaging. See [demo](docs/DEMO.md), [test plan](docs/TEST_PLAN.md) and [evaluation](docs/EVALUATION.md).

## Repository map

```text
apps/
  cli/                 Command-line client
  desktop/             React + Tauri application
crates/
  veil-core/           Application service
  veil-crypto/         Cryptographic primitives
  veil-protocol/       Authentication and encrypted records
  veil-transport/      Bounded TCP framing
  veil-storage/        OS-backed identity seeds
  veil-transfer/       File validation
deploy/                Signaling and relay deployment options
docs/                  Guides and technical design
reports/               Test evidence and release gates
```

## Project status

v0.1.7 is an academic pre-release. Automated results are recorded in [test results](reports/TEST_RESULTS.md). Physical two-device LAN and live cross-network/forced-relay verification remain pending. See the [release gate](reports/RELEASE_GATE.md) for tracked evidence.

## Security

The protocol is experimental and has no independent cryptographic audit, formal proof or FIPS module validation. Selected NIST vectors do not establish certification. Verify peer fingerprints independently and use synthetic data for demonstrations. Do not use Veil for production secrets.

Read [SECURITY.md](SECURITY.md), [threat model](docs/THREAT_MODEL.md) and [limitations](docs/LIMITATIONS.md).

## License

Apache-2.0. See [LICENSE](LICENSE).
