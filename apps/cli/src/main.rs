use anyhow::{Result, ensure};
use tokio::net::TcpListener;
use veil_core::{
    Connection, Packet, check_receipt, file_receipt, fingerprint, load_or_create, parse_pin,
};
#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    ensure!(
        args.len() >= 3,
        "usage: veil-cli identity PROFILE | listen PROFILE ADDRESS PEER_PIN | send PROFILE ADDRESS PEER_PIN MESSAGE"
    );
    let id = load_or_create(&args[2])?;
    match args[1].as_str() {
        "identity" => println!("{}", fingerprint(&id)),
        "listen" => {
            ensure!(
                args.len() == 5 || args.len() == 6,
                "listen PROFILE ADDRESS PEER_PIN [OUTPUT_DIRECTORY]"
            );
            let listener = TcpListener::bind(&args[3]).await?;
            println!("Listening on {}", listener.local_addr()?);
            let mut conn = Connection::accept(&listener, &id, parse_pin(&args[4])?).await?;
            match conn.receive().await? {
                Packet::Message(message) => {
                    println!("{message}");
                    conn.send(&Packet::Message("received".into())).await?;
                }
                Packet::Start { name, size } => {
                    let directory = args.get(5).ok_or_else(|| {
                        anyhow::anyhow!("file reception requires an output directory")
                    })?;
                    let (path, digest) = conn
                        .receive_file_with_digest(
                            std::path::Path::new(directory),
                            name,
                            size,
                            |_, _| {},
                        )
                        .await?;
                    println!("Received {}", path.display());
                    conn.send(&Packet::Message(file_receipt(&digest))).await?;
                }
                _ => anyhow::bail!("unexpected packet"),
            }
        }
        "send" | "file" => {
            ensure!(args.len() == 6, "send PROFILE ADDRESS PEER_PIN MESSAGE");
            let mut conn = Connection::connect(&args[3], &id, parse_pin(&args[4])?).await?;
            let digest = if args[1] == "file" {
                Some(
                    conn.send_file_with_progress(std::path::Path::new(&args[5]), |_, _| {})
                        .await?,
                )
            } else {
                conn.send(&Packet::Message(args[5].clone())).await?;
                None
            };
            check_receipt(conn.receive().await?, digest.as_ref())?;
            println!(
                "{}",
                if digest.is_some() {
                    "file verified"
                } else {
                    "received"
                }
            );
        }
        _ => anyhow::bail!("unknown command"),
    }
    Ok(())
}
