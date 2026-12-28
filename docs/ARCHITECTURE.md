# Architecture

Veil provides a Rust service shared by a CLI and a React/Tauri desktop client. Each operation establishes a fresh authenticated session. The desktop keeps cryptographic operations in the Rust backend.

```mermaid
flowchart TD
  UI[React / Tauri] --> IPC[Typed Tauri commands]
  IPC --> Core[veil-core]
  CLI[veil-cli] --> Core
  Core --> Storage[veil-storage / OS keyring]
  Core --> Protocol[veil-protocol]
  Core --> Transfer[veil-transfer]
  Protocol --> Crypto[veil-crypto]
  Core --> Transport[veil-transport]
  Transport --> Net[Untrusted TCP network]
```

## Responsibilities

- `veil-crypto` wraps ML-KEM-768, ML-DSA-65, AES-256-GCM, HKDF-SHA-256 and SHA-256.
- `veil-protocol` manages pinned identities, signed handshakes, key confirmation and record sequencing.
- `veil-transport` reads and writes bounded length-prefixed TCP frames.
- `veil-storage` persists identity seeds through the operating system keyring.
- `veil-transfer` handles chunk validation and file integrity.
- `veil-core` coordinates connections, messaging, file operations and the built-in verification suite.
- `apps/cli` and `apps/desktop` expose the service to users.

## Communication flow

```mermaid
sequenceDiagram
  participant A as Sender
  participant N as Untrusted network
  participant B as Receiver
  Note over A,B: Verify identity fingerprints out of band first
  A->>N: Signed hello with ephemeral KEM public key
  N->>B: Signed hello
  B->>B: Verify pinned identity and encapsulate
  B->>N: KEM ciphertext and transcript signature
  N->>A: Signed response
  A->>A: Verify responder and derive directional keys
  A->>B: Encrypted key confirmation
  B->>A: Encrypted key confirmation
  A->>B: Authenticated encrypted application record
  B->>A: Encrypted receipt
```

## Trust boundaries

The network is untrusted. Identity fingerprints must be checked through an independent trusted channel. Endpoints, OS keyrings and local output directories are trusted. Network metadata remains observable. See [threat model](THREAT_MODEL.md) and [limitations](LIMITATIONS.md).

## Verification

The built-in LAN suite sends synthetic files of 0 bytes, 4 KiB and 8 MiB in both directions, checks content and SHA-256, and exchanges completion receipts. Reports share a session identifier. See [built-in LAN verification](BUILT_IN_LAN.md) and [the PowerShell kit](LAN_VERIFICATION.md) for additional negative probes. Physical two-device evidence remains pending.
