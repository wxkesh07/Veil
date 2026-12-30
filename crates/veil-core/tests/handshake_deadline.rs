use veil_core::{Connection, HANDSHAKE_TIMEOUT};

#[tokio::test(start_paused = true)]
async fn stalled_handshakes_expire() {
    let identity = veil_crypto::identity(&veil_crypto::new_seed().unwrap());
    let (initiator, held_open) = tokio::io::duplex(4096);
    let (responder, also_held_open) = tokio::io::duplex(4096);
    let initiate = Connection::initiate(initiator, &identity, [0; 32]);
    let respond = Connection::respond(responder, &identity, [0; 32]);
    let (a, b) = tokio::join!(initiate, respond);
    assert!(a.err().unwrap().to_string().contains("handshake timed out"));
    assert!(b.err().unwrap().to_string().contains("handshake timed out"));
    assert_eq!(HANDSHAKE_TIMEOUT.as_secs(), 20);
    drop((held_open, also_held_open));
}
