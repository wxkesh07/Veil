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

The built-in LAN suite sends synthetic files of 0 bytes, 4 KiB and 64 MiB in both directions. It checks SHA-256, wrong fingerprints, and interrupted transfers. Reports share a session identifier. See [built-in LAN verification](BUILT_IN_LAN.md). Physical two-device evidence remains pending.

## Internet transport

The desktop attempts the direct TCP handshake first. Before it sends application data, a failed handshake can trigger ICE fallback. A reliable WebRTC data channel carries bounded stream frames through the native authenticated protocol. STUN and TURN candidates come from an authenticated HTTPS service. The service can observe connection metadata. The existing peer fingerprint check and record encryption remain active on this transport. See [AWS deployment](INTERNET.md).

Metered Realtime provides a managed WebSocket signaling option. The paired devices derive the same channel from their random pairing routes. The service returns Open Relay ICE server credentials during the connection welcome message. The desktop verifies the native peer fingerprint before it sends application data. See [Metered setup](METERED.md).
