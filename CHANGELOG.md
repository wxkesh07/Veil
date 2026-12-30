# Changelog
## 0.1.8 (release candidate)
- Bound the complete handshake and handle concurrent desktop TCP sessions.
- Serialize first-time identity creation across processes.
- Validate authenticated message receipts and bind file receipts to SHA-256. Update both peers together.
- Report handshake failures without falling back to ICE.
- Physical LAN and cross-network verification remain pending.

## 0.1.7
- Add Metered Realtime signaling and Open Relay TURN credential injection.
- Use one publishable key for setup. Derive a signaling channel from the existing pairing codes.
- Retain direct TCP, automatic ICE and TURN fallback, and the HTTPS signaling option for existing deployments.

## 0.1.6
- Add Cloudflare Workers signaling with SQLite-backed Durable Objects and short-lived Cloudflare TURN credentials.
- Verify TURN credential configuration in Settings before enabling internet messaging.
- Limit idle signaling polls to fit the Workers Free allowance for two devices. Retain compatibility with the existing self-hosted signaling service.

## 0.1.5
- Add WebRTC ICE and STUN connection attempts with coturn relay fallback.
- Keep the native authenticated, encrypted protocol over the reliable data channel.
- Add configurable HTTPS signaling, temporary TURN credentials, and AWS deployment files.
- Add a forced-relay test option. A live deployment and cross-network verification remain pending.

## 0.1.4
- Redesign the desktop around private chats, a conversation sidebar and a message composer.
- Pair devices with a shareable fingerprint and address code. Confirm fingerprints independently.
- Receive messages and verified files while sending. Move LAN verification to Settings.

## 0.1.3
- Complete the built-in suite with 13 coordinated checks. These include wrong fingerprints, interrupted transfers, idle listener cancellation and 64 MiB files.
- Show each completed check and SHA-256 in the application report.

## 0.1.2
- Added desktop LAN Verification with confirmed peer fingerprints, Host/Join coordination, six bidirectional file/hash checks, shared session ID and authenticated peer completion.
- Automatically save successful, failed and cancelled reports; export combined hash results from the desktop.
- The built-in suite covers transport and file integrity. Wrong-pin and interrupted-transfer LAN probes remain available in the PowerShell kit. Physical two-device evidence remains pending.

## 0.1.1
- Updated Veil's application logo, title-bar icon and Windows installer branding.
- Added two-device LAN verification and paired JSON report scripts.
- Desktop version updated; the released v0.1.0 protocol engine and CLI remain compatible with the LAN verification kit.

## 0.1.0
Initial experimental Rust workspace with post-quantum authenticated session and CLI.
