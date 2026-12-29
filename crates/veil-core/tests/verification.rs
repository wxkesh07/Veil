use veil_core::{Connection, fingerprint, parse_pin, verification};
#[tokio::test]
async fn coordinated_reports_match() {
    let a = veil_crypto::identity(&veil_crypto::new_seed().unwrap());
    let b = veil_crypto::identity(&veil_crypto::new_seed().unwrap());
    let ap = parse_pin(&fingerprint(&a)).unwrap();
    let bp = parse_pin(&fingerprint(&b)).unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let host = async {
        let mut conn = Connection::accept(&listener, &a, bp).await.unwrap();
        verification::run(&mut conn, &a, bp, true).await.unwrap()
    };
    let join = async {
        let mut conn = Connection::connect(&address, &b, ap).await.unwrap();
        verification::run(&mut conn, &b, ap, false).await.unwrap()
    };
    let (left, right) = tokio::time::timeout(std::time::Duration::from_secs(600), async {
        tokio::join!(host, join)
    })
    .await
    .unwrap();
    assert_eq!(left.len(), 13);
    assert_eq!(
        serde_json::to_value(left).unwrap(),
        serde_json::to_value(right).unwrap()
    );
}
