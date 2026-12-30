#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, State};
use tokio::io::{AsyncReadExt, AsyncWriteExt, DuplexStream, ReadHalf, WriteHalf};
use tokio::sync::{Mutex, Notify};
use veil_core::{
    Connection, Packet, check_receipt, file_receipt, fingerprint, load_or_create, parse_pin,
};
#[derive(Default)]
struct Operation(Mutex<Option<Arc<Notify>>>);
#[derive(Default)]
struct ChatListener(Mutex<Option<Arc<Notify>>>);
#[derive(Default)]
struct RtcBridges(Mutex<std::collections::HashMap<String, Arc<RtcBridge>>>);
struct RtcBridge {
    reader: Mutex<ReadHalf<DuplexStream>>,
    writer: Mutex<WriteHalf<DuplexStream>>,
    result: Mutex<Option<tokio::sync::oneshot::Receiver<Result<Outcome, String>>>>,
    cancel: Notify,
}
#[derive(Clone, Serialize)]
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

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RtcRequest {
    id: String,
    profile: String,
    peer: String,
    receive: bool,
    message: String,
    file: String,
}

#[tauri::command]
async fn rtc_open(
    app: AppHandle,
    state: State<'_, RtcBridges>,
    request: RtcRequest,
) -> Result<(), String> {
    use tauri::Manager;
    if request.id.len() != 36
        || request.message.len() > 16384
        || (!request.file.is_empty() && !Path::new(&request.file).is_absolute())
    {
        return Err("Invalid RTC transfer request".into());
    }
    let identity = load_or_create(&request.profile).map_err(|e| e.to_string())?;
    let pin = parse_pin(&request.peer).map_err(|e| e.to_string())?;
    if fingerprint(&identity).eq_ignore_ascii_case(&request.peer) {
        return Err("Choose a different peer identity".into());
    }
    let folder = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("Received");
    tokio::fs::create_dir_all(&folder)
        .await
        .map_err(|e| e.to_string())?;
    let (stream, bridge_stream) = tokio::io::duplex(512 * 1024);
    let (reader, writer) = tokio::io::split(bridge_stream);
    let (tx, rx) = tokio::sync::oneshot::channel();
    let bridge = Arc::new(RtcBridge {
        reader: Mutex::new(reader),
        writer: Mutex::new(writer),
        result: Mutex::new(Some(rx)),
        cancel: Notify::new(),
    });
    {
        let mut active = state.0.lock().await;
        if active.len() >= 4 || active.contains_key(&request.id) {
            return Err("Too many active RTC transfers".into());
        }
        active.insert(request.id, bridge.clone());
    }
    tauri::async_runtime::spawn(async move {
        let work = async {
            if request.receive {
                let mut conn = Connection::respond(stream, &identity, pin).await?;
                match conn.receive().await? {
                    Packet::Message(message) => {
                        conn.send(&Packet::Message("received".into())).await?;
                        Ok(Outcome {
                            kind: "message".into(),
                            detail: message,
                        })
                    }
                    Packet::Start { name, size } => {
                        let (path, digest) = conn
                            .receive_file_with_digest(&folder, name, size, |_, _| {})
                            .await?;
                        conn.send(&Packet::Message(file_receipt(&digest))).await?;
                        Ok(Outcome {
                            kind: "file".into(),
                            detail: path.display().to_string(),
                        })
                    }
                    _ => anyhow::bail!("Unexpected chat packet"),
                }
            } else {
                let mut conn = Connection::initiate(stream, &identity, pin).await?;
                let digest = if request.file.is_empty() {
                    conn.send(&Packet::Message(request.message)).await?;
                    None
                } else {
                    Some(
                        conn.send_file_with_progress(Path::new(&request.file), |done, total| {
                            let _ = app.emit("veil-progress", (done, total));
                        })
                        .await?,
                    )
                };
                check_receipt(conn.receive().await?, digest.as_ref())?;
                Ok(Outcome {
                    kind: "Authenticated exchange completed".into(),
                    detail: if digest.is_some() {
                        "file verified"
                    } else {
                        "received"
                    }
                    .into(),
                })
            }
        };
        let result: Result<Outcome, String> = tokio::select! {
            result = work => result.map_err(|e: anyhow::Error| e.to_string()),
            _ = bridge.cancel.notified() => Err("RTC transfer cancelled".into()),
        };
        let _ = tx.send(result);
    });
    Ok(())
}

async fn rtc_bridge(state: &RtcBridges, id: &str) -> Result<Arc<RtcBridge>, String> {
    state
        .0
        .lock()
        .await
        .get(id)
        .cloned()
        .ok_or_else(|| "RTC transfer closed".into())
}
#[tauri::command]
async fn rtc_read(state: State<'_, RtcBridges>, id: String) -> Result<Vec<u8>, String> {
    let bridge = rtc_bridge(&state, &id).await?;
    let mut data = vec![0; 16 * 1024];
    let count = bridge
        .reader
        .lock()
        .await
        .read(&mut data)
        .await
        .map_err(|e| e.to_string())?;
    data.truncate(count);
    Ok(data)
}
#[tauri::command]
async fn rtc_write(state: State<'_, RtcBridges>, id: String, data: Vec<u8>) -> Result<(), String> {
    if data.is_empty() || data.len() > 16 * 1024 {
        return Err("Invalid RTC data size".into());
    }
    let bridge = rtc_bridge(&state, &id).await?;
    bridge
        .writer
        .lock()
        .await
        .write_all(&data)
        .await
        .map_err(|e| e.to_string())
}
#[tauri::command]
async fn rtc_result(state: State<'_, RtcBridges>, id: String) -> Result<Outcome, String> {
    let bridge = rtc_bridge(&state, &id).await?;
    let receiver = bridge
        .result
        .lock()
        .await
        .take()
        .ok_or_else(|| "RTC result already requested".to_string())?;
    receiver.await.map_err(|e| e.to_string())?
}
#[tauri::command]
async fn rtc_close(state: State<'_, RtcBridges>, id: String) -> Result<(), String> {
    if let Some(bridge) = state.0.lock().await.remove(&id) {
        bridge.cancel.notify_one();
    }
    Ok(())
}
#[tauri::command]
fn identity(profile: String) -> Result<String, String> {
    load_or_create(&profile)
        .map(|id| fingerprint(&id))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn local_address() -> Result<String, String> {
    let socket = std::net::UdpSocket::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
    socket.connect("192.0.2.1:9").map_err(|e| e.to_string())?;
    Ok(format!(
        "{}:9100",
        socket.local_addr().map_err(|e| e.to_string())?.ip()
    ))
}

#[tauri::command]
async fn stop_chat(state: State<'_, ChatListener>) -> Result<(), String> {
    if let Some(signal) = state.0.lock().await.as_ref() {
        signal.notify_one();
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ChatRequest {
    profile: String,
    peer: String,
    address: String,
    confirmed: bool,
}

#[tauri::command]
async fn listen_chat(
    app: AppHandle,
    state: State<'_, ChatListener>,
    request: ChatRequest,
) -> Result<(), String> {
    use tauri::Manager;
    if !request.confirmed {
        return Err("Confirm the peer fingerprint first".into());
    }
    let endpoint: std::net::SocketAddr = request
        .address
        .parse()
        .map_err(|_| "Enter your IPv4 address and port")?;
    if !endpoint.is_ipv4() || endpoint.ip().is_unspecified() {
        return Err("Enter a specific local IPv4 address".into());
    }
    let id = load_or_create(&request.profile).map_err(|e| e.to_string())?;
    let pin = parse_pin(&request.peer).map_err(|e| e.to_string())?;
    if fingerprint(&id).eq_ignore_ascii_case(&request.peer) {
        return Err("Choose a different peer identity".into());
    }
    let folder = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("Received");
    tokio::fs::create_dir_all(&folder)
        .await
        .map_err(|e| e.to_string())?;
    let signal = Arc::new(Notify::new());
    {
        let mut active = state.0.lock().await;
        if active.is_some() {
            return Err("A chat listener is already active".into());
        }
        *active = Some(signal.clone());
    }
    let id = Arc::new(id);
    let work = async {
        let listener = tokio::net::TcpListener::bind(endpoint).await?;
        let _ = app.emit("veil-chat-ready", folder.display().to_string());
        let mut sessions = tokio::task::JoinSet::new();
        loop {
            tokio::select! {
                accepted = listener.accept(), if sessions.len() < 8 => {
                    let (stream, _) = accepted?;
                    let id = id.clone();
                    let folder = folder.clone();
                    let app = app.clone();
                    sessions.spawn(async move {
                        let receive = async {
                            let mut connection = Connection::respond(stream, &id, pin).await?;
                            let packet = tokio::time::timeout(
                                std::time::Duration::from_secs(30), connection.receive()
                            ).await??;
                            let outcome = match packet {
                                Packet::Message(message) => {
                                    connection.send(&Packet::Message("received".into())).await?;
                                    Outcome { kind: "message".into(), detail: message }
                                }
                                Packet::Start { name, size } => {
                                    let (path, digest) = connection.receive_file_with_digest(
                                        &folder, name, size, |_, _| {}
                                    ).await?;
                                    connection.send(&Packet::Message(file_receipt(&digest))).await?;
                                    Outcome { kind: "file".into(), detail: path.display().to_string() }
                                }
                                _ => anyhow::bail!("Unexpected chat packet"),
                            };
                            Ok::<_, anyhow::Error>(outcome)
                        }.await;
                        match receive {
                            Ok(outcome) => { let _ = app.emit("veil-chat-message", outcome); }
                            Err(error) => { let _ = app.emit("veil-chat-error", error.to_string()); }
                        }
                    });
                }
                _ = sessions.join_next(), if !sessions.is_empty() => {}
            }
        }
        #[allow(unreachable_code)]
        Ok::<(), anyhow::Error>(())
    };
    let result = tokio::select! { result = work => result.map_err(|e| e.to_string()), _ = signal.notified() => Ok(()) };
    *state.0.lock().await = None;
    result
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
                    let (path, digest) = connection
                        .receive_file_with_digest(
                            Path::new(&directory),
                            name,
                            size,
                            |done, total| {
                                let _ = app.emit("veil-progress", (done, total));
                            },
                        )
                        .await?;
                    connection
                        .send(&Packet::Message(file_receipt(&digest)))
                        .await?;
                    Outcome {
                        kind: "File received and verified".into(),
                        detail: path.display().to_string(),
                    }
                }
                _ => anyhow::bail!("Unexpected packet"),
            }
        } else {
            let stream = tokio::time::timeout(
                std::time::Duration::from_secs(4),
                tokio::net::TcpStream::connect(&address),
            )
            .await
            .map_err(|_| anyhow::anyhow!("DIRECT_UNAVAILABLE: connection timed out"))?
            .map_err(|e| anyhow::anyhow!("DIRECT_UNAVAILABLE: {e}"))?;
            // Authentication failures must never trigger connectivity fallback.
            let mut connection = Connection::initiate(stream, &id, pin).await?;
            let digest = if mode == ExchangeMode::File {
                Some(
                    connection
                        .send_file_with_progress(Path::new(&file), |done, total| {
                            let _ = app.emit("veil-progress", (done, total));
                        })
                        .await?,
                )
            } else {
                connection.send(&Packet::Message(message)).await?;
                None
            };
            check_receipt(connection.receive().await?, digest.as_ref())?;
            Outcome {
                kind: "Authenticated exchange completed".into(),
                detail: if digest.is_some() {
                    "file verified"
                } else {
                    "received"
                }
                .into(),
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
        .manage(ChatListener::default())
        .manage(RtcBridges::default())
        .invoke_handler(tauri::generate_handler![
            identity,
            local_address,
            listen_chat,
            stop_chat,
            rtc_open,
            rtc_read,
            rtc_write,
            rtc_result,
            rtc_close,
            exchange,
            cancel_exchange,
            verify_lan
        ])
        .run(tauri::generate_context!())
        .expect("failed to launch Veil");
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct VerificationRequest {
    profile: String,
    address: String,
    peer: String,
    confirmed: bool,
    host: bool,
}

#[derive(Serialize)]
struct VerificationOutcome {
    kind: String,
    detail: String,
    report: serde_json::Value,
}

#[tauri::command]
async fn verify_lan(
    app: AppHandle,
    state: State<'_, Operation>,
    request: VerificationRequest,
) -> Result<VerificationOutcome, String> {
    use tauri::Manager;
    let endpoint: std::net::SocketAddr = request
        .address
        .parse()
        .map_err(|_| "Enter an IPv4 address and port")?;
    if !request.confirmed {
        return Err("Confirm the peer fingerprint first".into());
    }
    if !endpoint.is_ipv4() || endpoint.ip().is_loopback() || endpoint.ip().is_unspecified() {
        return Err("Use the receiving computer's LAN IPv4 address".into());
    }
    let id = load_or_create(&request.profile).map_err(|e| e.to_string())?;
    let local_fingerprint = fingerprint(&id);
    let pin = parse_pin(&request.peer).map_err(|e| e.to_string())?;
    if local_fingerprint.eq_ignore_ascii_case(&request.peer) {
        return Err("Choose a different peer identity".into());
    }
    let folder = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("LAN-Reports");
    tokio::fs::create_dir_all(&folder)
        .await
        .map_err(|e| e.to_string())?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos();
    let path = folder.join(format!("Veil-LAN-{stamp}.json"));
    let signal = Arc::new(Notify::new());
    {
        let mut active = state.0.lock().await;
        if active.is_some() {
            return Err("An operation is already active".into());
        }
        *active = Some(signal.clone());
    }
    let mut session_id = String::new();
    let mut addresses = None;
    let mut peer_computer = String::new();
    let computer = std::env::var("COMPUTERNAME").unwrap_or_default();
    let work = async {
        let _ = app.emit(
            "veil-verification-status",
            "Establishing authenticated connection",
        );
        let mut connection = if request.host {
            let listener = tokio::net::TcpListener::bind(endpoint).await?;
            let _ = app.emit(
                "veil-verification-status",
                "Ready. Join from the other computer.",
            );
            Connection::accept(&listener, &id, pin).await?
        } else {
            Connection::connect(&request.address, &id, pin).await?
        };
        addresses = Some(connection.addresses()?);
        if request.host {
            session_id = format!("veil-lan-{stamp}");
            connection
                .send(&Packet::Message(session_id.clone()))
                .await?;
        } else {
            let Packet::Message(value) = connection.receive().await? else {
                anyhow::bail!("Missing verification session")
            };
            anyhow::ensure!(
                value.starts_with("veil-lan-") && value.len() < 80,
                "Invalid session identifier"
            );
            session_id = value;
        }
        connection.send(&Packet::Message(computer.clone())).await?;
        let Packet::Message(name) = connection.receive().await? else {
            anyhow::bail!("Missing peer computer name")
        };
        anyhow::ensure!(
            !name.is_empty() && name.len() <= 255,
            "Invalid peer computer name"
        );
        peer_computer = name;
        let _ = app.emit(
            "veil-verification-status",
            "Running messages, file hashes, wrong fingerprint and interruption tests",
        );
        veil_core::verification::run(&mut connection, &id, pin, request.host).await
    };
    let result = tokio::select! {
        result=tokio::time::timeout(std::time::Duration::from_secs(600),work)=>match result {
            Ok(result)=>result.map_err(|e|e.to_string()),Err(_)=>Err("Verification timed out".into())
        },
        _=signal.notified()=>Err("Verification cancelled".into())
    };
    let passed = result.is_ok();
    let (checks, error) = match result {
        Ok(checks) => (checks, None),
        Err(error) => (Vec::new(), Some(error)),
    };
    let report = serde_json::json!({
        "version":env!("CARGO_PKG_VERSION"),"sessionId":session_id,
        "status":if passed {"PASS_PENDING_PHYSICAL_DEVICE_REVIEW"} else {"FAILED"},
        "localFingerprint":local_fingerprint,"peerFingerprint":request.peer,
        "fingerprintConfirmed":true,"host":request.host,"hostAddress":request.address,
        "connectionAddresses":addresses,"computerName":computer,"peerComputerName":peer_computer,
        "checks":checks,"error":error,
        "limitations":["Physical separation requires user confirmation"]
    });
    let saved = async {
        tokio::fs::write(&path, serde_json::to_vec_pretty(&report)?).await?;
        Ok::<_, anyhow::Error>(())
    }
    .await;
    *state.0.lock().await = None;
    saved.map_err(|e| e.to_string())?;
    Ok(VerificationOutcome {
        kind: if passed {
            "LAN verification passed"
        } else {
            "LAN verification needs attention"
        }
        .into(),
        detail: format!(
            "{}. Report saved to {}",
            if passed {
                "All 13 coordinated LAN checks and peer completion passed".to_owned()
            } else {
                error.unwrap_or_default()
            },
            path.display()
        ),
        report,
    })
}
