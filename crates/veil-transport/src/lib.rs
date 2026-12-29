#![forbid(unsafe_code)]
use anyhow::{Result, ensure};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    time::{Duration, timeout},
};
pub const MAX_FRAME: usize = 262144;
const DEADLINE: Duration = Duration::from_secs(120);
pub async fn read(stream: &mut (impl AsyncReadExt + Unpin)) -> Result<Vec<u8>> {
    let size = timeout(DEADLINE, stream.read_u32()).await?? as usize;
    ensure!((1..=MAX_FRAME).contains(&size), "invalid frame length");
    let mut bytes = vec![0; size];
    timeout(DEADLINE, stream.read_exact(&mut bytes)).await??;
    Ok(bytes)
}
pub async fn write(stream: &mut (impl AsyncWriteExt + Unpin), bytes: &[u8]) -> Result<()> {
    ensure!(
        (1..=MAX_FRAME).contains(&bytes.len()),
        "invalid frame length"
    );
    timeout(DEADLINE, stream.write_u32(bytes.len() as u32)).await??;
    timeout(DEADLINE, stream.write_all(bytes)).await??;
    Ok(())
}
