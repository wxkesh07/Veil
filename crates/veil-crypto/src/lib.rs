#![forbid(unsafe_code)]
use aes_gcm::{
    Aes256Gcm, KeyInit,
    aead::{Aead, Payload},
};
use anyhow::{Result, anyhow};
use hkdf::Hkdf;
use ml_dsa::{
    Keypair, MlDsa65, Signature, SigningKey, VerifyingKey,
    signature::{Signer, Verifier},
};
use ml_kem::{
    MlKem768,
    kem::{Decapsulate, Encapsulate, Kem, KeyExport},
    ml_kem_768::{Ciphertext, DecapsulationKey, EncapsulationKey},
};
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

pub type Identity = SigningKey<MlDsa65>;
pub type KemSecret = DecapsulationKey;
pub fn identity(seed: &[u8; 32]) -> Identity {
    Identity::from_seed(&(*seed).into())
}
pub fn new_seed() -> Result<Zeroizing<[u8; 32]>> {
    let mut seed = Zeroizing::new([0; 32]);
    getrandom::fill(seed.as_mut()).map_err(|e| anyhow!("OS randomness failed: {e}"))?;
    Ok(seed)
}
pub fn public(identity: &Identity) -> Vec<u8> {
    identity.verifying_key().encode().to_vec()
}
pub fn fingerprint(public: &[u8]) -> [u8; 32] {
    Sha256::digest(public).into()
}
pub fn sign(identity: &Identity, data: &[u8]) -> Vec<u8> {
    let sig: Signature<MlDsa65> = identity.sign(data);
    sig.encode().to_vec()
}
pub fn verify(public: &[u8], data: &[u8], sig: &[u8]) -> Result<()> {
    let key = VerifyingKey::<MlDsa65>::decode(
        &public
            .try_into()
            .map_err(|_| anyhow!("invalid public key length"))?,
    );
    let signature =
        Signature::<MlDsa65>::try_from(sig).map_err(|_| anyhow!("invalid signature encoding"))?;
    key.verify(data, &signature)
        .map_err(|_| anyhow!("signature verification failed"))
}
pub fn ephemeral() -> (DecapsulationKey, Vec<u8>) {
    let (dk, ek) = MlKem768::generate_keypair();
    (dk, ek.to_bytes().to_vec())
}
pub fn encapsulate(public: &[u8]) -> Result<(Vec<u8>, Zeroizing<[u8; 32]>)> {
    let ek = EncapsulationKey::new(
        &public
            .try_into()
            .map_err(|_| anyhow!("invalid KEM public key length"))?,
    )
    .map_err(|_| anyhow!("invalid KEM public key"))?;
    let (ct, secret) = ek.encapsulate();
    Ok((ct.to_vec(), Zeroizing::new(secret.into())))
}
pub fn decapsulate(dk: &DecapsulationKey, ciphertext: &[u8]) -> Result<Zeroizing<[u8; 32]>> {
    let ct: Ciphertext = ciphertext
        .try_into()
        .map_err(|_| anyhow!("invalid KEM ciphertext length"))?;
    Ok(Zeroizing::new(dk.decapsulate(&ct).into()))
}
pub fn derive(secret: &[u8], transcript: &[u8], label: &[u8]) -> Result<Zeroizing<[u8; 32]>> {
    let hk = Hkdf::<Sha256>::new(Some(&fingerprint(transcript)), secret);
    let mut key = Zeroizing::new([0; 32]);
    hk.expand(label, key.as_mut())
        .map_err(|_| anyhow!("key derivation failed"))?;
    Ok(key)
}
fn nonce(seq: u64) -> [u8; 12] {
    let mut nonce = [0; 12];
    nonce[4..].copy_from_slice(&seq.to_be_bytes());
    nonce
}
pub fn seal(key: &[u8; 32], seq: u64, plaintext: &[u8]) -> Result<Vec<u8>> {
    Aes256Gcm::new(key.into())
        .encrypt(
            &nonce(seq).into(),
            Payload {
                msg: plaintext,
                aad: &seq.to_be_bytes(),
            },
        )
        .map_err(|_| anyhow!("encryption failed"))
}
pub fn open(key: &[u8; 32], seq: u64, ciphertext: &[u8]) -> Result<Vec<u8>> {
    Aes256Gcm::new(key.into())
        .decrypt(
            &nonce(seq).into(),
            Payload {
                msg: ciphertext,
                aad: &seq.to_be_bytes(),
            },
        )
        .map_err(|_| anyhow!("authentication failed"))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn primitives() {
        let id = identity(&new_seed().unwrap());
        let sig = sign(&id, b"test");
        assert!(verify(&public(&id), b"test", &sig).is_ok());
        assert!(verify(&public(&id), b"modified", &sig).is_err());
        let (dk, pk) = ephemeral();
        let (ct, a) = encapsulate(&pk).unwrap();
        let b = decapsulate(&dk, &ct).unwrap();
        assert_eq!(*a, *b);
        let key = derive(a.as_ref(), b"transcript", b"direction").unwrap();
        let mut ct = seal(&key, 0, b"hello").unwrap();
        assert_eq!(open(&key, 0, &ct).unwrap(), b"hello");
        ct[0] ^= 1;
        assert!(open(&key, 0, &ct).is_err());
    }
}
