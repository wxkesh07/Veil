use veil_crypto as crypto;
use veil_protocol::{Hello, Pending, respond};
#[test]
fn downgrade_malformed_impersonation_and_tamper() {
    let a = crypto::identity(&crypto::new_seed().unwrap());
    let b = crypto::identity(&crypto::new_seed().unwrap());
    let outsider = crypto::identity(&crypto::new_seed().unwrap());
    let ap = crypto::fingerprint(&crypto::public(&a));
    let bp = crypto::fingerprint(&crypto::public(&b));
    let (pending, hello) = Pending::start(&a, bp).unwrap();
    assert!(respond(&b, ap, b"{bad").is_err());
    assert!(respond(&outsider, ap, &hello).is_err());
    let mut downgraded: Hello = serde_json::from_slice(&hello).unwrap();
    downgraded.version = 0;
    assert!(respond(&b, ap, &serde_json::to_vec(&downgraded).unwrap()).is_err());
    downgraded.version = 1;
    downgraded.signature[0] ^= 1;
    assert!(respond(&b, ap, &serde_json::to_vec(&downgraded).unwrap()).is_err());
    let (mut server, reply) = respond(&b, ap, &hello).unwrap();
    let mut client = pending.finish(&reply).unwrap();
    let mut record = client.seal(b"message").unwrap();
    record[24] ^= 1;
    assert!(server.open(&record).is_err());
    assert!(server.open(&client.seal(b"next").unwrap()).is_err());
}
