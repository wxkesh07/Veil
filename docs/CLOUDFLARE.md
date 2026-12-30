# Cloudflare internet connectivity

Veil 0.1.6 supports Cloudflare Realtime TURN and Workers. The Worker exchanges ICE descriptions and obtains temporary TURN credentials. Veil uses the native authenticated encryption protocol over the WebRTC data channel. The service sees connection metadata and temporary signaling descriptions. It does not receive plaintext messages or files.

## 1. Create a TURN key

1. Sign in to the [Cloudflare dashboard](https://dash.cloudflare.com/).
2. Open **Realtime > TURN Server**. Create a TURN key and name it `veil`.
3. Save the key ID and key secret. Cloudflare displays the secret when you create the key. Keep the secret private.

Review the [Realtime pricing](https://developers.cloudflare.com/realtime/sfu/platform/pricing/) before you enable the service. The first 1,000 GB of monthly Realtime egress is free. Usage beyond that allowance incurs charges. Workers Free and SQLite-backed Durable Objects have separate daily limits. Two continuously connected Veil clients use approximately 34,560 polls per day, plus requests for signaling and credentials. Cloudflare may require account or billing setup.

## 2. Deploy the Worker

Download the Cloudflare deployment ZIP from the Veil v0.1.6 release. Extract it locally. The `deploy/cloudflare` directory contains the Worker, deployment configuration, and lockfile.

Open a terminal in that directory. Use Node.js and pnpm.

```text
pnpm install --frozen-lockfile
pnpm exec wrangler login
pnpm exec wrangler deploy
```

Wrangler opens a browser for Cloudflare sign-in. Authorize the deployment in your own account. Keep the Workers Free plan. The deployment creates the `veil-signaling` Worker and its SQLite-backed Durable Object. Wrangler prints a URL ending in `workers.dev`. A custom domain is optional.

## 3. Configure the three Worker secrets

Run these commands in the same terminal. Each command prompts for its own value.

```text
pnpm exec wrangler secret put TURN_KEY_ID
pnpm exec wrangler secret put TURN_KEY_API_TOKEN
pnpm exec wrangler secret put VEIL_ACCESS_TOKEN
```

Use the TURN key ID for the first secret. Use the TURN key secret for the second. For `VEIL_ACCESS_TOKEN`, generate a separate random token of at least 32 characters. For example, this command generates a 64-character token:

```text
node -e "console.log(require('node:crypto').randomBytes(32).toString('hex'))"
```

Save the application token securely. Enter it as the third Worker secret. Share only this application token with authorized Veil users. Never put the TURN key secret or application token in a public repository.

You can also add these three secrets in **Workers & Pages > veil-signaling > Settings > Variables and Secrets**. Select the Secret type for each value and deploy the change.

## 4. Configure Veil

1. Install v0.1.6 on both Windows computers.
2. Open **Settings > Internet connection** on both computers.
3. Enter the Worker HTTPS URL and the application access token. Select **Enable internet connection**. Veil requests and validates temporary TURN credentials. A successful credential check confirms configuration. It does not prove a working relay allocation.
4. Open **Pair a device**. Exchange the current pairing codes and confirm the peer fingerprints through a trusted channel. Select **Pair and start receiving** on both devices.
5. Wait for the internet signaling status. Send a message and a file in each direction. Veil tries direct TCP first, then uses ICE if TCP establishment fails. Authentication failures are reported without fallback.
6. Enable **Force TURN relay for testing** on both devices. Send another message and file in each direction. Check that the sender reports **TURN relay** and that the receiver receives the correct content. Disable the test option when finished.

Keep both applications open. The pairing codes and credentials remain in the current session. The service expires undelivered signaling descriptions after 90 seconds and does not store chat messages for offline delivery.

## Verification and service limits

Local Worker tests cover authorization, bounded requests, queue capacity, concurrent polling, and Cloudflare TURN credential request handling with a simulated API. Wrangler dry-run validates the bundle and the Durable Object binding. A live deployment and cross-network test are still pending. The physical two-device LAN release gate remains at 31/32.

- [Create TURN credentials](https://developers.cloudflare.com/realtime/turn/generate-credentials/)
- [Workers limits](https://developers.cloudflare.com/workers/platform/limits/)
- [Durable Objects pricing](https://developers.cloudflare.com/durable-objects/platform/pricing/)
- [Worker secrets](https://developers.cloudflare.com/workers/configuration/secrets/)
