#![forbid(unsafe_code)]
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
pub const CHUNK_SIZE: usize = 32768;
pub const MAX_FILE: u64 = 1024 * 1024 * 1024;
#[derive(Serialize, Deserialize, Debug)]
pub enum Packet {
    Message(String),
    Start { name: String, size: u64 },
    Chunk { index: u64, data: Vec<u8> },
    End { digest: [u8; 32] },
    Cancel,
}
pub fn validate_name(name: &str) -> Result<()> {
    ensure!(
        !name.is_empty()
            && name.len() <= 128
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
            && !name.starts_with('.')
            && !name.ends_with('.'),
        "unsafe file name"
    );
    let stem = name.split('.').next().unwrap_or("").to_ascii_uppercase();
    ensure!(
        !matches!(
            stem.as_str(),
            "CON"
                | "PRN"
                | "AUX"
                | "NUL"
                | "COM1"
                | "COM2"
                | "COM3"
                | "COM4"
                | "COM5"
                | "COM6"
                | "COM7"
                | "COM8"
                | "COM9"
                | "LPT1"
                | "LPT2"
                | "LPT3"
                | "LPT4"
                | "LPT5"
                | "LPT6"
                | "LPT7"
                | "LPT8"
                | "LPT9"
        ),
        "reserved file name"
    );
    Ok(())
}
#[test]
fn traversal() {
    assert!(validate_name("../evil").is_err());
    assert!(validate_name("CON.txt").is_err());
    assert!(validate_name("demo.txt").is_ok());
}
