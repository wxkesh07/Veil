use crate::{Connection, Identity, Packet};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::net::SocketAddr;
use tokio::net::TcpListener;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Check {
    pub kind: String,
    pub direction: String,
    pub bytes: usize,
    pub sha256: Option<String>,
    pub evidence: String,
}

async fn expect_message(connection: &mut Connection, expected: &str) -> Result<()> {
    let Packet::Message(message) = connection.receive().await? else {
        anyhow::bail!("Expected verification message");
    };
    ensure!(message == expected, "Unexpected verification message");
    Ok(())
}

// A fresh listener uses the same local IP as the authenticated control session.
// The sender uses the observed peer IP and only accepts a port from the control session.
async fn probe(
    control: &mut Connection,
    identity: &Identity,
    pin: [u8; 32],
    sending: bool,
    interrupted: bool,
) -> Result<()> {
    let (local, peer) = control.addresses()?;
    let receipt = if interrupted {
        "partial-transfer-cleaned"
    } else {
        "wrong-recipient-rejected"
    };
    if sending {
        let Packet::Message(port) = control.receive().await? else {
            anyhow::bail!("Missing probe port");
        };
        let port: u16 = port.parse()?;
        ensure!(port != 0, "Invalid probe port");
        let address = SocketAddr::new(peer.ip(), port).to_string();
        if interrupted {
            let mut connection = Connection::connect(&address, identity, pin).await?;
            let size = veil_transfer::CHUNK_SIZE;
            connection
                .send(&Packet::Start {
                    name: "interrupted.bin".into(),
                    size: (size * 2) as u64,
                })
                .await?;
            connection
                .send(&Packet::Chunk {
                    index: 0,
                    data: vec![42; size],
                })
                .await?;
            drop(connection);
        } else {
            let mut wrong = pin;
            wrong[0] ^= 1;
            ensure!(
                Connection::connect(&address, identity, wrong)
                    .await
                    .is_err(),
                "Wrong fingerprint accepted"
            );
        }
        expect_message(control, receipt).await?;
    } else {
        let listener = TcpListener::bind(SocketAddr::new(local.ip(), 0)).await?;
        control
            .send(&Packet::Message(listener.local_addr()?.port().to_string()))
            .await?;
        let accepted = Connection::accept(&listener, identity, pin).await;
        if interrupted {
            let mut connection = accepted?;
            let Packet::Start { name, size } = connection.receive().await? else {
                anyhow::bail!("Missing interrupted transfer metadata")
            };
            ensure!(
                name == "interrupted.bin" && size == (veil_transfer::CHUNK_SIZE * 2) as u64,
                "Unexpected interrupted transfer"
            );
            let directory = tempfile::tempdir()?;
            let mut partial = 0;
            let result = connection
                .receive_file_with_progress(directory.path(), name, size, |bytes, _| {
                    partial = bytes
                })
                .await;
            ensure!(
                result.is_err() && partial == veil_transfer::CHUNK_SIZE as u64,
                "Expected partial transfer before disconnect"
            );
            ensure!(
                std::fs::read_dir(directory.path())?.next().is_none(),
                "Interrupted transfer left a file"
            );
        } else {
            let error = accepted
                .err()
                .ok_or_else(|| anyhow::anyhow!("Wrong fingerprint accepted"))?;
            ensure!(
                error.to_string() == "wrong recipient",
                "Expected explicit wrong recipient rejection"
            );
        }
        control.send(&Packet::Message(receipt.into())).await?;
    }
    Ok(())
}

async fn send_case(connection: &mut Connection, bytes: usize) -> Result<()> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("verification.bin");
    let data: Vec<u8> = (0..bytes).map(|i| (i % 251) as u8).collect();
    tokio::fs::write(&path, &data).await?;
    connection.send_file(&path).await?;
    let Packet::Message(receipt) = connection.receive().await? else {
        anyhow::bail!("Expected verification receipt");
    };
    ensure!(
        receipt == hex::encode(Sha256::digest(&data)),
        "Peer hash mismatch"
    );
    Ok(())
}

async fn receive_case(connection: &mut Connection, bytes: usize) -> Result<()> {
    let Packet::Start { name, size } = connection.receive().await? else {
        anyhow::bail!("Expected verification file");
    };
    ensure!(
        name == "verification.bin" && size == bytes as u64,
        "Unexpected test metadata"
    );
    let directory = tempfile::tempdir()?;
    let path = connection
        .receive_file(directory.path(), name, size)
        .await?;
    let actual = tokio::fs::read(path).await?;
    let expected: Vec<u8> = (0..bytes).map(|i| (i % 251) as u8).collect();
    ensure!(actual == expected, "Verification content mismatch");
    connection
        .send(&Packet::Message(hex::encode(Sha256::digest(&actual))))
        .await
}

/// Both peers independently verify the same fixed suite over an authenticated session.
pub async fn run(
    connection: &mut Connection,
    identity: &Identity,
    pin: [u8; 32],
    host: bool,
) -> Result<Vec<Check>> {
    let mut checks = Vec::new();
    for host_sends in [true, false] {
        if host == host_sends {
            connection
                .send(&Packet::Message("verification-message".into()))
                .await?;
            expect_message(connection, "message-received").await?;
        } else {
            expect_message(connection, "verification-message").await?;
            connection
                .send(&Packet::Message("message-received".into()))
                .await?;
        }
        checks.push(Check {
            kind: "message".into(),
            direction: direction(host_sends),
            bytes: 0,
            sha256: None,
            evidence: "Authenticated message receipt".into(),
        });
    }
    for bytes in [0, 4096, 64 * 1024 * 1024] {
        for host_sends in [true, false] {
            if host == host_sends {
                send_case(connection, bytes).await?;
            } else {
                receive_case(connection, bytes).await?;
            }
            let data: Vec<u8> = (0..bytes).map(|i| (i % 251) as u8).collect();
            checks.push(Check {
                kind: "file".into(),
                direction: direction(host_sends),
                bytes,
                sha256: Some(hex::encode(Sha256::digest(data))),
                evidence: "Received content and SHA-256 match".into(),
            });
        }
    }
    for interrupted in [false, true] {
        for host_sends in [true, false] {
            probe(connection, identity, pin, host == host_sends, interrupted).await?;
            checks.push(Check {
                kind:if interrupted {"interrupted-transfer"}else{"wrong-fingerprint"}.into(),
                direction:direction(host_sends),
                bytes:if interrupted {veil_transfer::CHUNK_SIZE}else{0},
                sha256:None,
                evidence:if interrupted {"Partial chunk received, connection interrupted, no output or temporary file remains"}else{"Receiver explicitly rejected the wrong recipient fingerprint"}.into(),
            });
        }
    }
    let (local, _) = connection.addresses()?;
    let idle = TcpListener::bind(SocketAddr::new(local.ip(), 0)).await?;
    let listener_address = idle.local_addr()?;
    ensure!(
        tokio::time::timeout(std::time::Duration::from_millis(100), idle.accept())
            .await
            .is_err(),
        "Idle listener received unexpected connection"
    );
    drop(idle);
    let rebound = TcpListener::bind(listener_address).await?;
    drop(rebound);
    connection
        .send(&Packet::Message("idle-listener-cancelled".into()))
        .await?;
    expect_message(connection, "idle-listener-cancelled").await?;
    checks.push(Check {
        kind: "idle-listener-cancellation".into(),
        direction: "both-devices".into(),
        bytes: 0,
        sha256: None,
        evidence: "Both peers cancelled an idle listener and rebound its port".into(),
    });
    connection
        .send(&Packet::Message("veil-verification-complete-v2".into()))
        .await?;
    let Packet::Message(receipt) = connection.receive().await? else {
        anyhow::bail!("Missing peer completion");
    };
    ensure!(
        receipt == "veil-verification-complete-v2",
        "Invalid peer completion"
    );
    Ok(checks)
}

fn direction(host_sends: bool) -> String {
    if host_sends {
        "host-to-join"
    } else {
        "join-to-host"
    }
    .into()
}
