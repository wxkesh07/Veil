# Veil LAN verification — Windows x64

This kit uses the same Veil v0.1.0 release CLI used for the independent-process verification. It exercises the protocol and file-transfer engine across two physical Windows devices.

The v0.1.1 Windows desktop branding release includes this kit. Its CLI and core wire protocol retain v0.1.0 compatibility. The release ZIP contains the exact previously verified CLI executable; the merger checks this binary's SHA-256.

## Prepare both devices

1. Extract the entire ZIP on both computers into a writable folder. Keep Verify-Veil-LAN.ps1 and veil-cli.exe together.
2. Connect both computers to the same Wi-Fi. Open PowerShell, run `ipconfig`, and locate the IPv4 address under Wireless LAN adapter Wi-Fi.
3. Choose a unique shared SessionId (for example, college01). Close other Veil listeners using port 9100. Keep the two devices available to coordinate readiness. No administrator privileges are required by the script.

For device A (replace example IP addresses with the actual values):

```powershell
cd "C:\path\to\Veil-LAN-Verification"
powershell -NoProfile -File .\Verify-Veil-LAN.ps1 -Role A -LocalAddress 192.168.1.101 -PeerAddress 192.168.1.102 -SessionId college01
```

For device B:

```powershell
cd "C:\path\to\Veil-LAN-Verification"
powershell -NoProfile -File .\Verify-Veil-LAN.ps1 -Role B -LocalAddress 192.168.1.102 -PeerAddress 192.168.1.101 -SessionId college01
```

Use the actual IP addresses and the same session ID and port. If an approved firewall prompt appears, allow the application on the trusted private network only. The script does not modify firewall policy or execution security. If your network uses a guest Wi-Fi with client isolation, use a trusted network that permits communication between devices.

## During verification

- Each device displays its public identity fingerprint. Independently compare and enter the other computer's fingerprint, then type VERIFIED.
- Every phase announces its identifier. The receiver automatically starts a one-exchange listener and displays READY. Only then should the sender press Enter for that same phase. Do not probe the listener with Test-NetConnection while the script is waiting, because a probe would occupy the single connection.
- On failure or timeout, both users should coordinate before proceeding. The JSON records failures and incomplete tests accurately. A new run should use a new SessionId.

| Phase | Test |
| --- | --- |
| 01–02 | Authenticated messages in both directions |
| 03–04 | Empty file A to B and 4 KiB file B to A |
| 05–06 | 64 MiB files in both directions |
| 07–08 | Intentionally incorrect peer fingerprints in both directions |
| 09 | Controlled interruption of a 256 MiB file by stopping only the sending test process; receiver checks temporary-file observation, failure and cleanup |
| 10 | Cancellation of the script's own idle CLI listener on each computer |

The script generates deterministic synthetic binary fixtures. The receiving device independently reconstructs the expected data and computes its SHA-256. It never accesses your personal files automatically. Allow about 500 MiB free storage on each device. The script leaves fixtures, logs and persistent test-profile keyring identities for review. Only its own processes are terminated.

Phase 09 stops the sender after three seconds by default. If a very slow handshake prevents the temporary file from being observed, or a very fast link completes the file before interruption, the report can be inconclusive. You can repeat using a new session ID on both devices with `-InterruptMiB 512` and an adjusted matching `-InterruptAfterMilliseconds 5000` (or another suitable value). Do not disconnect Wi-Fi or disable security settings to run the script.

## Return the matching reports

At completion both devices print a JSON report path inside LAN-Reports. Send both reports (one A, one B) to Codex. The reports include:

- Session ID, computer name, interface, local and remote IPv4 addresses.
- CLI executable SHA-256, local and peer public fingerprints, and confirmation.
- Each phase's source/expected/received SHA-256 and byte counts, process exit code, timeout state, and error/receipt messages.
- A status of PASS_PENDING_PEER_REPORT or REVIEW_REQUIRED.

The result is verified only when both matching reports support the same phases and matching hashes. The CLI cancellation test exercises stopping an owned listener; it does not control the released application's visible Cancel button. For additional desktop-specific LAN evidence, perform a message/file transfer using the released GUI on both machines and record the result.

Optionally, copy both JSON files into a single folder and run the included report merger:

```powershell
.\Merge-Veil-LANReports.ps1 -ReportA .\Veil-LAN-college01-A.json -ReportB .\Veil-LAN-college01-B.json
```

Send the resulting Veil-LAN-Combined.json. It includes both original reports and cross-checks the session, reciprocal endpoints and pins, release CLI hash, all phase statuses, and source/received file SHA-256 hashes. A successful combined report still requires confirmation that the devices were physically distinct.

## Validation

The script was parsed with Windows PowerShell 5.1 and smoke-tested using two local processes on separate loopback addresses. All ten phases passed on both sides. The report merger correctly rejected the smoke run as physical-LAN evidence because both processes were on one computer. The physical LAN gate remains pending until matching two-device reports are received.
