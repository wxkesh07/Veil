# Architecture

[Documentation index](INDEX.md) · [Protocol](PROTOCOL.md) · [Threat model](THREAT_MODEL.md)

## System map

```mermaid
flowchart TD
  UI[React desktop] --> IPC[Tauri commands]
  IPC --> Core[veil-core]
  CLI[veil-cli] --> Core
  Core --> Storage[veil-storage / OS keyring]
  Core --> Protocol[veil-protocol]
  Protocol --> Crypto[veil-crypto]
  Core --> Transfer[veil-transfer]
  Core --> TCP[veil-transport / TCP]
  Core --> RTC[WebRTC data channel bridge]
  TCP --> Net[Untrusted network]
  RTC --> Net
```

## Component responsibilities

| Component | Responsibility |
| --- | --- |
| `veil-crypto` | ML-KEM-768, ML-DSA-65, AES-256-GCM, HKDF-SHA-256 and SHA-256 |
| `veil-protocol` | Signed handshake, pinned identities, directional keys and record sequencing |
| `veil-storage` | Identity seeds in the operating system keyring |
| `veil-transport` | Bounded length-prefixed TCP frames |
| `veil-transfer` | Chunk validation and file integrity |
| `veil-core` | Connections, application operations and verification |
| `apps/desktop` | Pairing, chat, settings and internet signaling |
| `apps/cli` | Command-line operations |

## Connection lifecycle

```mermaid
flowchart TD
  P[Verify peer fingerprints] --> D[Try direct TCP handshake]
  D -->|Success| S[Authenticated session]
  D -->|Handshake fails| I[Attempt WebRTC ICE]
  I -->|Direct ICE or TURN| H[Native Veil handshake]
  H --> S
  I -->|Failure| E[Report connection failure]
  S --> M[Encrypted message or file]
```

Internet signaling exchanges connection descriptions and supplies ICE configuration through the selected provider. Metered Realtime, Cloudflare and self-hosted HTTPS configurations have separate setup guides. The WebRTC channel carries the native authenticated protocol. A successful credential check alone does not prove that a relay allocation works.

## Trust boundaries

The network and signaling infrastructure can observe metadata. Peer fingerprints must be verified over an independent trusted channel. Endpoint security, OS keyrings and chosen output directories are trusted. See [threat model](THREAT_MODEL.md) and [limitations](LIMITATIONS.md).

## Verification

The built-in LAN suite coordinates 13 checks, including messages, synthetic files, wrong fingerprints, interrupted transfers and listener cancellation. Both reports share a session identifier. Physical LAN and live cross-network/forced-relay evidence remain pending. See [LAN verification](BUILT_IN_LAN.md) and [internet testing](METERED.md).
