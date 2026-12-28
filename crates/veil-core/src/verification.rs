use crate::{Connection, Packet};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Check {
    pub direction: String,
    pub bytes: usize,
    pub sha256: String,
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
pub async fn run(connection: &mut Connection, host: bool) -> Result<Vec<Check>> {
    let mut checks = Vec::new();
    for bytes in [0, 4096, 8 * 1024 * 1024] {
        for host_sends in [true, false] {
            if host == host_sends {
                send_case(connection, bytes).await?;
            } else {
                receive_case(connection, bytes).await?;
            }
            let data: Vec<u8> = (0..bytes).map(|i| (i % 251) as u8).collect();
            checks.push(Check {
                direction: if host_sends {
                    "host-to-join"
                } else {
                    "join-to-host"
                }
                .into(),
                bytes,
                sha256: hex::encode(Sha256::digest(data)),
            });
        }
    }
    connection
        .send(&Packet::Message("veil-verification-complete-v1".into()))
        .await?;
    let Packet::Message(receipt) = connection.receive().await? else {
        anyhow::bail!("Missing peer completion");
    };
    ensure!(
        receipt == "veil-verification-complete-v1",
        "Invalid peer completion"
    );
    Ok(checks)
}
