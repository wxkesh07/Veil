#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, State};
use tokio::sync::{Mutex, Notify};
use veil_core::{Connection, Packet, fingerprint, load_or_create, parse_pin};
#[derive(Default)]
struct Operation(Mutex<Option<Arc<Notify>>>);
#[derive(Serialize)]
struct Outcome {
    kind: String,
    detail: String,
}
#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum ExchangeMode {
    Send,
    File,
    Listen,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ExchangeRequest {
    profile: String,
    address: String,
    peer: String,
    mode: ExchangeMode,
    message: String,
    file: String,
    directory: String,
}
#[tauri::command]
fn identity(profile: String) -> Result<String, String> {
    load_or_create(&profile)
        .map(|id| fingerprint(&id))
        .map_err(|e| e.to_string())
}
#[tauri::command]
async fn cancel_exchange(state: State<'_, Operation>) -> Result<(), String> {
    if let Some(signal) = state.0.lock().await.as_ref() {
        signal.notify_one();
    }
    Ok(())
}
#[tauri::command]
async fn exchange(
    app: AppHandle,
    state: State<'_, Operation>,
    request: ExchangeRequest,
) -> Result<Outcome, String> {
    let ExchangeRequest {
        profile,
        address,
        peer,
        mode,
        message,
        file,
        directory,
    } = request;
    if message.len() > 16384 || address.len() > 256 {
        return Err("Message or address exceeds its size limit".into());
    }
    if mode == ExchangeMode::File && !Path::new(&file).is_absolute() {
        return Err("Choose an absolute file path".into());
    }
    if !directory.is_empty() && !Path::new(&directory).is_absolute() {
        return Err("Choose an absolute receive directory".into());
    }
    let signal = Arc::new(Notify::new());
    {
        let mut active = state.0.lock().await;
        if active.is_some() {
            return Err("An operation is already active".into());
        }
        *active = Some(signal.clone());
    }
    let work = async {
        let id = load_or_create(&profile)?;
        let pin = parse_pin(&peer)?;
        let outcome = if mode == ExchangeMode::Listen {
            let listener = tokio::net::TcpListener::bind(&address).await?;
            let mut connection = Connection::accept(&listener, &id, pin).await?;
            match connection.receive().await? {
                Packet::Message(message) => {
                    connection.send(&Packet::Message("received".into())).await?;
                    Outcome {
                        kind: "Message received".into(),
                        detail: message,
                    }
                }
                Packet::Start { name, size } => {
                    anyhow::ensure!(!directory.is_empty(), "Choose a receive directory");
                    let path = connection
                        .receive_file_with_progress(
                            Path::new(&directory),
                            name,
                            size,
                            |done, total| {
                                let _ = app.emit("veil-progress", (done, total));
                            },
                        )
                        .await?;
                    connection
                        .send(&Packet::Message("file verified".into()))
                        .await?;
                    Outcome {
                        kind: "File received and verified".into(),
                        detail: path.display().to_string(),
                    }
                }
                _ => anyhow::bail!("Unexpected packet"),
            }
        } else {
            let mut connection = Connection::connect(&address, &id, pin).await?;
            if mode == ExchangeMode::File {
                connection
                    .send_file_with_progress(Path::new(&file), |done, total| {
                        let _ = app.emit("veil-progress", (done, total));
                    })
                    .await?;
            } else {
                connection.send(&Packet::Message(message)).await?;
            }
            match connection.receive().await? {
                Packet::Message(reply) => Outcome {
                    kind: "Authenticated exchange completed".into(),
                    detail: reply,
                },
                _ => anyhow::bail!("Unexpected response"),
            }
        };
        Ok::<Outcome, anyhow::Error>(outcome)
    };
    let result = tokio::select! {
        result=work=>result.map_err(|e|e.to_string()),
        _=signal.notified()=>Err("Operation cancelled".into())
    };
    *state.0.lock().await = None;
    result
}
fn main() {
    tauri::Builder::default()
        .manage(Operation::default())
        .invoke_handler(tauri::generate_handler![
            identity,
            exchange,
            cancel_exchange
        ])
        .run(tauri::generate_context!())
        .expect("failed to launch Veil");
}
