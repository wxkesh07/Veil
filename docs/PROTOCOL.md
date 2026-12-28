# Experimental Veil v1
Both identities are ML-DSA-65 public keys pinned out of band using SHA-256 fingerprints. The initiator generates a fresh ML-KEM-768 key and a signed hello binding protocol version, both expected identities and ephemeral KEM public key. The responder verifies the pinned initiator, encapsulates, and signs the entire hello and ciphertext. The initiator verifies the pinned responder before decapsulation. HKDF-SHA-256 uses a transcript hash as salt and distinct direction labels. AES-256-GCM records use a 96-bit nonce formed from a zero prefix and monotonically increasing 64-bit sequence; the 8-byte record sequence is AAD. Each direction starts at zero under distinct keys. Receivers require exactly the next sequence and terminate on authentication errors. Encrypted confirmation establishes shared-key possession before application records. TCP frames have a big-endian u32 length and strict size cap.
Forward secrecy is intended against later signing-key compromise assuming ephemeral KEM secrets are erased, the algorithms remain secure, and endpoints were uncompromised at establishment. The composition has no independent audit or formal proof.

```mermaid
sequenceDiagram
    participant I as Initiator
    participant R as Responder
    I->>R: v1, I pubkey, R fingerprint, ephemeral ML-KEM key, signature
    Note over R: Verify I pin and signature; encapsulate
    R->>I: R pubkey, ML-KEM ciphertext, transcript signature
    Note over I: Verify R pin and signature; decapsulate
    I->>R: AEAD key confirmation (seq 0)
    R->>I: AEAD key confirmation (seq 0)
    I->>R: AEAD application record (seq 1)
    R->>I: AEAD receipt (seq 1)
```

Handshake messages and application packet structures use UTF-8 JSON in bounded frames. Cryptographic binary fields are byte arrays. The wire record is an 8-byte sequence number followed by AES-GCM ciphertext and its 16-byte tag. The sequence is authenticated as associated data. Direction-specific keys use distinct HKDF labels, and the handshake uses a domain prefix. Connections are single exchanges in the CLI/desktop MVP.
