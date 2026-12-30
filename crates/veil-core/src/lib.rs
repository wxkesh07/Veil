#![forbid(unsafe_code)]
pub mod verification;
use anyhow::{Result, ensure};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::{
    net::{TcpListener, TcpStream},
    time::{Duration, timeout},
};
pub use veil_crypto::Identity;
use veil_protocol::{Pending, Session, respond};
pub use veil_storage::load_or_create;
pub use veil_transfer::Packet;
use veil_transfer::{CHUNK_SIZE, MAX_FILE, validate_name};
use veil_transport::{read, write};
pub fn fingerprint(id: &Identity) -> String {
    hex::encode(veil_crypto::fingerprint(&veil_crypto::public(id)))
}
pub fn parse_pin(pin: &str) -> Result<[u8; 32]> {
    hex::decode(pin)?
        .try_into()
        .map_err(|_| anyhow::anyhow!("fingerprint must be 64 hex characters"))
}
pub const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(20);

pub fn file_receipt(digest: &[u8; 32]) -> String {
    format!("file verified:{}", hex::encode(digest))
}

pub fn check_receipt(packet: Packet, digest: Option<&[u8; 32]>) -> Result<()> {
    let expected = digest
        .map(file_receipt)
        .unwrap_or_else(|| "received".into());
    ensure!(
        matches!(packet, Packet::Message(ref message) if *message == expected),
        "unexpected peer receipt"
    );
    Ok(())
}

pub struct Connection<S = TcpStream> {
    stream: S,
    session: Session,
}
impl Connection {
    pub fn addresses(&self) -> Result<(std::net::SocketAddr, std::net::SocketAddr)> {
        Ok((self.stream.local_addr()?, self.stream.peer_addr()?))
    }
    pub async fn connect(addr: &str, id: &Identity, peer: [u8; 32]) -> Result<Self> {
        let stream = timeout(Duration::from_secs(15), TcpStream::connect(addr)).await??;
        Self::initiate(stream, id, peer).await
    }
    pub async fn accept(listener: &TcpListener, id: &Identity, peer: [u8; 32]) -> Result<Self> {
        let (stream, _) = listener.accept().await?;
        Self::respond(stream, id, peer).await
    }
}
impl<S: AsyncReadExt + AsyncWriteExt + Unpin> Connection<S> {
    pub async fn initiate(mut stream: S, id: &Identity, peer: [u8; 32]) -> Result<Self> {
        timeout(HANDSHAKE_TIMEOUT, async move {
            let (pending, hello) = Pending::start(id, peer)?;
            write(&mut stream, &hello).await?;
            let reply = read(&mut stream).await?;
            let session = pending.finish(&reply)?;
            let mut connection = Self { stream, session };
            connection.send_raw(b"initiator confirmation").await?;
            ensure!(
                connection.receive_raw().await? == b"responder confirmation",
                "invalid confirmation"
            );
            Ok(connection)
        })
        .await
        .map_err(|_| anyhow::anyhow!("handshake timed out"))?
    }
    pub async fn respond(mut stream: S, id: &Identity, peer: [u8; 32]) -> Result<Self> {
        timeout(HANDSHAKE_TIMEOUT, async move {
            let hello = read(&mut stream).await?;
            let (session, reply) = respond(id, peer, &hello)?;
            write(&mut stream, &reply).await?;
            let mut connection = Self { stream, session };
            ensure!(
                connection.receive_raw().await? == b"initiator confirmation",
                "invalid confirmation"
            );
            connection.send_raw(b"responder confirmation").await?;
            Ok(connection)
        })
        .await
        .map_err(|_| anyhow::anyhow!("handshake timed out"))?
    }
    async fn send_raw(&mut self, bytes: &[u8]) -> Result<()> {
        let record = self.session.seal(bytes)?;
        write(&mut self.stream, &record).await
    }
    async fn receive_raw(&mut self) -> Result<Vec<u8>> {
        let record = read(&mut self.stream).await?;
        self.session.open(&record)
    }
    pub async fn send(&mut self, packet: &Packet) -> Result<()> {
        self.send_raw(&serde_json::to_vec(packet)?).await
    }
    pub async fn receive(&mut self) -> Result<Packet> {
        Ok(serde_json::from_slice(&self.receive_raw().await?)?)
    }
    pub async fn send_file(&mut self, path: &Path) -> Result<()> {
        self.send_file_with_progress(path, |_, _| {})
            .await
            .map(|_| ())
    }
    pub async fn send_file_with_progress(
        &mut self,
        path: &Path,
        mut progress: impl FnMut(u64, u64),
    ) -> Result<[u8; 32]> {
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or_else(|| anyhow::anyhow!("invalid file name"))?
            .to_owned();
        validate_name(&name)?;
        let mut file = tokio::fs::File::open(path).await?;
        let metadata = file.metadata().await?;
        let size = metadata.len();
        ensure!(
            metadata.is_file() && size <= MAX_FILE,
            "invalid file or size"
        );
        self.send(&Packet::Start { name, size }).await?;
        progress(0, size);
        let mut hash = Sha256::new();
        let mut remaining = size;
        let mut index = 0;
        while remaining > 0 {
            let mut data = vec![0; remaining.min(CHUNK_SIZE as u64) as usize];
            file.read_exact(&mut data).await?;
            hash.update(&data);
            remaining -= data.len() as u64;
            self.send(&Packet::Chunk { index, data }).await?;
            progress(size - remaining, size);
            index += 1;
        }
        let digest = hash.finalize().into();
        self.send(&Packet::End { digest }).await?;
        Ok(digest)
    }
    pub async fn receive_file(
        &mut self,
        directory: &Path,
        name: String,
        size: u64,
    ) -> Result<PathBuf> {
        self.receive_file_with_progress(directory, name, size, |_, _| {})
            .await
    }
    pub async fn receive_file_with_progress(
        &mut self,
        directory: &Path,
        name: String,
        size: u64,
        progress: impl FnMut(u64, u64),
    ) -> Result<PathBuf> {
        self.receive_file_with_digest(directory, name, size, progress)
            .await
            .map(|(path, _)| path)
    }
    pub async fn receive_file_with_digest(
        &mut self,
        directory: &Path,
        name: String,
        size: u64,
        mut progress: impl FnMut(u64, u64),
    ) -> Result<(PathBuf, [u8; 32])> {
        validate_name(&name)?;
        ensure!(size <= MAX_FILE, "file exceeds size limit");
        let temp = tempfile::NamedTempFile::new_in(directory)?;
        let mut file = tokio::fs::File::from_std(temp.reopen()?);
        let mut hash = Sha256::new();
        let mut remaining = size;
        let mut expected = 0;
        progress(0, size);
        loop {
            match self.receive().await? {
                Packet::Chunk { index, data } => {
                    ensure!(
                        index == expected
                            && data.len() == remaining.min(CHUNK_SIZE as u64) as usize
                            && !data.is_empty(),
                        "invalid chunk"
                    );
                    file.write_all(&data).await?;
                    hash.update(&data);
                    remaining -= data.len() as u64;
                    progress(size - remaining, size);
                    expected += 1;
                }
                Packet::End { digest } => {
                    ensure!(
                        remaining == 0 && <[u8; 32]>::from(hash.finalize()) == digest,
                        "file integrity check failed"
                    );
                    file.flush().await?;
                    file.sync_all().await?;
                    drop(file);
                    let target = directory.join(name);
                    temp.persist_noclobber(&target)?;
                    return Ok((target, digest));
                }
                Packet::Cancel => anyhow::bail!("transfer cancelled"),
                _ => anyhow::bail!("unexpected transfer packet"),
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn localhost_transfer() {
        let a = veil_crypto::identity(&veil_crypto::new_seed().unwrap());
        let b = veil_crypto::identity(&veil_crypto::new_seed().unwrap());
        let ap = parse_pin(&fingerprint(&a)).unwrap();
        let bp = parse_pin(&fingerprint(&b)).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        let source = tempfile::tempdir().unwrap();
        let dest = tempfile::tempdir().unwrap();
        let input = source.path().join("example.bin");
        let original = vec![42; CHUNK_SIZE * 3 + 117];
        std::fs::write(&input, &original).unwrap();
        let client = async {
            let mut conn = Connection::connect(&addr, &a, bp).await.unwrap();
            conn.send_file(&input).await.unwrap();
        };
        let server = async {
            let mut conn = Connection::accept(&listener, &b, ap).await.unwrap();
            let Packet::Start { name, size } = conn.receive().await.unwrap() else {
                panic!("expected file")
            };
            let path = conn.receive_file(dest.path(), name, size).await.unwrap();
            assert_eq!(std::fs::read(path).unwrap(), original);
        };
        tokio::join!(client, server);
    }
}
