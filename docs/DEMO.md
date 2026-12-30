# Demonstration

[Documentation index](INDEX.md) · [Private chats](CHAT.md) · [LAN verification](BUILT_IN_LAN.md)

## Desktop walkthrough

Use synthetic data with the [v0.1.7 Windows pre-release](https://github.com/wxkesh07/Veil/releases/tag/v0.1.7). Verify the installer checksum before running it.

1. Open **Pair a device** on each computer and load distinct identities.
2. Exchange pairing codes and compare full fingerprints over a trusted independent channel.
3. Confirm the peer and select **Pair and start receiving** on both computers.
4. Open **Chats** and send a message. The sender displays it after the peer acknowledges receipt.
5. Send a small synthetic file through the attachment field or drag and drop. Check the received file and compare SHA-256 hashes.

Chat history is session-local. Received files are saved under the application's Received directory without overwriting existing files.

## Internet demonstration

Configure an internet provider on both devices using [Metered](METERED.md), [Cloudflare](CLOUDFLARE.md) or [self-hosted signaling](INTERNET.md). On separate networks, send a message and file in each direction. To exercise the relay, enable **Force TURN relay for testing** on both clients, reconnect signaling and repeat. Disable forced relay after testing.

A ready signaling indicator alone does not verify a working TURN allocation. Physical and live relay evidence remains pending.

## CLI


