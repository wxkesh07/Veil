# Cryptography
RustCrypto ML-KEM-768 and ML-DSA-65 implement the standardized algorithms. AES-256-GCM protects records; HKDF-SHA-256 derives independent direction keys. OS entropy generates fresh seeds. Secret types and zeroize are used where available. A library implementation of a standard does not imply FIPS module validation.
References: https://csrc.nist.gov/pubs/fips/203/final, https://csrc.nist.gov/pubs/fips/204/final, https://www.rfc-editor.org/rfc/rfc5869, https://docs.rs/ml-kem/0.3.8, https://docs.rs/ml-dsa/0.1.3.
