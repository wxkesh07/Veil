# Demonstration
## CLI
Build the CLI and create two keyring profiles using `veil-cli identity alice` and `veil-cli identity bob`. Compare their fingerprints out of band. Start `veil-cli listen bob 127.0.0.1:9100 ALICE_FINGERPRINT` in one terminal. In another use `veil-cli send alice 127.0.0.1:9100 BOB_FINGERPRINT "hello"`. For file reception specify an existing output directory after the peer fingerprint and send using `veil-cli file alice 127.0.0.1:9100 BOB_FINGERPRINT PATH`. Restart the listener for each operation. Verify the received file and try an incorrect fingerprint.

## Desktop
Install the Windows NSIS bundle or launch the built executable. In Identity, load profile alice. In Peers, enter Bob's CLI fingerprint and compare it with his independently obtained public fingerprint before confirming. In Messaging, select the localhost address and send a short demonstration message to the Bob CLI listener. For Files, choose a synthetic file path and start a Bob listener with an existing receive directory. To receive from Bob, select an existing local directory, click Receive file and send using Bob's CLI. Compare source and destination SHA-256 digests. Cancel an idle receive and show controls return to idle. Open Security and About to discuss the suite and experimental limitations.

For a second computer, choose a reachable LAN address on the receiving computer and verify the peer identity out of band. Use existing authorized firewall rules.

For the guided automated test and report collection, see [LAN verification](LAN_VERIFICATION.md).
