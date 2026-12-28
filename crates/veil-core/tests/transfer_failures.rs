use sha2::{Digest, Sha256};
use tokio::net::TcpListener;
use veil_core::{Connection, Packet, fingerprint, parse_pin};

#[tokio::test]
async fn corrupt_interrupted_and_overwritten_files_are_rejected() {
    for mode in ["digest", "interrupt", "order", "overwrite", "cancel"] {
        let a = veil_crypto::identity(&veil_crypto::new_seed().unwrap());
        let b = veil_crypto::identity(&veil_crypto::new_seed().unwrap());
        let ap = parse_pin(&fingerprint(&a)).unwrap();
        let bp = parse_pin(&fingerprint(&b)).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        let dest = tempfile::tempdir().unwrap();
        let target = dest.path().join("demo.bin");
        if mode == "overwrite" {
            std::fs::write(&target, b"original").unwrap();
        }
        let client = async {
            let mut conn = Connection::connect(&addr, &a, bp).await.unwrap();
            conn.send(&Packet::Start {
                name: "demo.bin".into(),
                size: 3,
            })
            .await
            .unwrap();
            if mode == "cancel" {
                conn.send(&Packet::Cancel).await.unwrap();
                return;
            }
            if mode == "interrupt" {
                return;
            }
            conn.send(&Packet::Chunk {
                index: if mode == "order" { 1 } else { 0 },
                data: b"abc".to_vec(),
            })
            .await
            .unwrap();
            if mode == "order" {
                return;
            }
            let digest = if mode == "digest" {
                [0; 32]
            } else {
                Sha256::digest(b"abc").into()
            };
            conn.send(&Packet::End { digest }).await.unwrap();
        };
        let server = async {
            let mut conn = Connection::accept(&listener, &b, ap).await.unwrap();
            let Packet::Start { name, size } = conn.receive().await.unwrap() else {
                panic!("expected start")
            };
            assert!(conn.receive_file(dest.path(), name, size).await.is_err());
        };
        tokio::join!(client, server);
        if mode == "overwrite" {
            assert_eq!(std::fs::read(&target).unwrap(), b"original");
        } else {
            assert!(!target.exists());
        }
        assert_eq!(
            std::fs::read_dir(dest.path()).unwrap().count(),
            usize::from(mode == "overwrite")
        );
    }
}
