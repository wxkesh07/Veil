#![forbid(unsafe_code)]
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use veil_crypto as crypto;
use zeroize::Zeroizing;

const DOMAIN: &[u8] = b"Veil/v1/handshake";
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hello {
    pub version: u8,
    pub initiator: Vec<u8>,
    pub responder: [u8; 32],
    pub kem: Vec<u8>,
    pub signature: Vec<u8>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reply {
    pub responder: Vec<u8>,
    pub ciphertext: Vec<u8>,
    pub signature: Vec<u8>,
}
fn hello_data(h: &Hello) -> Result<Vec<u8>> {
    let mut bytes = DOMAIN.to_vec();
    bytes.extend(serde_json::to_vec(&(
        h.version,
        &h.initiator,
        h.responder,
        &h.kem,
    ))?);
    Ok(bytes)
}
fn transcript(h: &Hello, r: &Reply) -> Result<Vec<u8>> {
    let mut bytes = hello_data(h)?;
    bytes.extend(serde_json::to_vec(&(
        &h.signature,
        &r.responder,
        &r.ciphertext,
    ))?);
    Ok(bytes)
}
pub struct Pending {
    dk: crypto::KemSecret,
    hello: Hello,
}
impl Pending {
    pub fn start(identity: &crypto::Identity, peer: [u8; 32]) -> Result<(Self, Vec<u8>)> {
        let (dk, kem) = crypto::ephemeral();
        let mut hello = Hello {
            version: 1,
            initiator: crypto::public(identity),
            responder: peer,
            kem,
            signature: vec![],
        };
        hello.signature = crypto::sign(identity, &hello_data(&hello)?);
        let bytes = serde_json::to_vec(&hello)?;
        Ok((Self { dk, hello }, bytes))
    }
    pub fn finish(self, bytes: &[u8]) -> Result<Session> {
        let reply: Reply = serde_json::from_slice(bytes)?;
        ensure!(
            crypto::fingerprint(&reply.responder) == self.hello.responder,
            "untrusted responder"
        );
        let data = transcript(&self.hello, &reply)?;
        crypto::verify(&reply.responder, &data, &reply.signature)?;
        let shared = crypto::decapsulate(&self.dk, &reply.ciphertext)?;
        Session::new(shared.as_ref(), &data, true)
    }
}
pub fn respond(
    identity: &crypto::Identity,
    peer: [u8; 32],
    bytes: &[u8],
) -> Result<(Session, Vec<u8>)> {
    let h: Hello = serde_json::from_slice(bytes)?;
    ensure!(h.version == 1, "unsupported version");
    ensure!(
        crypto::fingerprint(&h.initiator) == peer,
        "untrusted initiator"
    );
    let public = crypto::public(identity);
    ensure!(
        crypto::fingerprint(&public) == h.responder,
        "wrong recipient"
    );
    crypto::verify(&h.initiator, &hello_data(&h)?, &h.signature)?;
    let (ciphertext, secret) = crypto::encapsulate(&h.kem)?;
    let mut reply = Reply {
        responder: public,
        ciphertext,
        signature: vec![],
    };
    let data = transcript(&h, &reply)?;
    reply.signature = crypto::sign(identity, &data);
    Ok((
        Session::new(secret.as_ref(), &data, false)?,
        serde_json::to_vec(&reply)?,
    ))
}
pub struct Session {
    send: Zeroizing<[u8; 32]>,
    recv: Zeroizing<[u8; 32]>,
    tx: u64,
    rx: u64,
    failed: bool,
}
impl Session {
    fn new(secret: &[u8], transcript: &[u8], initiator: bool) -> Result<Self> {
        let a = crypto::derive(secret, transcript, b"veil/v1/initiator-to-responder")?;
        let b = crypto::derive(secret, transcript, b"veil/v1/responder-to-initiator")?;
        let (send, recv) = if initiator { (a, b) } else { (b, a) };
        Ok(Self {
            send,
            recv,
            tx: 0,
            rx: 0,
            failed: false,
        })
    }
    pub fn seal(&mut self, plaintext: &[u8]) -> Result<Vec<u8>> {
        ensure!(!self.failed && self.tx < (1 << 32), "session exhausted");
        let mut record = self.tx.to_be_bytes().to_vec();
        record.extend(crypto::seal(&self.send, self.tx, plaintext)?);
        self.tx += 1;
        Ok(record)
    }
    pub fn open(&mut self, record: &[u8]) -> Result<Vec<u8>> {
        ensure!(!self.failed && self.rx < (1 << 32), "session exhausted");
        self.failed = true;
        ensure!(
            record.len() >= 24 && record[..8] == self.rx.to_be_bytes(),
            "unexpected sequence"
        );
        let data = crypto::open(&self.recv, self.rx, &record[8..])?;
        self.rx += 1;
        self.failed = false;
        Ok(data)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn authenticated_replay_and_pin() {
        let a = crypto::identity(&crypto::new_seed().unwrap());
        let b = crypto::identity(&crypto::new_seed().unwrap());
        let (pending, hello) =
            Pending::start(&a, crypto::fingerprint(&crypto::public(&b))).unwrap();
        assert!(respond(&b, [0; 32], &hello).is_err());
        let (mut bs, reply) =
            respond(&b, crypto::fingerprint(&crypto::public(&a)), &hello).unwrap();
        let mut asess = pending.finish(&reply).unwrap();
        let msg = asess.seal(b"secret").unwrap();
        assert_eq!(bs.open(&msg).unwrap(), b"secret");
        assert!(bs.open(&msg).is_err());
        assert!(bs.open(&asess.seal(b"next").unwrap()).is_err());
    }
}
