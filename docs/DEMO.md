# Demonstration

## Desktop

Install the Windows x64 pre-release from the [release page](https://github.com/wxkesh07/Veil/releases/tag/v0.1.2). The installer is unsigned. Use synthetic data.

1. On each device, open Identity, choose a distinct profile and load it.
2. Exchange public fingerprints through a trusted independent channel. In Peers, enter and confirm the other fingerprint.
3. In Messaging, start Listen for peer on the receiver. Enter the receiver address on the sender and select Send message.
4. In Files, select an existing receive directory on the receiver and start Receive file. Enter the source file path on the sender and select Send file. Compare the source and destination SHA-256 hashes.
5. Use Cancel to stop a waiting operation. Review Security and About for the algorithm suite and limitations.

For two devices, use a trusted LAN and the receiver's reachable IPv4 address and port. Allow only appropriate existing or explicitly authorized private-network firewall access. See [built-in LAN verification](BUILT_IN_LAN.md) for automated checks and report export.

## CLI

Build with `cargo build --locked -p veil-cli`. Run the resulting `veil-cli` executable from the Cargo target directory.

```text
veil-cli identity alice
veil-cli identity bob
veil-cli listen bob 127.0.0.1:9100 ALICE_FINGERPRINT
veil-cli send alice 127.0.0.1:9100 BOB_FINGERPRINT "Hello"
```

Replace the fingerprint placeholders with the independently verified values. Start the listener before sending. Each listener handles one exchange.

For file transfer, restart the listener with an existing output directory:

```text
veil-cli listen bob 127.0.0.1:9100 ALICE_FINGERPRINT OUTPUT_DIRECTORY
veil-cli file alice 127.0.0.1:9100 BOB_FINGERPRINT SOURCE_FILE
```

Use a new listener for each operation. See [limitations](LIMITATIONS.md) before using the prototype.
