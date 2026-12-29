use veil_core::{Connection, Packet, fingerprint, parse_pin};

#[tokio::test]
async fn authenticated_transfer_over_duplex_stream() {
    let sender = veil_crypto::identity(&veil_crypto::new_seed().unwrap());
    let receiver = veil_crypto::identity(&veil_crypto::new_seed().unwrap());
    let sender_pin = parse_pin(&fingerprint(&sender)).unwrap();
    let receiver_pin = parse_pin(&fingerprint(&receiver)).unwrap();
    let source = tempfile::tempdir().unwrap();
    let destination = tempfile::tempdir().unwrap();
    let path = source.path().join("rtc.bin");
    let content = vec![0x5a; 200_000];
    tokio::fs::write(&path, &content).await.unwrap();
    let (a, b) = tokio::io::duplex(16 * 1024);
    let send = async {
        let mut conn = Connection::initiate(a, &sender, receiver_pin)
            .await
            .unwrap();
        conn.send(&Packet::Message("RTC bridge".into()))
            .await
            .unwrap();
        conn.send_file(&path).await.unwrap();
        assert!(
            matches!(conn.receive().await.unwrap(), Packet::Message(value) if value == "verified")
        );
    };
    let receive = async {
        let mut conn = Connection::respond(b, &receiver, sender_pin).await.unwrap();
        assert!(
            matches!(conn.receive().await.unwrap(), Packet::Message(value) if value == "RTC bridge")
        );
        let Packet::Start { name, size } = conn.receive().await.unwrap() else {
            panic!("missing file header")
        };
        let file = conn
            .receive_file(destination.path(), name, size)
            .await
            .unwrap();
        assert_eq!(tokio::fs::read(file).await.unwrap(), content);
        conn.send(&Packet::Message("verified".into()))
            .await
            .unwrap();
    };
    tokio::time::timeout(std::time::Duration::from_secs(30), async {
        tokio::join!(send, receive)
    })
    .await
    .unwrap();
}
