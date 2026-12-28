# Evaluation

## Environment and methodology

Windows 11 Home Single Language (10.0.26300), Intel Core i5-13450HX (16 logical processors), Rust 1.100.1 MSVC x64, optimized Cargo bench profile, Criterion 0.7.0. Each benchmark used 10 samples, 1 second warm-up and a target measurement window of 2 seconds. Values are Criterion bootstrap mean estimates and confidence intervals exported into [results.csv](../benchmarks/results.csv). The workload ran on the development machine while other build activity was present; repeat under controlled load before drawing publication-quality conclusions.

| Operation | Mean latency |
| --- | ---: |
| ML-KEM-768 key generation | 17.98 µs |
| ML-KEM-768 encapsulation | 20.80 µs |
| ML-KEM-768 decapsulation | 12.00 µs |
| ML-DSA-65 key generation | 210.62 µs |
| ML-DSA-65 signing | 672.80 µs |
| ML-DSA-65 verification | 190.46 µs |
| P-256 ephemeral keypair | 59.04 µs |
| P-256 ECDH | 187.14 µs |
| P-256 ECDSA signing | 65.30 µs |
| P-256 ECDSA verification | 218.56 µs |
| AES-256-GCM encryption, 32 KiB | 27.55 µs |
| AES-256-GCM decryption, 32 KiB | 28.71 µs |
| Localhost authenticated session including TCP connect/bind | 13.51 ms |
| Localhost 1 MiB file transfer including session and disk persistence | 108.50 ms |

The classical baseline is RustCrypto P-256 0.14.0 with ECDH and deterministic ECDSA over the same short benchmark message. Operations and security models differ, so these algorithm-level timings are limited comparisons. Standard ML-KEM-768 public key size is 1,184 bytes and ciphertext size is 1,088 bytes. ML-DSA-65 public key is 1,952 bytes and signature is 3,309 bytes. P-256 uncompressed public point is 65 bytes, compressed point is 33 bytes, and fixed-width ECDSA signature is 64 bytes. Veil adds a 4-byte frame length, 8-byte sequence and 16-byte GCM tag per encrypted record, plus variable JSON byte-array expansion. At observed means, 32 KiB AES-GCM encryption achieved roughly 1.11 GiB/s and decryption 1.06 GiB/s. The 1 MiB benchmark achieved 9.22 MiB/s.

A separate 16 MiB localhost transfer between optimized independent CLI processes took 0.424 s (37.73 MiB/s). Windows peak working sets were 8,585,216 bytes (sender) and 8,421,376 bytes (receiver), sampled every 20 ms. The source and destination were compared byte-for-byte. This single-run observation includes process startup and session establishment and measures resident working set. Raw data are in [memory.json](../benchmarks/memory.json).

## Reproduce

Run `scripts/benchmark.ps1` to obtain Criterion results and export CSV. For the Windows working-set experiment, build the release CLI, create two separate keyring profiles and run `python scripts/measure_memory.py target/x86_64-pc-windows-msvc/release/veil-cli.exe alice bob`. On an implicit target build use `target/release/veil-cli.exe`. Repeat on an otherwise idle machine. Larger files and physical LAN remain future evaluation targets.
