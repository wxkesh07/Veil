# Structured developer security review
The experimental protocol has no independent professional audit.

| Severity | Observation | Status |
| --- | --- | --- |
| MEDIUM | Experimental handshake composition lacks independent review and formal proof | Open |
| MEDIUM | Concurrent first-time keyring creation of same profile has no cross-process lock | Open |
| MEDIUM | Remote peer can deny service to single-exchange listener | Bounded frames and deadlines mitigate; residual open |
| LOW | Abrupt process death can leave partial temporary file | Open |
| LOW | Addresses, timing and size metadata exposed | Open |
| INFO | Signed transcript binds both identity pins, ephemeral KEM key and ciphertext | Implemented |
| INFO | Directional HKDF keys, monotonic sequence number, terminal auth failure | Implemented |
| INFO | Filename whitelist, size limit, authenticated metadata, ordered chunks, digest and no-clobber persistence | Implemented |
| INFO | No unsafe Rust in core source; private keys never exposed via frontend IPC | Implemented |

Core initial Cargo Audit passed (110 dependencies). Adding P-256 0.13 for the classical baseline introduced RUSTSEC-2026-0387, timing variability in crypto-bigint 0.5.5. Updated to p256 0.14.0 and crypto-bigint 0.7.12; reran tests, benchmarks and final core Cargo Audit (198 dependencies), which passed. Final Cargo Deny advisories, bans, licenses and sources passed, with duplicate-version and unused license allowance warnings. Desktop Cargo Audit passed (448 deps) and frontend production audit reported no known vulnerabilities. No confirmed unresolved critical or high-severity finding was identified within this limited review. Linux sanitizer-backed fuzzing passed 2,174,106 executions in 31 seconds. Independent audit and longer campaigns remain limitations.
