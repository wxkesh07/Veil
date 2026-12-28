# Architecture
The desktop and CLI are clients of a Rust service. The protocol owns authentication and session sequencing, the crypto crate wraps algorithms, transport owns bounded TCP frames, transfer owns file validation, and storage owns OS-backed identity seeds.
```mermaid
flowchart TD
  UI[CLI / Tauri] --> Core[Core service]
  Core --> Storage[OS keyring]
  Core --> Protocol[Authenticated sessions]
  Core --> Transfer[File transfer]
  Protocol --> Crypto[RustCrypto]
  Core --> Transport[Bounded TCP transport]
  Transport --> Network[Untrusted network]
```
