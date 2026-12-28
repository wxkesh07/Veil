# Veil — A Post-Quantum Secure Communication Framework

## Abstract

Quantum computing poses a long-term challenge to conventional public-key cryptography. An adversary may collect encrypted traffic today and attempt to decrypt it when sufficiently capable quantum computers become available. Veil is an experimental desktop and command-line communication framework developed to explore practical post-quantum protection for messages and files.

The system combines ML-KEM-768 for shared-secret establishment, ML-DSA-65 for identity signatures, HKDF-SHA-256 for directional key derivation and AES-256-GCM for authenticated encryption. SHA-256 supports public-key fingerprints and file integrity checks. A Rust core handles cryptographic operations, session sequencing and bounded network transport. A React and Tauri interface provides desktop access to messaging, file transfer and LAN verification.

The project evaluates selected NIST ACVP vectors, negative protocol tests, local client exchanges, dependency checks, fuzzing and performance benchmarks. The built-in LAN suite coordinates synthetic file transfers and generates reports for review. Physical two-device verification remains pending. Veil is an academic prototype with an experimental protocol and has not undergone an independent cryptographic audit or FIPS module validation.

**Keywords** — Post-quantum cryptography, ML-KEM, ML-DSA, authenticated encryption, secure communication, Rust.
