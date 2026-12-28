use ml_dsa::{MlDsa65, Signature, VerifyingKey};
use ml_kem::ml_kem_768::EncapsulationKey;
use ml_kem::{kem::KeyExport, ml_kem_768::DecapsulationKey};
use serde_json::Value;

fn bytes(vector: &Value, field: &str) -> Vec<u8> {
    hex::decode(vector[field].as_str().unwrap()).unwrap()
}

#[test]
fn nist_acvp_ml_kem_768_keygen() {
    let vector: Value =
        serde_json::from_str(include_str!("fixtures/ML-KEM-keyGen-FIPS203.json")).unwrap();
    let mut seed = bytes(&vector, "d");
    seed.extend(bytes(&vector, "z"));
    let key = DecapsulationKey::from_seed(seed.as_slice().try_into().unwrap());
    assert_eq!(
        key.encapsulation_key().to_bytes().as_slice(),
        bytes(&vector, "ek")
    );
}

#[test]
fn nist_acvp_ml_dsa_65_keygen() {
    let vector: Value =
        serde_json::from_str(include_str!("fixtures/ML-DSA-keyGen-FIPS204.json")).unwrap();
    let key = veil_crypto::identity(bytes(&vector, "seed").as_slice().try_into().unwrap());
    assert_eq!(veil_crypto::public(&key), bytes(&vector, "pk"));
}

#[test]
fn nist_acvp_ml_kem_768_encapsulation_and_decapsulation() {
    let vector: Value =
        serde_json::from_str(include_str!("fixtures/ML-KEM-encapDecap-FIPS203.json")).unwrap();
    let public =
        EncapsulationKey::new(&bytes(&vector, "ek").as_slice().try_into().unwrap()).unwrap();
    // ACVP supplies explicit randomness for known-answer testing only.
    let (ciphertext, key) =
        public.encapsulate_deterministic(&bytes(&vector, "m").as_slice().try_into().unwrap());
    assert_eq!(ciphertext.as_slice(), bytes(&vector, "c"));
    assert_eq!(key.as_slice(), bytes(&vector, "k"));
    // ACVP supplies the expanded test key; production uses ephemeral seed-backed keys.
    #[allow(deprecated)]
    let secret =
        DecapsulationKey::from_expanded(&bytes(&vector, "dk").as_slice().try_into().unwrap())
            .unwrap();
    assert_eq!(
        veil_crypto::decapsulate(&secret, &ciphertext)
            .unwrap()
            .as_ref(),
        bytes(&vector, "k")
    );
}

#[test]
fn nist_acvp_ml_dsa_65_signature_verification() {
    let vectors: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/ML-DSA-sigVer-FIPS204.json")).unwrap();
    for vector in vectors {
        let public = bytes(&vector, "pk");
        let message = bytes(&vector, "message");
        let signature = bytes(&vector, "signature");
        let context = bytes(&vector, "context");
        let key = VerifyingKey::<MlDsa65>::decode(&public.as_slice().try_into().unwrap());
        let actual = Signature::<MlDsa65>::try_from(signature.as_slice())
            .is_ok_and(|sig| key.verify_with_context(&message, &context, &sig));
        assert_eq!(actual, vector["testPassed"].as_bool().unwrap());
        if context.is_empty() {
            assert_eq!(
                veil_crypto::verify(&public, &message, &signature).is_ok(),
                actual
            );
        }
    }
}
