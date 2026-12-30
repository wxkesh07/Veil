# Metered Open Relay and Realtime setup

Veil 0.1.7 supports Metered Realtime as its managed signaling service. Metered injects Open Relay TURN credentials when the app connects. Veil tries the existing TCP connection first and uses WebRTC ICE when TCP establishment fails. Authentication failures are reported without fallback. The native Veil authenticated protocol operates over the WebRTC data channel.

## 1. Create a free Metered account

1. Open the [Open Relay project](https://www.metered.ca/tools/openrelay/webrtc-signaling-server/). Select the free key option and create an account.
2. Create a Metered app. Name it `veil`.
3. Open TURN Server and select the free Open Relay option. The Open Relay page advertises 20 GB per month. Confirm the allowance in your account. Metered's separate premium TURN trial has a different limit.
4. Open Realtime Messaging. Complete the onboarding if Metered asks you to do so.

The Open Relay and Realtime free offer advertises 100 concurrent connections and 100,000 signaling messages per month. It states that no credit card or overage charges apply. Select the free offer and review the account limits before you proceed.

## 2. Create a publishable key

1. In Realtime Messaging, open **API Keys** and select **Create key**.
2. Name the key `veil-desktop`. Select the publishable key type.
3. Set the allowed channel pattern to `veil-*`.
4. Enable the `subscribe` and `publish` permissions. Veil does not require the `send` or `presence` permissions.
5. Enable automatic TURN credential injection.
6. Create the key and copy the complete value that starts with `pk_live_`.

The key allows any holder to use its configured channel permissions and TURN quota. Share it only with your intended test users. Veil derives the channel from the two random pairing routes and verifies the pinned peer identity in the native handshake. Metered can observe signaling and connection metadata. The native encrypted message and file records remain end-to-end protected. This is a development configuration. A public multi-user service can use server-issued, user-scoped Metered tokens in the future.

## 3. Configure Veil on both devices

1. Install the **same Veil release** on both Windows computers.
2. Open **Settings > Internet connection**.
3. Select **Metered Open Relay + Realtime**. Paste the same publishable key into both applications.
4. Select **Enable internet connection**. Veil connects to the Realtime service and checks its TURN credentials. This credential check does not allocate a relay connection.
5. Open **Pair a device** on both computers. Copy each pairing code to the other computer. Compare the complete fingerprints through a trusted channel and confirm them.
6. Select **Pair and start receiving**. Wait until both computers show **Internet signaling ready**.

No separate server, Worker deployment, or domain is required. Veil retains the HTTPS signaling option for existing Cloudflare or self-hosted deployments. Pairing and the configured key remain in the current application session.

## 4. Test automatic fallback and TURN

1. Connect the two computers to different networks. For example, use home Wi-Fi for the first computer and a mobile hotspot for the second.
2. Send a short message and a small file in both directions. Confirm that both devices receive the correct content. The sender displays the selected ICE or TURN route when the internet transfer completes.
3. To force a TURN test, open Settings on both devices. Select **Force TURN relay for testing**. Select **Enable internet connection** again and wait for signaling to reconnect.
4. Send a message and a small file in each direction. Confirm **TURN relay** appears after the encrypted exchange. Disable the forced test option and enable the connection again when finished.

The local signaling tests simulate the Metered WebSocket protocol. They verify credential validation, channel derivation, offer and answer exchange, and message-size bounds. A live Metered account and live cross-network test are necessary to verify the service and actual relay traffic. The 32nd physical LAN criterion still requires physical two-device evidence.

- [Free signaling and Open Relay offer](https://www.metered.ca/tools/openrelay/webrtc-signaling-server/)
- [Metered publishable key setup](https://www.metered.ca/docs/realtime-messaging/sdk-javascript/guides/authentication/)
- [Metered signaling protocol](https://www.metered.ca/docs/realtime-messaging/protocol/wire-format/)
