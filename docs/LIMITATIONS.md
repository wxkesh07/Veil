# Limitations
- Academic experimental protocol without independent cryptographic audit, formal verification, FIPS module validation, endpoint compromise protection, metadata privacy or demonstrated advanced side-channel resistance.
- Manual fingerprint verification is essential. Each CLI or desktop operation establishes a fresh session. No persistent conversation history, relay, offline delivery, multi-peer chat or identity revocation.
- Desktop peer confirmation and settings are session-local. OS keyring identity seeds persist. First-time identity creation is serialized within the current OS user profile by a cross-process file lock.
- File transfer uses bounded chunks, a 1 GiB limit, SHA-256 validation and no-clobber persistence. A process crash may leave an incomplete temporary file. User-selected output directories are trusted.
- Physical two-device LAN testing requires a second machine. Live cross-network and forced TURN verification remain pending.
- Selected NIST ACVP key generation, encapsulation, decapsulation and signature verification cases passed. Full algorithm validation and independent protocol interoperability remain outstanding.
- Local sanitizer fuzzing is blocked by missing Windows ASAN runtime and coverage-linker symbols. Ubuntu WSL lacks Rust/Clang. Linux CI completed the 30-second AddressSanitizer fuzz run successfully (2,174,106 executions). Longer campaigns remain future work.
- See [release gate](../reports/RELEASE_GATE.md) for verified and blocked requirements.
